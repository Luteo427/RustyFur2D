# Записи 109001–110000

[По модулям](README.md) · [Предыдущий том](symbols-0109.md) · [Следующий том](symbols-0111.md)

<a id="sym-109001"></a>

## UCameraAssetEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraAssetEditor.cpp, строка 18 · function

```
void UCameraAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

AST · строки 18–21

```
20 Вызывает InObjectsToEdit.Add(CameraAsset.Get())
```

<a id="sym-109002"></a>

## UCameraAssetEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraAssetEditor.cpp, строка 23 · function

```
TSharedPtr<FBaseAssetToolkit> UCameraAssetEditor::CreateToolkit()
```

AST · строки 23–26

```
25 Возвращает MakeShared<UE::Cameras::FCameraAssetEditorToolkit>(this)
```

<a id="sym-109003"></a>

## UCameraRigAssetEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraRigAssetEditor.cpp, строка 11 · function

```
void UCameraRigAssetEditor::Initialize(TObjectPtr<UCameraRigAsset> InCameraRigAsset)
```

AST · строки 11–16

```
13 Записывает в CameraRigAsset значение InCameraRigAsset
15 Вызывает Super::Initialize()
```

<a id="sym-109004"></a>

## UCameraRigAssetEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraRigAssetEditor.cpp, строка 18 · function

```
void UCameraRigAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

AST · строки 18–21

```
20 Вызывает InObjectsToEdit.Add(CameraRigAsset.Get())
```

<a id="sym-109005"></a>

## UCameraRigAssetEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraRigAssetEditor.cpp, строка 23 · function

```
TSharedPtr<FBaseAssetToolkit> UCameraRigAssetEditor::CreateToolkit()
```

AST · строки 23–29

```
25 Объявляет — using namespace UE::Cameras;
26 Объявляет — TSharedPtr<FCameraRigAssetEditorToolkit> Toolkit = MakeShared<FCameraRigAssetEditorToolkit>(this);
27 Вызывает Toolkit->SetCameraRigAsset(CameraRigAsset)
28 Возвращает Toolkit
```

<a id="sym-109006"></a>

## UCameraRigProxyAssetEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraRigProxyAssetEditor.cpp, строка 10 · function

```
void UCameraRigProxyAssetEditor::Initialize(TObjectPtr<UCameraRigProxyAsset> InCameraRigProxyAsset)
```

AST · строки 10–15

```
12 Записывает в CameraRigProxyAsset значение InCameraRigProxyAsset
14 Вызывает Super::Initialize()
```

<a id="sym-109007"></a>

## UCameraRigProxyAssetEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraRigProxyAssetEditor.cpp, строка 17 · function

```
void UCameraRigProxyAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

AST · строки 17–20

```
19 Вызывает InObjectsToEdit.Add(CameraRigProxyAsset.Get())
```

<a id="sym-109008"></a>

## UCameraRigProxyAssetEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraRigProxyAssetEditor.cpp, строка 22 · function

```
TSharedPtr<FBaseAssetToolkit> UCameraRigProxyAssetEditor::CreateToolkit()
```

AST · строки 22–28

```
24 Объявляет — using namespace UE::Cameras;
25 Объявляет — TSharedPtr<FCameraRigProxyAssetEditorToolkit> Toolkit = MakeShared<FCameraRigProxyAssetEditorToolkit>(this);
26 Вызывает Toolkit->SetCameraRigProxyAsset(CameraRigProxyAsset)
27 Возвращает Toolkit
```

<a id="sym-109009"></a>

## UCameraRigTransitionEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraRigTransitionEditor.cpp, строка 11 · function

```
void UCameraRigTransitionEditor::Initialize(TObjectPtr<UObject> InTransitionOwner)
```

AST · строки 11–16

```
13 Записывает в TransitionOwner значение InTransitionOwner
15 Вызывает Super::Initialize()
```

<a id="sym-109010"></a>

## UCameraRigTransitionEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraRigTransitionEditor.cpp, строка 18 · function

```
void UCameraRigTransitionEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

AST · строки 18–21

```
20 Вызывает InObjectsToEdit.Add(TransitionOwner.Get())
```

<a id="sym-109011"></a>

## UCameraRigTransitionEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraRigTransitionEditor.cpp, строка 23 · function

```
TSharedPtr<FBaseAssetToolkit> UCameraRigTransitionEditor::CreateToolkit()
```

AST · строки 23–26

```
25 Возвращает MakeShared<UE::Cameras::FCameraRigTransitionEditorToolkit>(this)
```

<a id="sym-109012"></a>

## UCameraShakeAssetEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraShakeAssetEditor.cpp, строка 10 · function

```
void UCameraShakeAssetEditor::Initialize(TObjectPtr<UCameraShakeAsset> InCameraShakeAsset)
```

AST · строки 10–15

```
12 Записывает в CameraShakeAsset значение InCameraShakeAsset
14 Вызывает Super::Initialize()
```

<a id="sym-109013"></a>

## UCameraShakeAssetEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraShakeAssetEditor.cpp, строка 17 · function

```
void UCameraShakeAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

AST · строки 17–20

```
19 Вызывает InObjectsToEdit.Add(CameraShakeAsset.Get())
```

<a id="sym-109014"></a>

## UCameraShakeAssetEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraShakeAssetEditor.cpp, строка 22 · function

```
TSharedPtr<FBaseAssetToolkit> UCameraShakeAssetEditor::CreateToolkit()
```

AST · строки 22–28

```
24 Объявляет — using namespace UE::Cameras;
25 Объявляет — TSharedPtr<FCameraShakeAssetEditorToolkit> Toolkit = MakeShared<FCameraShakeAssetEditorToolkit>(this);
26 Вызывает Toolkit->SetCameraShakeAsset(CameraShakeAsset)
27 Возвращает Toolkit
```

<a id="sym-109015"></a>

## UCameraVariableCollectionEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraVariableCollectionEditor.cpp, строка 11 · function

```
void UCameraVariableCollectionEditor::Initialize(TObjectPtr<UCameraVariableCollection> InVariableCollection)
```

AST · строки 11–16

```
13 Записывает в VariableCollection значение InVariableCollection
15 Вызывает Super::Initialize()
```

<a id="sym-109016"></a>

## UCameraVariableCollectionEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraVariableCollectionEditor.cpp, строка 18 · function

```
void UCameraVariableCollectionEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

AST · строки 18–21

```
20 Вызывает InObjectsToEdit.Add(VariableCollection.Get())
```

<a id="sym-109017"></a>

## UCameraVariableCollectionEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/AssetTools/CameraVariableCollectionEditor.cpp, строка 23 · function

```
TSharedPtr<FBaseAssetToolkit> UCameraVariableCollectionEditor::CreateToolkit()
```

AST · строки 23–26

```
25 Возвращает MakeShared<UE::Cameras::FCameraVariableCollectionEditorToolkit>(this)
```

<a id="sym-109018"></a>

## UE::Cameras::FCameraAssetEditorCommands::FCameraAssetEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraAssetEditorCommands.cpp, строка 16 · function

```
UE::Cameras::FCameraAssetEditorCommands::FCameraAssetEditorCommands()
```

AST · строки 16–24

```
17 Инициализирует — : TCommands<FCameraAssetEditorCommands>( "CameraAssetEditor", LOCTEXT("CameraAssetEditor", "Camera Asset Editor"), NAME_None, FGameplayCamerasEditorStyle::Get()->GetStyleSetName() )
23 Пустое тело функции.
```

<a id="sym-109019"></a>

## UE::Cameras::FCameraAssetEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraAssetEditorCommands.cpp, строка 26 · function

```
void UE::Cameras::FCameraAssetEditorCommands::RegisterCommands()
```

AST · строки 26–50

```
28 Вызывает UI_COMMAND(Build, "Build", "Builds the asset and refreshes it in PIE", EUserInterfaceActionType::Button, FInputChord(EKeys::F7))
31 Вызывает UI_COMMAND(ShowCameraDirector, "Director", "Shows the camera director editor", EUserInterfaceActionType::ToggleButton, FInputChord())
33 Вызывает UI_COMMAND(ShowCameraRigs, "Rigs", "Shows the camera rigs", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(ShowSharedTransitions, "Shared Transitions", "Shows the shared transitions", EUserInterfaceActionType::ToggleButton, FInputChord())
38 Вызывает UI_COMMAND(ChangeCameraDirector, "Change Camera Director", "Opens a dialog for changing the type of camera director", EUserInterfaceActionType::Button, FInputChord())
41 Вызывает UI_COMMAND(ShowMessages, "Messages", "Shows the message log for this camera asset", EUserInterfaceActionType::ToggleButton, FInputChord())
43 Вызывает UI_COMMAND(FindInCamera, "Search", "Searches for nodes in this camera asset", EUserInterfaceActionType::Button, FInputChord())
46 Вызывает UI_COMMAND(RenameInterfaceParameter, "Rename Parameter", "Renames the selected interface parameter", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
48 Вызывает UI_COMMAND(DeleteInterfaceParameter, "Delete Parameter", "Deletes the selected interface parameter(s)", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
```

<a id="sym-109020"></a>

## UE::Cameras::FCameraRigAssetEditorCommands::FCameraRigAssetEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraRigAssetEditorCommands.cpp, строка 17 · function

```
UE::Cameras::FCameraRigAssetEditorCommands::FCameraRigAssetEditorCommands()
```

AST · строки 17–25

```
18 Инициализирует — : TCommands<FCameraRigAssetEditorCommands>( "CameraRigAssetEditor", LOCTEXT("CameraRigAssetEditor", "Camera Rig Asset Editor"), NAME_None, FGameplayCamerasEditorStyle::Get()->GetStyleSetName() )
24 Пустое тело функции.
```

<a id="sym-109021"></a>

## UE::Cameras::FCameraRigAssetEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraRigAssetEditorCommands.cpp, строка 27 · function

```
void UE::Cameras::FCameraRigAssetEditorCommands::RegisterCommands()
```

AST · строки 27–48

```
29 Вызывает UI_COMMAND(Build, "Build", "Builds the asset and refreshes it in PIE", EUserInterfaceActionType::Button, FInputChord(EKeys::F7))
32 Вызывает UI_COMMAND(ShowNodeHierarchy, "Node Hierarchy", "Shows the node hierarchy of this camera rig", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(ShowTransitions, "Transitions", "Shows the transitions of this camera rig", EUserInterfaceActionType::ToggleButton, FInputChord())
37 Вызывает UI_COMMAND(ShowMessages, "Messages", "Shows the message log for this camera rig", EUserInterfaceActionType::ToggleButton, FInputChord())
39 Вызывает UI_COMMAND(FindInCameraRig, "Search", "Searches for nodes in this camera rig", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Control))
41 Вызывает UI_COMMAND(FocusHome, "Home", "Focuses the graph canvas back on the root node", EUserInterfaceActionType::Button, FInputChord())
44 Вызывает UI_COMMAND(RenameInterfaceParameter, "Rename Interface Parameter", "Renames the selected interface parameter", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
46 Вызывает UI_COMMAND(DeleteInterfaceParameter, "Delete Interface Parameter", "Deletes the selected interface parameter(s)", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
```

<a id="sym-109022"></a>

## UE::Cameras::FCameraRigTransitionEditorCommands::FCameraRigTransitionEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraRigTransitionEditorCommands.cpp, строка 17 · function

```
UE::Cameras::FCameraRigTransitionEditorCommands::FCameraRigTransitionEditorCommands()
```

AST · строки 17–25

```
18 Инициализирует — : TCommands<FCameraRigTransitionEditorCommands>( "CameraRigTransitionEditor", LOCTEXT("CameraRigTransitionEditor", "Camera Rig Transition Editor"), NAME_None, FGameplayCamerasEditorStyle::Get()->GetStyleSetName() )
24 Пустое тело функции.
```

<a id="sym-109023"></a>

## UE::Cameras::FCameraRigTransitionEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraRigTransitionEditorCommands.cpp, строка 27 · function

```
void UE::Cameras::FCameraRigTransitionEditorCommands::RegisterCommands()
```

AST · строки 27–33

```
29 Вызывает UI_COMMAND(FindInTransitions, "Search", "Searches for nodes in these transitions", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Control))
31 Вызывает UI_COMMAND(FocusHome, "Home", "Focuses the graph canvas back on the root node", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-109024"></a>

## UE::Cameras::FCameraShakeAssetEditorCommands::FCameraShakeAssetEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraShakeAssetEditorCommands.cpp, строка 17 · function

```
UE::Cameras::FCameraShakeAssetEditorCommands::FCameraShakeAssetEditorCommands()
```

AST · строки 17–25

```
18 Инициализирует — : TCommands<FCameraShakeAssetEditorCommands>( "CameraShakeAssetEditor", LOCTEXT("CameraShakeAssetEditor", "Camera Shake Asset Editor"), NAME_None, FGameplayCamerasEditorStyle::Get()->GetStyleSetName() )
24 Пустое тело функции.
```

<a id="sym-109025"></a>

## UE::Cameras::FCameraShakeAssetEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraShakeAssetEditorCommands.cpp, строка 27 · function

```
void UE::Cameras::FCameraShakeAssetEditorCommands::RegisterCommands()
```

AST · строки 27–43

```
29 Вызывает UI_COMMAND(Build, "Build", "Builds the asset and refreshes it in PIE", EUserInterfaceActionType::Button, FInputChord(EKeys::F7))
32 Вызывает UI_COMMAND(ShowMessages, "Messages", "Shows the message log for this camera rig", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(FindInCameraShake, "Search", "Searches for nodes in this camera rig", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Control))
36 Вызывает UI_COMMAND(FocusHome, "Home", "Focuses the graph canvas back on the root node", EUserInterfaceActionType::Button, FInputChord())
39 Вызывает UI_COMMAND(RenameInterfaceParameter, "Rename Interface Parameter", "Renames the selected interface parameter", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
41 Вызывает UI_COMMAND(DeleteInterfaceParameter, "Delete Interface Parameter", "Deletes the selected interface parameter(s)", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
```

<a id="sym-109026"></a>

## UE::Cameras::FCameraVariableCollectionEditorCommands::FCameraVariableCollectionEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraVariableCollectionEditorCommands.cpp, строка 17 · function

```
UE::Cameras::FCameraVariableCollectionEditorCommands::FCameraVariableCollectionEditorCommands()
```

AST · строки 17–25

```
18 Инициализирует — : TCommands<FCameraVariableCollectionEditorCommands>( "CameraVariableCollectionEditor", LOCTEXT("CameraVariableCollectionEditor", "Camera Variable Collection Editor"), NAME_None, FGameplayCamerasEditorStyle::Get()->GetStyleSetName() )
24 Пустое тело функции.
```

<a id="sym-109027"></a>

## UE::Cameras::FCameraVariableCollectionEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/CameraVariableCollectionEditorCommands.cpp, строка 27 · function

```
void UE::Cameras::FCameraVariableCollectionEditorCommands::RegisterCommands()
```

AST · строки 27–35

```
29 Вызывает UI_COMMAND(CreateVariable, "Create Variable", "Adds a new camera variable to the collection", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(RenameVariable, "Rename Variable", "Renames a camera variable", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
33 Вызывает UI_COMMAND(DeleteVariable, "Delete Variable", "Removes a camera variable from the collection", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
```

<a id="sym-109028"></a>

## UE::Cameras::FGameplayCamerasDebuggerCommands::FGameplayCamerasDebuggerCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/GameplayCamerasDebuggerCommand.cpp, строка 15 · function

```
UE::Cameras::FGameplayCamerasDebuggerCommands::FGameplayCamerasDebuggerCommands()
```

AST · строки 15–23

```
16 Инициализирует — : TCommands<FGameplayCamerasDebuggerCommands>( "GameplayCameras_Debugger", NSLOCTEXT("Contexts", "GameplayCameras_Debugger", "Gameplay Cameras Debugger"), NAME_None, FAppStyle::GetAppStyleSetName() )
22 Пустое тело функции.
```

<a id="sym-109029"></a>

## UE::Cameras::FGameplayCamerasDebuggerCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/GameplayCamerasDebuggerCommand.cpp, строка 25 · function

```
void UE::Cameras::FGameplayCamerasDebuggerCommands::RegisterCommands()
```

AST · строки 25–32

```
27 Вызывает UI_COMMAND( EnableDebugInfo, "Enable Debug Info", "Shows Gameplay Cameras debugging information in the game", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-109030"></a>

## UE::Cameras::FObjectTreeGraphEditorCommands::FObjectTreeGraphEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/ObjectTreeGraphEditorCommands.cpp, строка 15 · function

```
UE::Cameras::FObjectTreeGraphEditorCommands::FObjectTreeGraphEditorCommands()
```

AST · строки 15–23

```
16 Инициализирует — : TCommands<FObjectTreeGraphEditorCommands>( "ObjectTreeGraphEditor", LOCTEXT("ObjectTreeGraphEditor", "Object Tree Graph Editor"), NAME_None, FGameplayCamerasEditorStyle::Get()->GetStyleSetName() )
22 Пустое тело функции.
```

<a id="sym-109031"></a>

## UE::Cameras::FObjectTreeGraphEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Commands/ObjectTreeGraphEditorCommands.cpp, строка 25 · function

```
void UE::Cameras::FObjectTreeGraphEditorCommands::RegisterCommands()
```

AST · строки 25–33

```
27 Вызывает UI_COMMAND(InsertArrayItemPinBefore, "Insert Item Pin Before", "Insert array item pin before this pin", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(InsertArrayItemPinAfter, "Insert Item Pin After", "Insert array item pin after this pin", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(RemoveArrayItemPin, "Remove Item Pin", "Remove array item pin", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-109032"></a>

## SVerticalResizeBox::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.cpp, строка 10 · function

```
void SVerticalResizeBox::Construct(const FArguments & InArgs)
```

AST · строки 10–28

```
12 Записывает в ContentHeight значение InArgs._ContentHeight
13 Записывает в HandleHeight значение InArgs._HandleHeight
14 Записывает в HandleColor значение InArgs._HandleColor
15 Записывает в HandleHighlightColor значение InArgs._HandleHighlightColor
16 Записывает в HandleBrush значение FSlateColorBrush(FLinearColor::White)
17 Записывает в ContentHeightChanged значение InArgs._ContentHeightChanged
19 Операция — ChildSlot [ SNew(SBox) .HeightOverride(this, &SVerticalResizeBox::GetHeightOverride) .Padding(FMargin(0, 0, 0, HandleHeight)) [ InArgs._Content.Widget ] ]
```

<a id="sym-109033"></a>

## SVerticalResizeBox::OnMouseButtonDown

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.cpp, строка 30 · function

```
FReply SVerticalResizeBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 30–43

```
32 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
34   Объявляет — FVector2f MouseLocation = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
35   Если (MyGeometry.GetLocalSize().Y - MouseLocation.Y < HandleHeight)
37     Записывает в DragStartLocation значение MouseLocation.Y
38     Записывает в DragStartContentHeight значение ContentHeight.Get()
39     Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
42 Возвращает FReply::Unhandled()
```

<a id="sym-109034"></a>

## SVerticalResizeBox::OnMouseButtonUp

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.cpp, строка 45 · function

```
FReply SVerticalResizeBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 45–52

```
47 Если (this->HasMouseCapture())
49   Возвращает FReply::Handled().ReleaseMouseCapture()
51 Возвращает FReply::Unhandled()
```

<a id="sym-109035"></a>

## SVerticalResizeBox::OnMouseMove

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.cpp, строка 54 · function

```
FReply SVerticalResizeBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 54–72

```
56 Объявляет — FVector2f MouseLocation = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
57 Записывает в LastMouseLocation значение MouseLocation.Y
58 Если (this->HasMouseCapture())
60   Объявляет — float NewContentHeight = DragStartContentHeight + (MouseLocation.Y - DragStartLocation);
61   Если (ContentHeight.IsBound() && ContentHeightChanged.IsBound())
63     Вызывает ContentHeightChanged.Execute(NewContentHeight)
65   Иначе
67     Записывает в ContentHeight значение NewContentHeight
69   Возвращает FReply::Handled()
71 Возвращает FReply::Unhandled()
```

<a id="sym-109036"></a>

## SVerticalResizeBox::OnCursorQuery

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.cpp, строка 74 · function

```
FCursorReply SVerticalResizeBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 74–82

```
76 Объявляет — FVector2f CursorLocation = MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition());
77 Если (MyGeometry.GetLocalSize().Y - CursorLocation.Y < HandleHeight)
79   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
81 Возвращает FCursorReply::Unhandled()
```

<a id="sym-109037"></a>

## SVerticalResizeBox::OnPaint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.cpp, строка 84 · function

```
int32 SVerticalResizeBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 84–111

```
86 Объявляет — FLinearColor HandleBoxColor;
87 Объявляет — int32 HandleLayerId = LayerId + 1;
88 Объявляет — FVector2f LocalSize = AllottedGeometry.GetLocalSize();
89 Если (IsHovered() && LastMouseLocation.IsSet() && LastMouseLocation.GetValue() >= LocalSize.Y - HandleHeight && LastMouseLocation.GetValue() <= LocalSize.Y)
91   Записывает в HandleBoxColor значение HandleHighlightColor.Get()
93 Иначе
95   Записывает в HandleBoxColor значение HandleColor.Get()
98 Объявляет — FVector2f HandleLocation(0, AllottedGeometry.GetLocalSize().Y - HandleHeight);
99 Объявляет — FVector2f HandleSize(AllottedGeometry.GetLocalSize().X, HandleHeight);
100 Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, HandleLayerId, AllottedGeometry.ToPaintGeometry(HandleSize, FSlateLayoutTransform(HandleLocation)), &HandleBrush, ESlateDrawEffect::None, HandleBoxColor )
110 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyClippingRect, OutDrawElements, HandleLayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-109038"></a>

## SVerticalResizeBox::GetHeightOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.cpp, строка 113 · function

```
FOptionalSize SVerticalResizeBox::GetHeightOverride() const
```

AST · строки 113–116

```
115 Возвращает ContentHeight.Get() + HandleHeight
```

<a id="sym-109039"></a>

## SVerticalResizeBox::DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 17 · prototype

```
SVerticalResizeBox::DECLARE_DELEGATE_OneParam(FOnContentHeightChanged,float)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentHeightChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-109040"></a>

## SVerticalResizeBox::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 20 · function

```
SVerticalResizeBox::SLATE_BEGIN_ARGS(SVerticalResizeBox)
```

AST · строки 20–25

```
21 Инициализирует — : _HandleHeight(5) , _ContentHeight(50) , _HandleColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)) , _HandleHighlightColor(FLinearColor(1.0f, 1.0f, 1.0f, 0.5f))
25 Пустое тело функции.
```

<a id="sym-109041"></a>

## SVerticalResizeBox::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 26 · prototype

```
SVerticalResizeBox::SLATE_ARGUMENT(float,HandleHeight)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-109042"></a>

## SVerticalResizeBox::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 32 · prototype

```
SVerticalResizeBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-109043"></a>

## SVerticalResizeBox::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 34 · prototype

```
void SVerticalResizeBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0110.md#sym-109032)

<a id="sym-109044"></a>

## SVerticalResizeBox::OnMouseButtonDown

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 36 · prototype

```
FReply SVerticalResizeBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109033)

<a id="sym-109045"></a>

## SVerticalResizeBox::OnMouseButtonUp

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 37 · prototype

```
FReply SVerticalResizeBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109034)

<a id="sym-109046"></a>

## SVerticalResizeBox::OnMouseMove

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 38 · prototype

```
FReply SVerticalResizeBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109035)

<a id="sym-109047"></a>

## SVerticalResizeBox::OnCursorQuery

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 39 · prototype

```
FCursorReply SVerticalResizeBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109036)

<a id="sym-109048"></a>

## SVerticalResizeBox::OnPaint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 40 · prototype

```
int32 SVerticalResizeBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109037)

<a id="sym-109049"></a>

## SVerticalResizeBox::GetHeightOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Compat/SResizeBox.h, строка 43 · prototype

```
FOptionalSize SVerticalResizeBox::GetHeightOverride() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109038)

<a id="sym-109050"></a>

## UE::Cameras::FGameplayCameraComponentVisualizer::DrawVisualization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ComponentVisualizers/GameplayCameraComponentVisualizer.cpp, строка 10 · function

```
void UE::Cameras::FGameplayCameraComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-109051"></a>

## UE::Cameras::FGameplayCameraComponentVisualizer::DrawVisualizationHUD

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ComponentVisualizers/GameplayCameraComponentVisualizer.cpp, строка 14 · function

```
void UE::Cameras::FGameplayCameraComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 14–20

```
16 Если (const UGameplayCameraComponentBase* GameplayCameraComponent = Cast<const UGameplayCameraComponentBase>(Component))
18   Вызывает GameplayCameraComponent->OnDrawVisualizationHUD(Viewport, View, Canvas)
```

<a id="sym-109052"></a>

## UE::Cameras::FGameplayCameraComponentVisualizer::DrawVisualization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ComponentVisualizers/GameplayCameraComponentVisualizer.h, строка 19 · prototype

```
void UE::Cameras::FGameplayCameraComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0110.md#sym-109050)

Комментарий исходника

```
FComponentVisualizer interface.
```

<a id="sym-109053"></a>

## UE::Cameras::FGameplayCameraComponentVisualizer::DrawVisualizationHUD

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/ComponentVisualizers/GameplayCameraComponentVisualizer.h, строка 20 · prototype

```
void UE::Cameras::FGameplayCameraComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0110.md#sym-109051)

<a id="sym-109054"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.cpp, строка 14 · function

```
UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-109055"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.cpp, строка 18 · function

```
UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem(FCurvePropertyInfo && InInfo)
```

AST · строки 18–21

```
19 Инициализирует — : Info(MoveTemp(InInfo))
20 Пустое тело функции.
```

<a id="sym-109056"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.cpp, строка 23 · function

```
UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem(const FText & InDisplayName,TWeakObjectPtr<> InWeakOwner)
```

AST · строки 23–27

```
25 Записывает в Info.DisplayName значение InDisplayName
26 Записывает в Info.WeakOwner значение InWeakOwner
```

<a id="sym-109057"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.cpp, строка 29 · function

```
UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem(FRichCurve * InRichCurve,const FText & InCurveName,const FLinearColor & InCurveColor,TWeakObjectPtr<> InWeakOwner)
```

AST · строки 29–35

```
31 Записывает в Info.Curve значение InRichCurve
32 Записывает в Info.DisplayName значение InCurveName
33 Записывает в Info.Color значение InCurveColor
34 Записывает в Info.WeakOwner значение InWeakOwner
```

<a id="sym-109058"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::GenerateCurveEditorTreeWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.cpp, строка 37 · function

```
TSharedPtr<SWidget> UE::Cameras::FCurvePropertyEditorTreeItem::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 37–63

```
39 Если (InColumnName == ColumnNames.Label)
41   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(4.f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(STextBlock) .Text(Info.DisplayName) .ColorAndOpacity(FSlateColor(Info.Color)) ]
53 Иначе
53   Если (InColumnName == ColumnNames.SelectHeader)
55     Возвращает SNew(SCurveEditorTreeSelect, InCurveEditor, InTreeItemID, TableRow)
57   Иначе
57     Если (InColumnName == ColumnNames.PinHeader)
59       Возвращает SNew(SCurveEditorTreePin, InCurveEditor, InTreeItemID, TableRow)
62 Возвращает nullptr
```

<a id="sym-109059"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::CreateCurveModels

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.cpp, строка 65 · function

```
void UE::Cameras::FCurvePropertyEditorTreeItem::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 65–74

```
67 Если (Info.Curve)
69   Объявляет — TUniquePtr<FRichCurveEditorModelRaw> NewCurve = MakeUnique<FRichCurveEditorModelRaw>(Info.Curve, Info.WeakOwner.Get());
70   Вызывает NewCurve->SetShortDisplayName(Info.DisplayName)
71   Вызывает NewCurve->SetColor(Info.Color)
72   Вызывает OutCurveModels.Add(MoveTemp(NewCurve))
```

<a id="sym-109060"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.h, строка 44 · prototype

```
UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem()
```

[Разбор связанной реализации](symbols-0110.md#sym-109054)

<a id="sym-109061"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.h, строка 45 · prototype

```
UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem(FCurvePropertyInfo && InInfo)
```

[Разбор связанной реализации](symbols-0110.md#sym-109055)

<a id="sym-109062"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.h, строка 46 · prototype

```
UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem(const FText & InDisplayName,TWeakObjectPtr<> InWeakOwner)
```

[Разбор связанной реализации](symbols-0110.md#sym-109056)

<a id="sym-109063"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.h, строка 47 · prototype

```
UE::Cameras::FCurvePropertyEditorTreeItem::FCurvePropertyEditorTreeItem(FRichCurve * InRichCurve,const FText & InCurveName,const FLinearColor & InCurveColor,TWeakObjectPtr<> InWeakOwner)
```

[Разбор связанной реализации](symbols-0110.md#sym-109057)

<a id="sym-109064"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::GetOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.h, строка 49 · function

```
UObject * UE::Cameras::FCurvePropertyEditorTreeItem::GetOwner() const
```

Возвращает результат Info.WeakOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Info.WeakOwner.Get()
```

<a id="sym-109065"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::GenerateCurveEditorTreeWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.h, строка 52 · prototype

```
TSharedPtr<SWidget> UE::Cameras::FCurvePropertyEditorTreeItem::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0110.md#sym-109058)

Комментарий исходника

```
ICurveEditorTreeItem interface.
```

<a id="sym-109066"></a>

## UE::Cameras::FCurvePropertyEditorTreeItem::CreateCurveModels

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/CurveEditor/CurvePropertyEditorTreeItem.h, строка 53 · prototype

```
void UE::Cameras::FCurvePropertyEditorTreeItem::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

[Разбор связанной реализации](symbols-0110.md#sym-109059)

<a id="sym-109067"></a>

## UE::Cameras::FCameraAssetParameterOverrideDataDetails::FCameraAssetParameterOverrideDataDetails

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 22 · function

```
UE::Cameras::FCameraAssetParameterOverrideDataDetails::FCameraAssetParameterOverrideDataDetails(TSharedPtr<IPropertyHandle> InStructPropertyHandle,TSharedPtr<IPropertyHandle> InParametersPropertyHandle,TSharedPtr<IPropertyUtilities> & InPropertyUtilities)
```

AST · строки 22–29

```
26 Инициализирует — : FPropertyBagInstanceDataDetails(InParametersPropertyHandle, InPropertyUtilities, true) , StructPropertyHandle(InStructPropertyHandle)
28 Пустое тело функции.
```

<a id="sym-109068"></a>

## UE::Cameras::FCameraAssetParameterOverrideDataDetails::FCameraAssetReferenceOverrideProvider::FCameraAssetReferenceOverrideProvider

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 35 · function

```
UE::Cameras::FCameraAssetParameterOverrideDataDetails::FCameraAssetReferenceOverrideProvider::FCameraAssetReferenceOverrideProvider(FCameraAssetReference & InCameraAssetReference)
```

AST · строки 35–38

```
36 Инициализирует — : CameraAssetReference(InCameraAssetReference)
37 Пустое тело функции.
```

<a id="sym-109069"></a>

## UE::Cameras::FCameraAssetParameterOverrideDataDetails::FCameraAssetReferenceOverrideProvider::IsPropertyOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 40 · function

```
bool UE::Cameras::FCameraAssetParameterOverrideDataDetails::FCameraAssetReferenceOverrideProvider::IsPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат CameraAssetReference.IsParameterOverridden с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает CameraAssetReference.IsParameterOverridden(PropertyID)
```

<a id="sym-109070"></a>

## UE::Cameras::FCameraAssetParameterOverrideDataDetails::FCameraAssetReferenceOverrideProvider::SetPropertyOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 45 · function

```
void UE::Cameras::FCameraAssetParameterOverrideDataDetails::FCameraAssetReferenceOverrideProvider::SetPropertyOverride(const FGuid PropertyID,const bool bIsOverridden) const
```

Передаёт управление CameraAssetReference.SetParameterOverridden с аргументами PropertyID, bIsOverridden. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает CameraAssetReference.SetParameterOverridden(PropertyID, bIsOverridden)
```

<a id="sym-109071"></a>

## UE::Cameras::FCameraAssetParameterOverrideDataDetails::HasPropertyOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 54 · function

```
bool UE::Cameras::FCameraAssetParameterOverrideDataDetails::HasPropertyOverrides() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-109072"></a>

## UE::Cameras::FCameraAssetParameterOverrideDataDetails::PreChangeOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 59 · function

```
void UE::Cameras::FCameraAssetParameterOverrideDataDetails::PreChangeOverrides()
```

Передаёт управление StructPropertyHandle->NotifyPreChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает StructPropertyHandle->NotifyPreChange()
```

<a id="sym-109073"></a>

## UE::Cameras::FCameraAssetParameterOverrideDataDetails::PostChangeOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 64 · function

```
void UE::Cameras::FCameraAssetParameterOverrideDataDetails::PostChangeOverrides()
```

AST · строки 64–68

```
66 Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
67 Вызывает StructPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-109074"></a>

## UE::Cameras::FCameraAssetParameterOverrideDataDetails::EnumeratePropertyBags

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 70 · function

```
void UE::Cameras::FCameraAssetParameterOverrideDataDetails::EnumeratePropertyBags(TSharedPtr<IPropertyHandle> PropertyBagHandle,const EnumeratePropertyBagFuncRef & Func) const
```

AST · строки 70–89

```
72 Вызывает StructPropertyHandle->EnumerateRawData([Func](void* RawData, const int32 DataIndex, const int32 NumDatas) { if (FCameraAssetReference* CameraAssetReference = static_cast<FCameraAssetReference*>(RawData)) { if (const UCameraAsset* CameraAsset = CameraAssetReference->GetCameraAsset()) { const FInstancedPropertyBag& DefaultParameters = CameraAsset->GetDefaultParameters(); FInstancedPropertyBag& Parameters = CameraAssetReference->GetParameters(); FCameraAssetReferenceOverrideProvider OverrideProvider(*CameraAssetReference); if (!Func(DefaultParameters, Parameters, OverrideProvider)) { return false; } } } return true; })
```

<a id="sym-109075"></a>

## UE::Cameras::FCameraAssetParameterOverrideDataDetails::EnumeratePropertyBags::__anon0ab50d6b0102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 73 · function

```
UE::Cameras::FCameraAssetParameterOverrideDataDetails::EnumeratePropertyBags::__anon0ab50d6b0102(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 73–88

```
72 Захват лямбды — [Func]
74 Если (FCameraAssetReference* CameraAssetReference = static_cast<FCameraAssetReference*>(RawData))
76   Если (const UCameraAsset* CameraAsset = CameraAssetReference->GetCameraAsset())
78     Объявляет — const FInstancedPropertyBag& DefaultParameters = CameraAsset->GetDefaultParameters();
79     Объявляет — FInstancedPropertyBag& Parameters = CameraAssetReference->GetParameters();
80     Объявляет — FCameraAssetReferenceOverrideProvider OverrideProvider(*CameraAssetReference);
81     Если (!Func(DefaultParameters, Parameters, OverrideProvider))
83       Возвращает false
87 Возвращает true
```

<a id="sym-109076"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 96 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Cameras::FCameraAssetReferenceDetailsCustomization::MakeInstance()
```

AST · строки 96–99

```
98 Возвращает MakeShared<FCameraAssetReferenceDetailsCustomization>()
```

<a id="sym-109077"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::~FCameraAssetReferenceDetailsCustomization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 101 · function

```
UE::Cameras::FCameraAssetReferenceDetailsCustomization::~FCameraAssetReferenceDetailsCustomization()
```

AST · строки 101–104

```
103 Вызывает FGameplayCamerasDelegates::OnCameraAssetBuilt().RemoveAll(this)
```

<a id="sym-109078"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 106 · function

```
void UE::Cameras::FCameraAssetReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 106–134

```
108 Записывает в StructPropertyHandle значение InStructPropertyHandle
109 Записывает в PropertyUtilities значение InCustomizationUtils.GetPropertyUtilities()
111 Записывает в CameraAssetPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCameraAssetReference, CameraAsset))
112 Записывает в ParametersPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCameraAssetReference, Parameters))
114 Вызывает CameraAssetPropertyHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP(this, &FCameraAssetReferenceDetailsCustomization::RebuildParametersIfNeeded))
117 Если (!GIsTransacting)
119   Вызывает RebuildParametersIfNeeded()
122 Операция — InHeaderRow .ShouldAutoExpand(true) .NameContent() [ CameraAssetPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ CameraAssetPropertyHandle->CreatePropertyValueWidgetWithCustomization(nullptr) ]
133 Вызывает FGameplayCamerasDelegates::OnCameraAssetBuilt().AddSP(this, &FCameraAssetReferenceDetailsCustomization::OnCameraAssetBuilt)
```

<a id="sym-109079"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 136 · function

```
void UE::Cameras::FCameraAssetReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 136–141

```
138 Объявляет — const TSharedRef<FCameraAssetParameterOverrideDataDetails> ParameterOverrideDataDetails = MakeShared<FCameraAssetParameterOverrideDataDetails>(StructPropertyHandle, ParametersPropertyHandle, PropertyUtilities);
140 Вызывает InChildrenBuilder.AddCustomBuilder(ParameterOverrideDataDetails)
```

<a id="sym-109080"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::OnCameraAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 143 · function

```
void UE::Cameras::FCameraAssetReferenceDetailsCustomization::OnCameraAssetBuilt(const UCameraAsset * InCameraAsset)
```

Передаёт управление RebuildParametersIfNeeded без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает RebuildParametersIfNeeded()
```

<a id="sym-109081"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraAssetReferenceDetailsCustomization.cpp, строка 148 · function

```
void UE::Cameras::FCameraAssetReferenceDetailsCustomization::RebuildParametersIfNeeded()
```

AST · строки 148–169

```
150 Объявляет — TArray<void*> RawData;
151 Вызывает StructPropertyHandle->AccessRawData(RawData)
153 Объявляет — bool bRebuiltAny = false;
155 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
157   Объявляет — FCameraAssetReference* CameraAssetReference = static_cast<FCameraAssetReference*>(RawData[Index]);
158   Если (CameraAssetReference)
160     Объявляет — const bool bRebuiltOne = CameraAssetReference->RebuildParametersIfNeeded();
161     Обновляет bRebuiltAny операцией |= с bRebuiltOne
165 Если (bRebuiltAny && PropertyUtilities)
167   Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-109082"></a>

## UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraObjectInterfaceParameterDetailsCustomization.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FCameraObjectInterfaceParameterDetailsCustomization>()
```

<a id="sym-109083"></a>

## UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::CustomizeDetails

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraObjectInterfaceParameterDetailsCustomization.cpp, строка 25 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 25–105

```
27 Объявляет — bool bFoundValidOuter = false;
28 Объявляет — UBaseCameraObject* CommonCameraObject = nullptr;
29 Объявляет — TSet<FGuid> ParameterGuids;
31 Объявляет — TArray<TWeakObjectPtr<UObject>> WeakObjects;
32 Вызывает DetailBuilder.GetObjectsBeingCustomized(WeakObjects)
33 Перебор — for (TWeakObjectPtr<UObject> WeakObj : WeakObjects)
35   Если (UCameraObjectInterfaceParameterBase* Obj = Cast<UCameraObjectInterfaceParameterBase>(WeakObj.Get()))
37     Вызывает ParameterGuids.Add(Obj->GetGuid())
39     Объявляет — UBaseCameraObject* CameraObject = Obj->GetTypedOuter<UBaseCameraObject>();
40     Если (!bFoundValidOuter && CameraObject)
42       Записывает в CommonCameraObject значение CameraObject
43       Записывает в bFoundValidOuter значение true
45     Иначе
45       Если (bFoundValidOuter && CommonCameraObject && CameraObject != CommonCameraObject)
47         Записывает в CommonCameraObject значение nullptr
51 Если (!CommonCameraObject)
53   Завершает вызов без значения
56 Объявляет — TArray<FName> PropertyNames;
57 Объявляет — FInstancedPropertyBag& DefaultParameters = CommonCameraObject->GetDefaultParameters();
58 Объявляет — const UPropertyBag* DefaultParametersStruct = DefaultParameters.GetPropertyBagStruct();
59 Если (DefaultParametersStruct)
61   Перебор — for (const FPropertyBagPropertyDesc& Item : DefaultParametersStruct->GetPropertyDescs())
63     Если (ParameterGuids.Contains(Item.ID))
65       Вызывает PropertyNames.Add(Item.Name)
70 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory( TEXT("DefaultValue"), LOCTEXT("DefaultValueCategory", "Default Value"));
78 Если (DefaultParametersStruct)
80   Объявляет — auto ModifyCommonCameraObject = [CommonCameraObject]() { CommonCameraObject->Modify(); };
81   Объявляет — TSharedRef<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(DefaultParametersStruct, DefaultParameters.GetMutableValue().GetMemory());
82   Перебор — for (FName PropertyName : PropertyNames)
84     Объявляет — FAddPropertyParams AddParams;
85     Вызывает AddParams.ForceShowProperty()
87     Объявляет — IDetailPropertyRow* PropertyRow = CategoryBuilder.AddExternalStructureProperty(StructOnScope, PropertyName, EPropertyLocation::Default, AddParams);
89     Объявляет — TSharedPtr<IPropertyHandle> DefaultValuePropertyHandle = PropertyRow->GetPropertyHandle();
90     Вызывает DefaultValuePropertyHandle->SetOnPropertyValuePreChange(FSimpleDelegate::CreateLambda(ModifyCommonCameraObject))
91     Вызывает DefaultValuePropertyHandle->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateLambda(ModifyCommonCameraObject))
92     Вызывает DefaultValuePropertyHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateLambda(ModifyCommonCameraObject))
96 Если (PropertyNames.Num() < ParameterGuids.Num())
98   Объявляет — FDetailWidgetRow& CustomRow = CategoryBuilder.AddCustomRow(LOCTEXT("UnbuiltDataRow", "Needs Building"));
99   Операция — CustomRow.WholeRowContent() [ SNew(STextBlock) .Text(LOCTEXT("NeedsBuildWarning", "Please build the asset to edit default parameter values")) ]
```

<a id="sym-109084"></a>

## UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::CustomizeDetails::__anon2a535f850102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraObjectInterfaceParameterDetailsCustomization.cpp, строка 80 · function

```
UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::CustomizeDetails::__anon2a535f850102()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [CommonCameraObject]
80 Вызывает CommonCameraObject->Modify()
```

<a id="sym-109085"></a>

## UE::Cameras::GetCameraParameterMetaDataToCopy

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 37 · function

```
TArrayView<FName> UE::Cameras::GetCameraParameterMetaDataToCopy()
```

AST · строки 37–45

```
39 Объявляет — static TArray<FName> MetaDataKeys{ TEXT("UIMin"), TEXT("UIMax"), TEXT("ClampMin"), TEXT("ClampMax"), TEXT("Units"), TEXT("ForceUnits") };
44 Возвращает MetaDataKeys
```

<a id="sym-109086"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::Register

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 47 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::Register(FPropertyEditorModule & PropertyEditorModule)
```

AST с фрагментами · строки 47–56

```
49 Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ PropertyEditorModule.RegisterCustomPropertyTypeLayout(\ F##ValueName##CameraParameter::StaticStruct()->GetFName(),\ FOnGetPropertyTypeCustomizationInstance::CreateLambda(\ []{ return MakeShared<F##ValueName##CameraParameterDetailsCustomization>(); }));
54 Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
55 Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
```

<a id="sym-109087"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::Unregister

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 58 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::Unregister(FPropertyEditorModule & PropertyEditorModule)
```

AST с фрагментами · строки 58–68

```
60 Если (UObjectInitialized())
62   Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ PropertyEditorModule.UnregisterCustomPropertyTypeLayout(\ F##ValueName##CameraParameter::StaticStruct()->GetFName());
65   Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
66   Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
```

<a id="sym-109088"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 70 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 70–197

```
73 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
74 Записывает в StructProperty значение PropertyHandle
77 Записывает в ValueProperty значение PropertyHandle->GetChildHandle("Value")
78 Записывает в VariableProperty значение PropertyHandle->GetChildHandle("Variable")
79 Вызывает ensure(ValueProperty && VariableProperty)
82 Перебор — for (const FName Key : GetCameraParameterMetaDataToCopy())
84   Объявляет — const FString& MetaDataValue = StructProperty->GetMetaData(Key);
85   Если (!MetaDataValue.IsEmpty())
87     Вызывает ValueProperty->SetInstanceMetaData(Key, MetaDataValue)
92 Записывает в VariableClass значение nullptr
93 Если (FObjectProperty* VariableObjectProperty = CastField<FObjectProperty>(VariableProperty->GetProperty()))
95   Записывает в VariableClass значение VariableObjectProperty->PropertyClass
97 Вызывает ensure(VariableClass)
101 Вызывает UpdateVariableInfo()
104 Объявляет — TSharedRef<SWidget> ValueWidget = ValueProperty->CreatePropertyValueWidgetWithCustomization(nullptr);
105 Вызывает ValueWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &FCameraParameterDetailsCustomization::IsValueEditorEnabled))
108 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> GameplayCamerasStyle = FGameplayCamerasEditorStyle::Get();
110 Операция — HeaderRow .NameContent() [ StructProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(100.f) .HAlign(HAlign_Fill) [ SAssignNew(LayoutBox, SHorizontalBox) +SHorizontalBox::Slot() .Padding(0) .FillWidth(1.f) [ ValueWidget ] +SHorizontalBox::Slot() .Padding(0) .AutoWidth() .HAlign(HAlign_Right) [ ValueProperty->CreateDefaultPropertyButtonWidgets() ] +SHorizontalBox::Slot() .Padding(2.f) .AutoWidth() [ SAssignNew(VariableBrowserButton, SComboButton) .HasDownArrow(true) .ContentPadding(1.f) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &FCameraParameterDetailsCustomization::IsCameraVariableBrowserEnabled) .ToolTipText(this, &FCameraParameterDetailsCustomization::GetCameraVariableBrowserToolTip) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(GameplayCamerasStyle->GetBrush("CameraParameter.VariableBrowser")) ] +SHorizontalBox::Slot() .FillWidth(0.3f) .Padding(2.f) .VAlign(VAlign_Center) [ SNew(SBox) .VAlign(VAlign_Center) .Visibility(this, &FCameraParameterDetailsCustomization::GetVariableInfoTextVisibility) .MaxDesiredWidth(this, &FCameraParameterDetailsCustomization::GetVariableInfoTextMaxWidth) [ SNew(STextBlock) .Text(this, &FCameraParameterDetailsCustomization::GetVariableInfoText) .MinDesiredWidth(20.f) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] +SHorizontalBox::Slot() .FillWidth(0.3f) .Padding(2.f) .VAlign(VAlign_Center) [ SNew(SBox) .VAlign(VAlign_Center) .Visibility(this, &FCameraParameterDetailsCustomization::GetVariableErrorTextVisibility) .MaxDesiredWidth(this, &FCameraParameterDetailsCustomization::GetVariableErrorTextMaxWidth) [ SNew(STextBlock) .Text(this, &FCameraParameterDetailsCustomization::GetVariableErrorText) .MinDesiredWidth(20.f) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .ColorAndOpacity(FStyleColors::Error) ] ] ] .OnGetMenuContent(this, &FCameraParameterDetailsCustomization::BuildCameraVariableBrowser) ] ]
193 Вызывает HeaderRow.OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FCameraParameterDetailsCustomization::IsResetToDefaultVisible), FResetToDefaultHandler::CreateSP(this, &FCameraParameterDetailsCustomization::OnResetToDefault)))
```

<a id="sym-109089"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 199 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 199–214

```
201 Объявляет — uint32 NumChildren = 0;
202 Объявляет — FPropertyAccess::Result Result = ValueProperty->GetNumChildren(NumChildren);
203 Если (Result == FPropertyAccess::Success)
205   Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
207     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = ValueProperty->GetChildHandle(Index);
208     Если (ChildProperty)
210       Вызывает ChildBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-109090"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 216 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::Tick(float DeltaTime)
```

Передаёт управление UpdateVariableInfo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–220

```
219 Вызывает UpdateVariableInfo()
```

<a id="sym-109091"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::UpdateVariableInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 222 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::UpdateVariableInfo()
```

AST · строки 222–272

```
224 Записывает в VariableInfo значение FCameraVariableInfo()
226 Если (StructProperty->IsValidHandle())
228   Вызывает StructProperty->EnumerateRawData( [this](void* RawData, const int32 ValueIndex, const int32 NumValues) { if (RawData) { VariableInfo.bHasNonUserOverride |= HasNonUserOverride(RawData); VariableInfo.bHasOverride |= HasOverride(RawData); } return true; })
240 Объявляет — UObject* VariableObject = nullptr;
241 Объявляет — FPropertyAccess::Result PropertyAccessResult = VariableProperty->GetValue(VariableObject);
242 Если (PropertyAccessResult == FPropertyAccess::Success)
244   Если (VariableObject)
246     Если (UCameraVariableAsset* Variable = Cast<UCameraVariableAsset>(VariableObject))
248       Записывает в VariableInfo.VariableValue значение ECameraVariableValue::Set
249       Записывает в VariableInfo.CommonVariable значение Variable
250       Записывает в VariableInfo.InfoText значение Variable->DisplayName.IsEmpty() ? FText::FromName(Variable->GetFName()) : FText::FromString(Variable->DisplayName)
254     Иначе
256       Записывает в VariableInfo.VariableValue значение ECameraVariableValue::Invalid
257       Записывает в VariableInfo.ErrorText значение LOCTEXT("InvalidVariableObject", "Invalid Variable")
262 Иначе
262   Если (PropertyAccessResult == FPropertyAccess::MultipleValues)
264     Записывает в VariableInfo.VariableValue значение ECameraVariableValue::MultipleSet
265     Записывает в VariableInfo.InfoText значение LOCTEXT("MultipleVariableValues", "Multiple Variables")
267   Иначе
269     Записывает в VariableInfo.VariableValue значение ECameraVariableValue::Invalid
270     Записывает в VariableInfo.ErrorText значение LOCTEXT("ErrorReadingVariable", "Error Reading Variable")
```

<a id="sym-109092"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::UpdateVariableInfo::__anoneaa570b00102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 230 · function

```
UE::Cameras::FCameraParameterDetailsCustomization::UpdateVariableInfo::__anoneaa570b00102(void* RawData, const int32 ValueIndex, const int32 NumValues)
```

Лямбда AST · строки 230–237

```
229 Захват лямбды — [this]
231 Если (RawData)
233   Обновляет VariableInfo.bHasNonUserOverride операцией |= с HasNonUserOverride(RawData)
234   Обновляет VariableInfo.bHasOverride операцией |= с HasOverride(RawData)
236 Возвращает true
```

<a id="sym-109093"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::BuildCameraVariableBrowser

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 274 · function

```
TSharedRef<SWidget> UE::Cameras::FCameraParameterDetailsCustomization::BuildCameraVariableBrowser()
```

AST · строки 274–324

```
276 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
277 Объявляет — const bool bCloseSelfOnly = true;
278 Объявляет — const bool bSearchable = false;
279 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, bCloseSelfOnly, &FCoreStyle::Get(), bSearchable);
281 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CameraVariableOperations", "Current Parameter"))
283 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GoToVariable", "Go to variable"), LOCTEXT("GoToVariable_ToolTip", "Open the referenced camera variable collection asset"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.BrowseContent"), FUIAction( FExecuteAction::CreateSP(this, &FCameraParameterDetailsCustomization::OnGoToVariable), FCanExecuteAction::CreateSP(this, &FCameraParameterDetailsCustomization::CanGoToVariable)) )
291 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearVariable", "Clear"), LOCTEXT("ClearVariable_ToolTip", "Clears the variable from the camera parameter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateSP(this, &FCameraParameterDetailsCustomization::OnClearVariable), FCanExecuteAction::CreateSP(this, &FCameraParameterDetailsCustomization::CanClearVariable)) )
300 Вызывает MenuBuilder.EndSection()
302 Объявляет — FCameraVariablePickerConfig PickerConfig;
303 Записывает в PickerConfig.CameraVariableClass значение VariableClass
304 Записывает в PickerConfig.InitialCameraVariableSelection значение VariableInfo.CommonVariable
305 Записывает в PickerConfig.CameraVariableCollectionSaveSettingsName значение TEXT("CameraParameterVariablePropertyPicker")
306 Записывает в PickerConfig.OnCameraVariableSelected значение FOnCameraVariableSelected::CreateSP( this, &FCameraParameterDetailsCustomization::OnSetVariable)
308 Объявляет — IGameplayCamerasEditorModule& GameplayCamerasEditorModule = IGameplayCamerasEditorModule::Get();
309 Объявляет — TSharedRef<SWidget> PickerWidget = GameplayCamerasEditorModule.CreateCameraVariablePicker(PickerConfig);
311 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CameraVariableBrowser", "Browse"))
313 Объявляет — TSharedRef<SWidget> VariableBrowser = SNew(SBox) .MinDesiredWidth(300.f) .MinDesiredHeight(300.f) [ PickerWidget ];
319 Вызывает MenuBuilder.AddWidget(VariableBrowser, FText(), true, false)
321 Вызывает MenuBuilder.EndSection()
323 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-109094"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::IsValueEditorEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 326 · function

```
bool UE::Cameras::FCameraParameterDetailsCustomization::IsValueEditorEnabled() const
```

Возвращает результат применения оператора ! к VariableInfo.bHasOverride.

AST · строки 326–331

```
330 Возвращает !VariableInfo.bHasOverride
```

<a id="sym-109095"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::IsCameraVariableBrowserEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 333 · function

```
bool UE::Cameras::FCameraParameterDetailsCustomization::IsCameraVariableBrowserEnabled() const
```

Возвращает результат применения оператора ! к VariableInfo.bHasNonUserOverride.

AST · строки 333–338

```
337 Возвращает !VariableInfo.bHasNonUserOverride
```

<a id="sym-109096"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetCameraVariableBrowserToolTip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 340 · function

```
FText UE::Cameras::FCameraParameterDetailsCustomization::GetCameraVariableBrowserToolTip() const
```

AST · строки 340–354

```
342 Если (!VariableInfo.bHasNonUserOverride)
344   Возвращает LOCTEXT( "SetVariable_ToolTip", "Selects a camera variable to drive this parameter")
348 Иначе
350   Возвращает LOCTEXT( "SetVariableDisabled_ToolTip", "This parameter is exposed by the camera rig and cannot be also driven by a camera variable")
```

<a id="sym-109097"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 356 · function

```
FText UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoText() const
```

AST · строки 356–359

```
358 Возвращает VariableInfo.InfoText
```

<a id="sym-109098"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoTextVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 361 · function

```
EVisibility UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoTextVisibility() const
```

AST · строки 361–365

```
363 Объявляет — const bool bShowVariableInfoText = !VariableInfo.InfoText.IsEmpty();
364 Возвращает bShowVariableInfoText ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-109099"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoTextMaxWidth

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 367 · function

```
FOptionalSize UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoTextMaxWidth() const
```

AST · строки 367–377

```
372 Объявляет — const float FixedSpace = 1.f + (2.f+ 16.f + 2.f) + (2.f + 16.f + 2.f) + 1.f;
374 Объявляет — const bool bShowVariableInfoText = !VariableInfo.InfoText.IsEmpty();
375 Объявляет — const float LayoutBoxWidth = LayoutBox ? LayoutBox->GetPaintSpaceGeometry().GetLocalSize().X : 0.f;
376 Возвращает bShowVariableInfoText ? FOptionalSize((LayoutBoxWidth - FixedSpace) / 3.f) : FOptionalSize(0)
```

<a id="sym-109100"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 379 · function

```
FText UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorText() const
```

AST · строки 379–382

```
381 Возвращает VariableInfo.ErrorText
```

<a id="sym-109101"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorTextVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 384 · function

```
EVisibility UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorTextVisibility() const
```

AST · строки 384–388

```
386 Объявляет — const bool bShowVariableErrorText = !VariableInfo.ErrorText.IsEmpty();
387 Возвращает bShowVariableErrorText ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-109102"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorTextMaxWidth

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 390 · function

```
FOptionalSize UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorTextMaxWidth() const
```

AST · строки 390–398

```
393 Объявляет — const float FixedSpace = 1.f + (2.f+ 16.f + 2.f) + (2.f + 16.f + 2.f) + 1.f;
395 Объявляет — const bool bShowVariableErrorText = !VariableInfo.ErrorText.IsEmpty();
396 Объявляет — const float LayoutBoxWidth = LayoutBox ? LayoutBox->GetPaintSpaceGeometry().GetLocalSize().X : 0.f;
397 Возвращает bShowVariableErrorText ? FOptionalSize((LayoutBoxWidth - FixedSpace) / 3.f) : FOptionalSize(0)
```

<a id="sym-109103"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::CanGoToVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 400 · function

```
bool UE::Cameras::FCameraParameterDetailsCustomization::CanGoToVariable() const
```

AST · строки 400–405

```
402 Объявляет — UObject* VariableObject = nullptr;
403 Объявляет — FPropertyAccess::Result PropertyAccessResult = VariableProperty->GetValue(VariableObject);
404 Возвращает PropertyAccessResult == FPropertyAccess::Success
```

<a id="sym-109104"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::OnGoToVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 407 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::OnGoToVariable()
```

AST · строки 407–427

```
409 Объявляет — UObject* VariableObject = nullptr;
410 Объявляет — FPropertyAccess::Result PropertyAccessResult = VariableProperty->GetValue(VariableObject);
411 Если (VariableObject && PropertyAccessResult == FPropertyAccess::Success)
413   Объявляет — UCameraVariableCollection* VariableCollection = VariableObject->GetTypedOuter<UCameraVariableCollection>();
414   Если (VariableCollection)
416     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(VariableCollection)
418     Объявляет — TSharedPtr<IToolkit> FoundToolkit = FToolkitManager::Get().FindEditorForAsset(VariableCollection);
419     Если (FoundToolkit)
421       Объявляет — TSharedPtr<FCameraVariableCollectionEditorToolkit> VariableCollectionToolkit = StaticCastSharedPtr<FCameraVariableCollectionEditorToolkit>(FoundToolkit);
423       Вызывает VariableCollectionToolkit->FocusWindow(VariableObject)
```

<a id="sym-109105"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::CanClearVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 429 · function

```
bool UE::Cameras::FCameraParameterDetailsCustomization::CanClearVariable() const
```

Возвращает результат VariableProperty->CanResetToDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает VariableProperty->CanResetToDefault()
```

<a id="sym-109106"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::OnClearVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 434 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::OnClearVariable()
```

Передаёт управление OnSetVariable с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 434–437

```
436 Вызывает OnSetVariable(nullptr)
```

<a id="sym-109107"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::OnSetVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 439 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::OnSetVariable(UCameraVariableAsset * InVariable)
```

AST · строки 439–468

```
441 Объявляет — TArray<void*> RawData;
442 Вызывает StructProperty->AccessRawData(RawData)
444 Объявляет — TArray<UObject*> OuterObjects;
445 Вызывает StructProperty->GetOuterObjects(OuterObjects)
447 Вызывает check(!OuterObjects.Num() || OuterObjects.Num() == RawData.Num())
450 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SetPropertyValue", "Set {0}"), StructProperty->GetPropertyDisplayName()));
453 Вызывает StructProperty->NotifyPreChange()
455 Цикл — for (int32 ValueIndex = 0; ValueIndex < RawData.Num(); ++ValueIndex)
457   Вызывает SetParameterVariable(RawData[ValueIndex], InVariable)
460 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
463 Объявляет — FPropertyChangedEvent ChangeEvent(StructProperty->GetProperty(), EPropertyChangeType::ValueSet, OuterObjects);
464 Вызывает PropertyUtilities->NotifyFinishedChangingProperties(ChangeEvent)
466 Вызывает PropertyUtilities->RequestForceRefresh()
467 Вызывает VariableBrowserButton->SetIsOpen(false)
```

<a id="sym-109108"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::IsResetToDefaultVisible

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 470 · function

```
bool UE::Cameras::FCameraParameterDetailsCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 470–476

```
475 Возвращает ValueProperty->CanResetToDefault() || VariableProperty->CanResetToDefault()
```

<a id="sym-109109"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::OnResetToDefault

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraParameterDetailsCustomizations.cpp, строка 478 · function

```
void UE::Cameras::FCameraParameterDetailsCustomization::OnResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 478–485

```
481 Вызывает ValueProperty->ResetToDefault()
482 Вызывает VariableProperty->ResetToDefault()
484 Вызывает PropertyUtilities->RequestForceRefresh()
```

<a id="sym-109110"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraRigAssetReferenceDetailsCustomization.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FCameraRigAssetReferenceDetailsCustomization>()
```

<a id="sym-109111"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::~FCameraRigAssetReferenceDetailsCustomization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraRigAssetReferenceDetailsCustomization.cpp, строка 26 · function

```
UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::~FCameraRigAssetReferenceDetailsCustomization()
```

AST · строки 26–29

```
28 Вызывает FGameplayCamerasDelegates::OnCameraRigAssetBuilt().RemoveAll(this)
```

<a id="sym-109112"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraRigAssetReferenceDetailsCustomization.cpp, строка 31 · function

```
void UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 31–59

```
33 Записывает в StructPropertyHandle значение InStructPropertyHandle
34 Записывает в PropertyUtilities значение InCustomizationUtils.GetPropertyUtilities()
36 Записывает в CameraRigAssetPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCameraRigAssetReference, CameraRig))
37 Записывает в ParametersPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCameraRigAssetReference, Parameters))
39 Вызывает CameraRigAssetPropertyHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP(this, &FCameraRigAssetReferenceDetailsCustomization::RebuildParametersIfNeeded))
42 Если (!GIsTransacting)
44   Вызывает RebuildParametersIfNeeded()
47 Операция — InHeaderRow .ShouldAutoExpand(true) .NameContent() [ CameraRigAssetPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ CameraRigAssetPropertyHandle->CreatePropertyValueWidgetWithCustomization(nullptr) ]
58 Вызывает FGameplayCamerasDelegates::OnCameraRigAssetBuilt().AddSP(this, &FCameraRigAssetReferenceDetailsCustomization::OnCameraRigAssetBuilt)
```

<a id="sym-109113"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraRigAssetReferenceDetailsCustomization.cpp, строка 61 · function

```
void UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 61–66

```
63 Объявляет — const TSharedRef<FCameraRigAssetParameterOverrideDataDetails> ParameterOverrideDataDetails = MakeShared<FCameraRigAssetParameterOverrideDataDetails>(StructPropertyHandle, ParametersPropertyHandle, PropertyUtilities);
65 Вызывает InChildrenBuilder.AddCustomBuilder(ParameterOverrideDataDetails)
```

<a id="sym-109114"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::OnCameraRigAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraRigAssetReferenceDetailsCustomization.cpp, строка 68 · function

```
void UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::OnCameraRigAssetBuilt(const UCameraRigAsset * CameraRig)
```

Передаёт управление RebuildParametersIfNeeded без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает RebuildParametersIfNeeded()
```

<a id="sym-109115"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraRigAssetReferenceDetailsCustomization.cpp, строка 73 · function

```
void UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::RebuildParametersIfNeeded()
```

AST · строки 73–94

```
75 Объявляет — TArray<void*> RawData;
76 Вызывает StructPropertyHandle->AccessRawData(RawData)
78 Объявляет — bool bRebuiltAny = false;
80 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
82   Объявляет — FCameraRigAssetReference* CameraRigAssetReference = static_cast<FCameraRigAssetReference*>(RawData[Index]);
83   Если (CameraRigAssetReference)
85     Объявляет — const bool bRebuiltOne = CameraRigAssetReference->RebuildParametersIfNeeded();
86     Обновляет bRebuiltAny операцией |= с bRebuiltOne
90 Если (bRebuiltAny && PropertyUtilities)
92   Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-109116"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraShakeAssetReferenceDetailsCustomization.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FCameraShakeAssetReferenceDetailsCustomization>()
```

<a id="sym-109117"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::~FCameraShakeAssetReferenceDetailsCustomization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraShakeAssetReferenceDetailsCustomization.cpp, строка 26 · function

```
UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::~FCameraShakeAssetReferenceDetailsCustomization()
```

AST · строки 26–29

```
28 Вызывает FGameplayCamerasDelegates::OnCameraShakeAssetBuilt().RemoveAll(this)
```

<a id="sym-109118"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraShakeAssetReferenceDetailsCustomization.cpp, строка 31 · function

```
void UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 31–59

```
33 Записывает в StructPropertyHandle значение InStructPropertyHandle
34 Записывает в PropertyUtilities значение InCustomizationUtils.GetPropertyUtilities()
36 Записывает в CameraShakeAssetPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCameraShakeAssetReference, CameraShake))
37 Записывает в ParametersPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCameraShakeAssetReference, Parameters))
39 Вызывает CameraShakeAssetPropertyHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP(this, &FCameraShakeAssetReferenceDetailsCustomization::RebuildParametersIfNeeded))
42 Если (!GIsTransacting)
44   Вызывает RebuildParametersIfNeeded()
47 Операция — InHeaderRow .ShouldAutoExpand(true) .NameContent() [ CameraShakeAssetPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ CameraShakeAssetPropertyHandle->CreatePropertyValueWidgetWithCustomization(nullptr) ]
58 Вызывает FGameplayCamerasDelegates::OnCameraShakeAssetBuilt().AddSP(this, &FCameraShakeAssetReferenceDetailsCustomization::OnCameraShakeAssetBuilt)
```

<a id="sym-109119"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraShakeAssetReferenceDetailsCustomization.cpp, строка 61 · function

```
void UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 61–66

```
63 Объявляет — const TSharedRef<FCameraShakeAssetParameterOverrideDataDetails> ParameterOverrideDataDetails = MakeShared<FCameraShakeAssetParameterOverrideDataDetails>(StructPropertyHandle, ParametersPropertyHandle, PropertyUtilities);
65 Вызывает InChildrenBuilder.AddCustomBuilder(ParameterOverrideDataDetails)
```

<a id="sym-109120"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::OnCameraShakeAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraShakeAssetReferenceDetailsCustomization.cpp, строка 68 · function

```
void UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::OnCameraShakeAssetBuilt(const UCameraShakeAsset * CameraShake)
```

Передаёт управление RebuildParametersIfNeeded без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает RebuildParametersIfNeeded()
```

<a id="sym-109121"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraShakeAssetReferenceDetailsCustomization.cpp, строка 73 · function

```
void UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::RebuildParametersIfNeeded()
```

AST · строки 73–94

```
75 Объявляет — TArray<void*> RawData;
76 Вызывает StructPropertyHandle->AccessRawData(RawData)
78 Объявляет — bool bRebuiltAny = false;
80 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
82   Объявляет — FCameraShakeAssetReference* CameraShakeAssetReference = static_cast<FCameraShakeAssetReference*>(RawData[Index]);
83   Если (CameraShakeAssetReference)
85     Объявляет — const bool bRebuiltOne = CameraShakeAssetReference->RebuildParametersIfNeeded();
86     Обновляет bRebuiltAny операцией |= с bRebuiltOne
90 Если (bRebuiltAny && PropertyUtilities)
92   Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-109122"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::Register

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 28 · function

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::Register(FPropertyEditorModule & PropertyEditorModule)
```

AST с фрагментами · строки 28–37

```
30 Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ PropertyEditorModule.RegisterCustomPropertyTypeLayout(\ F##ValueName##CameraVariableReference::StaticStruct()->GetFName(),\ FOnGetPropertyTypeCustomizationInstance::CreateLambda(\ []{ return MakeShared<F##ValueName##CameraVariableReferenceDetailsCustomization>(); }));
35 Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
36 Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
```

<a id="sym-109123"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::Unregister

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 39 · function

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::Unregister(FPropertyEditorModule & PropertyEditorModule)
```

AST с фрагментами · строки 39–49

```
41 Если (UObjectInitialized())
43   Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ PropertyEditorModule.UnregisterCustomPropertyTypeLayout(\ F##ValueName##CameraVariableReference::StaticStruct()->GetFName());
46   Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
47   Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
```

<a id="sym-109124"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 51 · function

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 51–113

```
53 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
55 Записывает в StructProperty значение PropertyHandle
56 Вызывает StructProperty->SetOnPropertyResetToDefault( FSimpleDelegate::CreateSP(this, &FCameraVariableReferenceDetailsCustomization::OnResetToDefault))
60 Записывает в VariableProperty значение PropertyHandle->GetChildHandle("Variable")
61 Вызывает ensure(VariableProperty)
63 Записывает в VariableClass значение nullptr
64 Если (FObjectProperty* VariableObjectProperty = CastField<FObjectProperty>(VariableProperty->GetProperty()))
66   Записывает в VariableClass значение VariableObjectProperty->PropertyClass
68 Вызывает ensure(VariableClass)
70 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> GameplayCamerasStyle = FGameplayCamerasEditorStyle::Get();
72 Операция — HeaderRow .NameContent() [ StructProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(100.f) .HAlign(HAlign_Fill) [ SAssignNew(VariableBrowserButton, SComboButton) .HasDownArrow(true) .ContentPadding(1.f) .ToolTipText(LOCTEXT("SetVariable_ToolTip", "Selects the camera variable")) .IsEnabled(this, &FCameraVariableReferenceDetailsCustomization::IsCameraVariableBrowserEnabled) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(GameplayCamerasStyle->GetBrush("CameraParameter.VariableBrowser")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FCameraVariableReferenceDetailsCustomization::GetVariableName) ] ] ] .OnGetMenuContent(this, &FCameraVariableReferenceDetailsCustomization::BuildCameraVariableBrowser) ]
```

<a id="sym-109125"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 115 · function

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-109126"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::BuildCameraVariableBrowser

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 119 · function

```
TSharedRef<SWidget> UE::Cameras::FCameraVariableReferenceDetailsCustomization::BuildCameraVariableBrowser()
```

AST · строки 119–171

```
121 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
122 Объявляет — const bool bCloseSelfOnly = true;
123 Объявляет — const bool bSearchable = false;
124 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, bCloseSelfOnly, &FCoreStyle::Get(), bSearchable);
126 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CameraVariableOperations", "Current Variable Reference"))
128 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearVariable", "Clear"), LOCTEXT("ClearVariable_ToolTip", "Clears the variable"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateSP(this, &FCameraVariableReferenceDetailsCustomization::OnClearVariable), FCanExecuteAction::CreateSP(this, &FCameraVariableReferenceDetailsCustomization::CanClearVariable)) )
137 Вызывает MenuBuilder.EndSection()
139 Объявляет — UCameraVariableAsset* CommonVariable = nullptr;
141 Объявляет — UObject* VariableObject = nullptr;
142 Объявляет — FPropertyAccess::Result PropertyAccessResult = VariableProperty->GetValue(VariableObject);
143 Если (PropertyAccessResult == FPropertyAccess::Success)
145   Записывает в CommonVariable значение Cast<UCameraVariableAsset>(VariableObject)
149 Объявляет — FCameraVariablePickerConfig PickerConfig;
150 Записывает в PickerConfig.CameraVariableClass значение VariableClass
151 Записывает в PickerConfig.InitialCameraVariableSelection значение CommonVariable
152 Записывает в PickerConfig.CameraVariableCollectionSaveSettingsName значение TEXT("CameraVariableReferencePicker")
153 Записывает в PickerConfig.OnCameraVariableSelected значение FOnCameraVariableSelected::CreateSP( this, &FCameraVariableReferenceDetailsCustomization::OnSetVariable)
155 Объявляет — IGameplayCamerasEditorModule& GameplayCamerasEditorModule = IGameplayCamerasEditorModule::Get();
156 Объявляет — TSharedRef<SWidget> PickerWidget = GameplayCamerasEditorModule.CreateCameraVariablePicker(PickerConfig);
158 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CameraVariableBrowser", "Browse"))
160 Объявляет — TSharedRef<SWidget> VariableBrowser = SNew(SBox) .MinDesiredWidth(300.f) .MinDesiredHeight(300.f) [ PickerWidget ];
166 Вызывает MenuBuilder.AddWidget(VariableBrowser, FText(), true, false)
168 Вызывает MenuBuilder.EndSection()
170 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-109127"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::IsCameraVariableBrowserEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 173 · function

```
bool UE::Cameras::FCameraVariableReferenceDetailsCustomization::IsCameraVariableBrowserEnabled() const
```

AST · строки 173–187

```
175 Объявляет — TArray<void*> RawData;
176 Вызывает StructProperty->AccessRawData(RawData)
178 Цикл — for (int32 ValueIndex = 0; ValueIndex < RawData.Num(); ++ValueIndex)
180   Если (HasNonUserOverride(RawData[ValueIndex]))
182     Возвращает false
186 Возвращает true
```

<a id="sym-109128"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::GetVariableName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 189 · function

```
FText UE::Cameras::FCameraVariableReferenceDetailsCustomization::GetVariableName() const
```

AST · строки 189–218

```
191 Объявляет — UObject* VariableObject = nullptr;
192 Объявляет — FPropertyAccess::Result PropertyAccessResult = VariableProperty->GetValue(VariableObject);
193 Если (PropertyAccessResult == FPropertyAccess::Success)
195   Если (VariableObject)
197     Если (UCameraVariableAsset* Variable = Cast<UCameraVariableAsset>(VariableObject))
199       Возвращает Variable->DisplayName.IsEmpty() ? FText::FromName(Variable->GetFName()) : FText::FromString(Variable->DisplayName)
203     Иначе
205       Возвращает LOCTEXT("InvalidVariableObject", "Invalid Variable")
208   Возвращает LOCTEXT("NullVariable", "None")
210 Иначе
210   Если (PropertyAccessResult == FPropertyAccess::MultipleValues)
212     Возвращает LOCTEXT("MultipleVariableValues", "Multiple Variables")
214   Иначе
216     Возвращает LOCTEXT("ErrorReadingVariable", "Error Reading Variable")
```

<a id="sym-109129"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::CanClearVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 220 · function

```
bool UE::Cameras::FCameraVariableReferenceDetailsCustomization::CanClearVariable() const
```

Возвращает результат VariableProperty->CanResetToDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает VariableProperty->CanResetToDefault()
```

<a id="sym-109130"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnClearVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 225 · function

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnClearVariable()
```

Передаёт управление OnSetVariable с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает OnSetVariable(nullptr)
```

<a id="sym-109131"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnSetVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 230 · function

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnSetVariable(UCameraVariableAsset * InVariable)
```

AST · строки 230–259

```
232 Объявляет — TArray<void*> RawData;
233 Вызывает StructProperty->AccessRawData(RawData)
235 Объявляет — TArray<UObject*> OuterObjects;
236 Вызывает StructProperty->GetOuterObjects(OuterObjects)
238 Вызывает check(!OuterObjects.Num() || OuterObjects.Num() == RawData.Num())
241 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SetPropertyValue", "Set {0}"), StructProperty->GetPropertyDisplayName()));
244 Вызывает StructProperty->NotifyPreChange()
246 Цикл — for (int32 ValueIndex = 0; ValueIndex < RawData.Num(); ++ValueIndex)
248   Вызывает SetReferenceVariable(RawData[ValueIndex], InVariable)
251 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
253 Объявляет — FPropertyChangedEvent ChangeEvent(StructProperty->GetProperty(), EPropertyChangeType::ValueSet, OuterObjects);
254 Вызывает PropertyUtilities->NotifyFinishedChangingProperties(ChangeEvent)
257 Вызывает PropertyUtilities->RequestForceRefresh()
258 Вызывает VariableBrowserButton->SetIsOpen(false)
```

<a id="sym-109132"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnResetToDefault

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/CameraVariableReferenceDetailsCustomizations.cpp, строка 261 · function

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnResetToDefault()
```

Передаёт управление PropertyUtilities->RequestForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает PropertyUtilities->RequestForceRefresh()
```

<a id="sym-109133"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/FilmbackCameraNodeDetailsCustomization.cpp, строка 26 · function

```
TSharedRef<IDetailCustomization> UE::Cameras::FFilmbackCameraNodeDetailsCustomization::MakeInstance()
```

AST · строки 26–29

```
28 Возвращает MakeShared<FFilmbackCameraNodeDetailsCustomization>()
```

<a id="sym-109134"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::CustomizeDetails

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/FilmbackCameraNodeDetailsCustomization.cpp, строка 31 · function

```
void UE::Cameras::FFilmbackCameraNodeDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–92

```
33 Объявляет — const FName SensorWidthPropertyName = GET_MEMBER_NAME_CHECKED(UFilmbackCameraNode, SensorWidth);
34 Объявляет — const FName SensorHeightPropertyName = GET_MEMBER_NAME_CHECKED(UFilmbackCameraNode, SensorHeight);
36 Записывает в SensorWidthProperty значение DetailBuilder.GetProperty(SensorWidthPropertyName)
37 Записывает в SensorHeightProperty значение DetailBuilder.GetProperty(SensorHeightPropertyName)
39 Вызывает DetailBuilder.HideProperty(SensorWidthProperty)
40 Вызывает DetailBuilder.HideProperty(SensorHeightProperty)
42 Объявляет — IDetailCategoryBuilder& FilmbackCategory = DetailBuilder.EditCategory(TEXT("Filmback"));
44 Объявляет — IDetailGroup& SensorSizeGroup = FilmbackCategory.AddGroup( TEXT("SensorSize"), LOCTEXT("SensorSizeRow", "Sensor Size"), false, true);
50 Объявляет — FDetailWidgetRow& FilmbackPresetsRow = SensorSizeGroup.AddWidgetRow();
51 Операция — FilmbackPresetsRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 1.0f)) .FillWidth(1) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("PropertyWindow.NoOverlayColor"))) .Padding(FMargin(0.0f, 2.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("SensorSizePresets", "Sensor Size Presets")) ] ] ] .ValueContent() .MaxDesiredWidth(0.f) [ SAssignNew(PresetComboBox, SComboBox<TSharedPtr<FText>>) .OptionsSource(&PresetComboList) .IsEnabled(this, &FFilmbackCameraNodeDetailsCustomization::IsPresetEnabled) .OnGenerateWidget(this, &FFilmbackCameraNodeDetailsCustomization::MakePresetComboWidget) .OnSelectionChanged(this, &FFilmbackCameraNodeDetailsCustomization::OnPresetChanged) .ContentPadding(2) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FFilmbackCameraNodeDetailsCustomization::GetPresetComboBoxContent) .ToolTipText(this, &FFilmbackCameraNodeDetailsCustomization::GetPresetComboBoxContent) ] ]
88 Вызывает SensorSizeGroup.AddPropertyRow(SensorWidthProperty.ToSharedRef())
89 Вызывает SensorSizeGroup.AddPropertyRow(SensorHeightProperty.ToSharedRef())
91 Вызывает BuildPresetComboList()
```

<a id="sym-109135"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::BuildPresetComboList

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/FilmbackCameraNodeDetailsCustomization.cpp, строка 94 · function

```
void UE::Cameras::FFilmbackCameraNodeDetailsCustomization::BuildPresetComboList()
```

AST · строки 94–106

```
96 Объявляет — const TArray<FNamedFilmbackPreset>& Presets = UCineCameraSettings::GetFilmbackPresets();
98 Объявляет — const int32 NumPresets = Presets.Num();
99 Вызывает PresetComboList.Reserve(NumPresets + 1)
101 Вызывает PresetComboList.Add(MakeShared<FText>(LOCTEXT("CustomPreset", "Custom...")))
102 Перебор — for (const FNamedFilmbackPreset& Preset : Presets)
104   Вызывает PresetComboList.Add(MakeShared<FText>(FText::FromString(Preset.Name)))
```

<a id="sym-109136"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::IsPresetEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/FilmbackCameraNodeDetailsCustomization.cpp, строка 108 · function

```
bool UE::Cameras::FFilmbackCameraNodeDetailsCustomization::IsPresetEnabled() const
```

AST · строки 108–118

```
110 Если (SensorHeightProperty && SensorWidthProperty)
112   Возвращает SensorHeightProperty->IsEditable() && SensorWidthProperty->IsEditable() && FSlateApplication::Get().GetNormalExecutionAttribute().Get()
117 Возвращает false
```

<a id="sym-109137"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::MakePresetComboWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/FilmbackCameraNodeDetailsCustomization.cpp, строка 120 · function

```
TSharedRef<SWidget> UE::Cameras::FFilmbackCameraNodeDetailsCustomization::MakePresetComboWidget(TSharedPtr<FText> InItem)
```

AST · строки 120–126

```
122 Возвращает SNew(STextBlock) .Text(*InItem) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-109138"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::OnPresetChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/FilmbackCameraNodeDetailsCustomization.cpp, строка 128 · function

```
void UE::Cameras::FFilmbackCameraNodeDetailsCustomization::OnPresetChanged(TSharedPtr<FText> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 128–155

```
130 Если (SelectInfo == ESelectInfo::Direct)
132   Завершает вызов без значения
135 Объявляет — const FString NewPresetName = NewSelection->ToString();
137 Объявляет — const TArray<FNamedFilmbackPreset>& Presets = UCineCameraSettings::GetFilmbackPresets();
138 Перебор — for (const FNamedFilmbackPreset& Preset : Presets)
140   Если (Preset.Name == NewPresetName)
142     Объявляет — const FName ParameterValueName = GET_MEMBER_NAME_CHECKED(FFloatCameraParameter, Value);
144     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeFilmbackPreset", "Change Filmback Preset"));
146     Объявляет — TSharedPtr<IPropertyHandle> SensorWidthValueProperty = SensorWidthProperty->GetChildHandle(ParameterValueName);
147     Объявляет — TSharedPtr<IPropertyHandle> SensorHeightValueProperty = SensorHeightProperty->GetChildHandle(ParameterValueName);
149     Вызывает SensorWidthValueProperty->SetValue(Preset.FilmbackSettings.SensorWidth)
150     Вызывает SensorHeightValueProperty->SetValue(Preset.FilmbackSettings.SensorHeight)
152     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-109139"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::GetPresetComboBoxContent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/FilmbackCameraNodeDetailsCustomization.cpp, строка 157 · function

```
FText UE::Cameras::FFilmbackCameraNodeDetailsCustomization::GetPresetComboBoxContent() const
```

AST · строки 157–187

```
159 Объявляет — const FName ParameterValueName = GET_MEMBER_NAME_CHECKED(FFloatCameraParameter, Value);
161 Объявляет — TSharedPtr<IPropertyHandle> SensorWidthValueProperty = SensorWidthProperty->GetChildHandle(ParameterValueName);
162 Объявляет — TSharedPtr<IPropertyHandle> SensorHeightValueProperty = SensorHeightProperty->GetChildHandle(ParameterValueName);
164 Объявляет — float CurSensorWidth;
165 Объявляет — float CurSensorHeight;
166 Если (SensorWidthValueProperty->GetValue(CurSensorWidth) == FPropertyAccess::MultipleValues || SensorHeightValueProperty->GetValue(CurSensorHeight) == FPropertyAccess::MultipleValues)
169   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
172 Объявляет — const TArray<FNamedFilmbackPreset>& Presets = UCineCameraSettings::GetFilmbackPresets();
173 Цикл — for (int32 PresetIndex = 0, NumPresets = Presets.Num(); PresetIndex < NumPresets; ++PresetIndex)
175   Объявляет — const FNamedFilmbackPreset& Preset(Presets[PresetIndex]);
176   Если ((Preset.FilmbackSettings.SensorWidth == CurSensorWidth) && (Preset.FilmbackSettings.SensorHeight == CurSensorHeight))
179     Если (PresetComboList.IsValidIndex(PresetIndex + 1))
181       Возвращает *PresetComboList[PresetIndex + 1]
186 Возвращает *PresetComboList[0]
```

<a id="sym-109140"></a>

## UE::Cameras::FRichCurveViewportInterface::FRichCurveViewportInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 67 · prototype

```
UE::Cameras::FRichCurveViewportInterface::FRichCurveViewportInterface()
```

[Разбор связанной реализации](symbols-0110.md#sym-109149)

<a id="sym-109141"></a>

## UE::Cameras::FRichCurveViewportInterface::~FRichCurveViewportInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 68 · prototype

```
UE::Cameras::FRichCurveViewportInterface::~FRichCurveViewportInterface()
```

[Разбор связанной реализации](symbols-0110.md#sym-109150)

<a id="sym-109142"></a>

## UE::Cameras::FRichCurveViewportInterface::UpdateDesiredSize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 70 · prototype

```
bool UE::Cameras::FRichCurveViewportInterface::UpdateDesiredSize(const FIntPoint & InDesiredSize)
```

[Разбор связанной реализации](symbols-0110.md#sym-109151)

<a id="sym-109143"></a>

## UE::Cameras::FRichCurveViewportInterface::GetRenderTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 72 · prototype

```
FRenderTarget * UE::Cameras::FRichCurveViewportInterface::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109152)

<a id="sym-109144"></a>

## UE::Cameras::FRichCurveViewportInterface::GetSize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 77 · prototype

```
FIntPoint UE::Cameras::FRichCurveViewportInterface::GetSize() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109158)

Комментарий исходника

```
ISlateViewport interface.
```

<a id="sym-109145"></a>

## UE::Cameras::FRichCurveViewportInterface::GetViewportRenderTargetTexture

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 78 · prototype

```
FSlateShaderResource * UE::Cameras::FRichCurveViewportInterface::GetViewportRenderTargetTexture() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109159)

<a id="sym-109146"></a>

## UE::Cameras::FRichCurveViewportInterface::RequiresVsync

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 79 · prototype

```
bool UE::Cameras::FRichCurveViewportInterface::RequiresVsync() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109160)

<a id="sym-109147"></a>

## UE::Cameras::FRichCurveViewportInterface::CreateTexture

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 83 · prototype

```
void UE::Cameras::FRichCurveViewportInterface::CreateTexture()
```

[Разбор связанной реализации](symbols-0110.md#sym-109153)

<a id="sym-109148"></a>

## UE::Cameras::FRichCurveViewportInterface::DestroyTexture

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 84 · prototype

```
void UE::Cameras::FRichCurveViewportInterface::DestroyTexture(bool bImmediately)
```

[Разбор связанной реализации](symbols-0110.md#sym-109155)

<a id="sym-109149"></a>

## UE::Cameras::FRichCurveViewportInterface::FRichCurveViewportInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 93 · function

```
UE::Cameras::FRichCurveViewportInterface::FRichCurveViewportInterface()
```

Передаёт управление CreateTexture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает CreateTexture()
```

<a id="sym-109150"></a>

## UE::Cameras::FRichCurveViewportInterface::~FRichCurveViewportInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 98 · function

```
UE::Cameras::FRichCurveViewportInterface::~FRichCurveViewportInterface()
```

Передаёт управление DestroyTexture с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает DestroyTexture(false)
```

<a id="sym-109151"></a>

## UE::Cameras::FRichCurveViewportInterface::UpdateDesiredSize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 103 · function

```
bool UE::Cameras::FRichCurveViewportInterface::UpdateDesiredSize(const FIntPoint & InDesiredSize)
```

AST · строки 103–117

```
105 Если (DesiredTextureSize == InDesiredSize)
107   Возвращает false
110 Вызывает DestroyTexture(true)
112 Записывает в DesiredTextureSize значение InDesiredSize
114 Вызывает CreateTexture()
116 Возвращает true
```

<a id="sym-109152"></a>

## UE::Cameras::FRichCurveViewportInterface::GetRenderTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 119 · function

```
FRenderTarget * UE::Cameras::FRichCurveViewportInterface::GetRenderTarget() const
```

AST · строки 119–122

```
121 Возвращает RenderTarget
```

<a id="sym-109153"></a>

## UE::Cameras::FRichCurveViewportInterface::CreateTexture

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 124 · function

```
void UE::Cameras::FRichCurveViewportInterface::CreateTexture()
```

AST · строки 124–149

```
126 Если (DesiredTextureSize.X == 0 || DesiredTextureSize.Y == 0)
128   Вызывает ensure(Texture == nullptr && RenderTarget == nullptr)
129   Завершает вызов без значения
132 Записывает в Texture значение new FSlateTexture2DRHIRef(DesiredTextureSize.X, DesiredTextureSize.Y, PF_B8G8R8A8, NULL, TexCreate_None)
133 Записывает в RenderTarget значение new FSlateTextureRenderTarget2DResource(FLinearColor::Black, DesiredTextureSize.X, DesiredTextureSize.Y, PF_B8G8R8A8, SF_Point, TA_Wrap, TA_Wrap, 0.0f)
135 Объявляет — FSlateTexture2DRHIRef* TexturePtr = Texture;
136 Объявляет — FSlateTextureRenderTarget2DResource* RenderTargetPtr = RenderTarget;
138 Вызывает ENQUEUE_RENDER_COMMAND(AssignRenderTarget)( [TexturePtr, RenderTargetPtr](FRHICommandList& RHICmdList) { if (TexturePtr && RenderTargetPtr) { TexturePtr->InitResource(RHICmdList); RenderTargetPtr->InitResource(RHICmdList); TexturePtr->SetRHIRef(RenderTargetPtr->GetTextureRHI(), RenderTargetPtr->GetSizeX(), RenderTargetPtr->GetSizeY()); } } )
```

<a id="sym-109154"></a>

## UE::Cameras::FRichCurveViewportInterface::CreateTexture::__anon62e8d7110102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 140 · function

```
UE::Cameras::FRichCurveViewportInterface::CreateTexture::__anon62e8d7110102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 140–147

```
139 Захват лямбды — [TexturePtr, RenderTargetPtr]
141 Если (TexturePtr && RenderTargetPtr)
143   Вызывает TexturePtr->InitResource(RHICmdList)
144   Вызывает RenderTargetPtr->InitResource(RHICmdList)
145   Вызывает TexturePtr->SetRHIRef(RenderTargetPtr->GetTextureRHI(), RenderTargetPtr->GetSizeX(), RenderTargetPtr->GetSizeY())
```

<a id="sym-109155"></a>

## UE::Cameras::FRichCurveViewportInterface::DestroyTexture

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 151 · function

```
void UE::Cameras::FRichCurveViewportInterface::DestroyTexture(bool bImmediately)
```

AST · строки 151–189

```
153 Если (Texture)
155   Объявляет — FSlateTexture2DRHIRef* TexturePtr = Texture;
156   Объявляет — FSlateTextureRenderTarget2DResource* RenderTargetPtr = RenderTarget;
158   Объявляет — auto DestroyTextureImpl = [TexturePtr, RenderTargetPtr]() { ENQUEUE_RENDER_COMMAND(DestroyTexture)( [TexturePtr, RenderTargetPtr](FRHICommandList& RHICmdList) { if (TexturePtr) { TexturePtr->ReleaseResource(); delete TexturePtr; } if (RenderTargetPtr) { RenderTargetPtr->ReleaseResource(); delete RenderTargetPtr; } } ); };
177   Если (bImmediately)
179     Вызывает DestroyTextureImpl()
181   Иначе
183     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(DestroyTextureImpl)
186   Записывает в Texture значение nullptr
187   Записывает в RenderTarget значение nullptr
```

<a id="sym-109156"></a>

## UE::Cameras::FRichCurveViewportInterface::DestroyTexture::__anon62e8d7110202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 159 · function

```
UE::Cameras::FRichCurveViewportInterface::DestroyTexture::__anon62e8d7110202()
```

Лямбда AST · строки 159–175

```
158 Захват лямбды — [TexturePtr, RenderTargetPtr]
160 Вызывает ENQUEUE_RENDER_COMMAND(DestroyTexture)( [TexturePtr, RenderTargetPtr](FRHICommandList& RHICmdList) { if (TexturePtr) { TexturePtr->ReleaseResource(); delete TexturePtr; } if (RenderTargetPtr) { RenderTargetPtr->ReleaseResource(); delete RenderTargetPtr; } } )
```

<a id="sym-109157"></a>

## UE::Cameras::FRichCurveViewportInterface::DestroyTexture::__anon62e8d7110202::__anon62e8d7110302

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 162 · function

```
UE::Cameras::FRichCurveViewportInterface::DestroyTexture::__anon62e8d7110202::__anon62e8d7110302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 162–173

```
161 Захват лямбды — [TexturePtr, RenderTargetPtr]
163 Если (TexturePtr)
165   Вызывает TexturePtr->ReleaseResource()
166   Операция — delete TexturePtr
168 Если (RenderTargetPtr)
170   Вызывает RenderTargetPtr->ReleaseResource()
171   Операция — delete RenderTargetPtr
```

<a id="sym-109158"></a>

## UE::Cameras::FRichCurveViewportInterface::GetSize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 191 · function

```
FIntPoint UE::Cameras::FRichCurveViewportInterface::GetSize() const
```

AST · строки 191–198

```
193 Если (Texture)
195   Возвращает FIntPoint(Texture->GetWidth(), Texture->GetHeight())
197 Возвращает FIntPoint::ZeroValue
```

<a id="sym-109159"></a>

## UE::Cameras::FRichCurveViewportInterface::GetViewportRenderTargetTexture

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 200 · function

```
FSlateShaderResource * UE::Cameras::FRichCurveViewportInterface::GetViewportRenderTargetTexture() const
```

AST · строки 200–203

```
202 Возвращает Texture
```

<a id="sym-109160"></a>

## UE::Cameras::FRichCurveViewportInterface::RequiresVsync

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 205 · function

```
bool UE::Cameras::FRichCurveViewportInterface::RequiresVsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 205–208

```
207 Возвращает false
```

<a id="sym-109161"></a>

## UE::Cameras::SRichCurveViewport::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 215 · function

```
UE::Cameras::SRichCurveViewport::SLATE_BEGIN_ARGS(SRichCurveViewport)
```

AST · строки 215–216

```
216 Пустое тело функции.
```

<a id="sym-109162"></a>

## UE::Cameras::SRichCurveViewport::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 217 · prototype

```
UE::Cameras::SRichCurveViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-109163"></a>

## UE::Cameras::SRichCurveViewport::AddCurve

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 221 · prototype

```
void UE::Cameras::SRichCurveViewport::AddCurve(FRichCurve * InCurve,const FText & InCurveName,const FLinearColor & InCurveColor,TWeakObjectPtr<> InWeakOwner)
```

[Разбор связанной реализации](symbols-0110.md#sym-109173)

<a id="sym-109164"></a>

## UE::Cameras::SRichCurveViewport::NumCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 222 · function

```
int32 UE::Cameras::SRichCurveViewport::NumCurves() const
```

Возвращает результат Curves.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает Curves.Num()
```

<a id="sym-109165"></a>

## UE::Cameras::SRichCurveViewport::InitializeCurveEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 224 · prototype

```
void UE::Cameras::SRichCurveViewport::InitializeCurveEditor(TSharedRef<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0110.md#sym-109174)

<a id="sym-109166"></a>

## UE::Cameras::SRichCurveViewport::InvalidateCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 226 · prototype

```
void UE::Cameras::SRichCurveViewport::InvalidateCurves()
```

[Разбор связанной реализации](symbols-0110.md#sym-109175)

<a id="sym-109167"></a>

## UE::Cameras::SRichCurveViewport::OnArrangeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 231 · prototype

```
void UE::Cameras::SRichCurveViewport::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109176)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-109168"></a>

## UE::Cameras::SRichCurveViewport::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 232 · prototype

```
void UE::Cameras::SRichCurveViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0110.md#sym-109177)

<a id="sym-109169"></a>

## UE::Cameras::SRichCurveViewport::GetViewportSize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 236 · prototype

```
FVector2D UE::Cameras::SRichCurveViewport::GetViewportSize() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109178)

<a id="sym-109170"></a>

## UE::Cameras::SRichCurveViewport::DrawCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 238 · prototype

```
void UE::Cameras::SRichCurveViewport::DrawCurves()
```

[Разбор связанной реализации](symbols-0110.md#sym-109179)

<a id="sym-109171"></a>

## UE::Cameras::SRichCurveViewport::DrawCurve

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 239 · prototype

```
void UE::Cameras::SRichCurveViewport::DrawCurve(FCanvas * Canvas,const FRichCurve * Curve,const FLinearColor & Color,float MinTime,float MaxTime,float MinValue,float MaxValue)
```

[Разбор связанной реализации](symbols-0110.md#sym-109180)

<a id="sym-109172"></a>

## UE::Cameras::SRichCurveViewport::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 260 · function

```
void UE::Cameras::SRichCurveViewport::Construct(const FArguments & InArgs)
```

AST · строки 260–270

```
262 Записывает в ViewportInterface значение MakeShared<FRichCurveViewportInterface>()
264 Операция — ChildSlot [ SAssignNew(Viewport, SViewport) .ViewportInterface(ViewportInterface) .ViewportSize(this, &SRichCurveViewport::GetViewportSize) ]
```

<a id="sym-109173"></a>

## UE::Cameras::SRichCurveViewport::AddCurve

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 272 · function

```
void UE::Cameras::SRichCurveViewport::AddCurve(FRichCurve * InCurve,const FText & InCurveName,const FLinearColor & InCurveColor,TWeakObjectPtr<> InWeakOwner)
```

AST · строки 272–276

```
274 Вызывает Curves.Add(FCurveInfo{ InCurve, InCurveName, InCurveColor, InWeakOwner })
275 Записывает в bNeedsRedraw значение true
```

<a id="sym-109174"></a>

## UE::Cameras::SRichCurveViewport::InitializeCurveEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 278 · function

```
void UE::Cameras::SRichCurveViewport::InitializeCurveEditor(TSharedRef<FCurveEditor> InCurveEditor)
```

AST · строки 278–294

```
280 Перебор — for (const FCurveInfo& CurveInfo : Curves)
282   Объявляет — FCurveEditorTreeItem* TreeItem = InCurveEditor->AddTreeItem(FCurveEditorTreeItemID::Invalid());
284   Объявляет — TSharedPtr<FCurvePropertyEditorTreeItem> TreeItemModel = MakeShared<FCurvePropertyEditorTreeItem>( CurveInfo.Curve, CurveInfo.CurveName, CurveInfo.CurveColor, CurveInfo.WeakOwner);
286   Записывает в TreeItemModel->Info.PropertyName значение CurveInfo.PropertyName
287   Вызывает TreeItem->SetStrongItem(TreeItemModel)
289   Перебор — for (const FCurveModelID& CurveModelID : TreeItem->GetOrCreateCurves(&InCurveEditor.Get()))
291     Вызывает InCurveEditor->PinCurve(CurveModelID)
```

<a id="sym-109175"></a>

## UE::Cameras::SRichCurveViewport::InvalidateCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 296 · function

```
void UE::Cameras::SRichCurveViewport::InvalidateCurves()
```

Выполняет присваивание bNeedsRedraw из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в bNeedsRedraw значение true
```

<a id="sym-109176"></a>

## UE::Cameras::SRichCurveViewport::OnArrangeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 301 · function

```
void UE::Cameras::SRichCurveViewport::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

Передаёт управление SCompoundWidget::OnArrangeChildren с аргументами AllottedGeometry, ArrangedChildren. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает SCompoundWidget::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-109177"></a>

## UE::Cameras::SRichCurveViewport::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 306 · function

```
void UE::Cameras::SRichCurveViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 306–320

```
308 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
310 Объявляет — const FVector2f LocalSize = AllottedGeometry.GetLocalSize();
311 Записывает в DesiredViewportSize значение FVector2D(LocalSize.X, 48)
313 Объявляет — const bool bSizeChanged = ViewportInterface->UpdateDesiredSize(FIntPoint((int32)LocalSize.X, (int32)LocalSize.Y));
314 Если (bSizeChanged || bNeedsRedraw)
316   Вызывает DrawCurves()
318   Записывает в bNeedsRedraw значение false
```

<a id="sym-109178"></a>

## UE::Cameras::SRichCurveViewport::GetViewportSize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 322 · function

```
FVector2D UE::Cameras::SRichCurveViewport::GetViewportSize() const
```

AST · строки 322–325

```
324 Возвращает DesiredViewportSize
```

<a id="sym-109179"></a>

## UE::Cameras::SRichCurveViewport::DrawCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 327 · function

```
void UE::Cameras::SRichCurveViewport::DrawCurves()
```

AST · строки 327–364

```
329 Если (Curves.IsEmpty())
331   Завершает вызов без значения
334 Объявляет — float MinTime, MaxTime;
335 Вызывает Curves[0].Curve->GetTimeRange(MinTime, MaxTime)
337 Объявляет — float MinValue, MaxValue;
338 Вызывает Curves[0].Curve->GetValueRange(MinValue, MaxValue)
340 Цикл — for (int32 CurveIndex = 1; CurveIndex < Curves.Num(); ++CurveIndex)
342   Объявляет — float CurMinTime, CurMaxTime;
343   Вызывает Curves[CurveIndex].Curve->GetTimeRange(CurMinTime, CurMaxTime)
345   Записывает в MinTime значение FMath::Min(MinTime, CurMinTime)
346   Записывает в MaxTime значение FMath::Max(MaxTime, CurMaxTime)
348   Объявляет — float CurMinValue, CurMaxValue;
349   Вызывает Curves[CurveIndex].Curve->GetValueRange(CurMinValue, CurMaxValue)
351   Записывает в MinValue значение FMath::Min(MinValue, CurMinValue)
352   Записывает в MaxValue значение FMath::Max(MaxValue, CurMaxValue)
355 Объявляет — FCanvas Canvas(ViewportInterface->GetRenderTarget(), NULL, FGameTime::GetTimeSinceAppStart(), GMaxRHIFeatureLevel);
356 Вызывает Canvas.Clear(FLinearColor::Black)
358 Перебор — for (const FCurveInfo& CurveInfo : Curves)
360   Вызывает DrawCurve(&Canvas, CurveInfo.Curve, CurveInfo.CurveColor, MinTime, MaxTime, MinValue, MaxValue)
363 Вызывает Canvas.Flush_GameThread()
```

<a id="sym-109180"></a>

## UE::Cameras::SRichCurveViewport::DrawCurve

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 366 · function

```
void UE::Cameras::SRichCurveViewport::DrawCurve(FCanvas * Canvas,const FRichCurve * Curve,const FLinearColor & Color,float MinTime,float MaxTime,float MinValue,float MaxValue)
```

AST · строки 366–423

```
368 Объявляет — const FVector2D TextureSize = Canvas->GetRenderTarget()->GetSizeXY();
369 Вызывает ensure(TextureSize.X > 0 && TextureSize.Y > 0)
371 Объявляет — const float TimeRange = (MaxTime - MinTime);
372 Объявляет — const float ValueRange = (MaxValue - MinValue);
374 Если (Curve->GetNumKeys() < 1 || TimeRange <= 0 || ValueRange <= 0)
376   Объявляет — FCanvasLineItem Line(FVector2D(0, TextureSize.Y / 2), FVector2D(TextureSize.X, TextureSize.Y / 2));
377   Записывает в Line.LineThickness значение 1.5
378   Вызывает Line.SetColor(FLinearColor::Gray)
379   Вызывает Line.Draw(Canvas)
380   Завершает вызов без значения
385 Объявляет — const float PaddingTime = 0.1f * TimeRange;
386 Объявляет — const float FullTimeRange = TimeRange + 2.f * PaddingTime;
387 Объявляет — const int32 NumSamples = TextureSize.X / 2.5;
388 Объявляет — const float TimeStep = FullTimeRange / NumSamples;
391 Объявляет — const float VerticalPadding = 5.f;
392 Объявляет — const float TimeToPixel = TextureSize.X / FullTimeRange;
393 Объявляет — const float ValueToPixel = (TextureSize.Y - 2.f * VerticalPadding) / ValueRange;
396 Объявляет — const FLinearColor PreviewColor = Color .CopyWithNewOpacity(GGameplayCamerasRichCurvePreviewOpacity) .Desaturate(GGameplayCamerasRichCurvePreviewDesaturation);
400 Объявляет — FVector2D PrevPos;
401 Объявляет — const float FirstTime = MinTime - PaddingTime;
402 Цикл — for (int32 Index = 0; Index < NumSamples; Index++)
404   Объявляет — const float Time = FirstTime + Index * TimeStep;
405   Объявляет — const float Value = Curve->Eval(Time);
406   Объявляет — const float NormalizedValue = (Value - MinValue) / ValueRange;
408   Объявляет — FVector2D Pos;
409   Записывает в Pos.X значение (Time - FirstTime) * TimeToPixel
410   Записывает в Pos.Y значение (TextureSize.Y - VerticalPadding) - (Value - MinValue) * ValueToPixel
412   Если (Index > 0)
414     Объявляет — FCanvasLineItem Line(PrevPos, Pos);
415     Записывает в Line.LineThickness значение 1.5
416     Вызывает Line.SetColor(PreviewColor)
417     Записывает в Line.BlendMode значение SE_BLEND_Translucent
418     Вызывает Line.Draw(Canvas)
421   Записывает в PrevPos значение Pos
```

<a id="sym-109181"></a>

## UE::Cameras::FRichCurveDetailsCustomization::Register

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 427 · function

```
void UE::Cameras::FRichCurveDetailsCustomization::Register(FPropertyEditorModule & PropertyEditorModule)
```

AST · строки 427–443

```
429 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( FCameraSingleCurve::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda( []{ return MakeShared<FRichSingleCurveDetailsCustomization>(); }))
434 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( FCameraVectorCurve::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda( []{ return MakeShared<FRichVectorCurveDetailsCustomization>(); }))
439 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( FCameraRotatorCurve::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda( []{ return MakeShared<FRichRotatorCurveDetailsCustomization>(); }))
```

<a id="sym-109182"></a>

## UE::Cameras::FRichCurveDetailsCustomization::Register::__anon62e8d7110402

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 432 · function

```
UE::Cameras::FRichCurveDetailsCustomization::Register::__anon62e8d7110402
```

Лямбда AST · строки 432–432

```
432 Захват лямбды — []
432 Возвращает MakeShared<FRichSingleCurveDetailsCustomization>()
```

<a id="sym-109183"></a>

## UE::Cameras::FRichCurveDetailsCustomization::Register::__anon62e8d7110502

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 437 · function

```
UE::Cameras::FRichCurveDetailsCustomization::Register::__anon62e8d7110502
```

Лямбда AST · строки 437–437

```
437 Захват лямбды — []
437 Возвращает MakeShared<FRichVectorCurveDetailsCustomization>()
```

<a id="sym-109184"></a>

## UE::Cameras::FRichCurveDetailsCustomization::Register::__anon62e8d7110602

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 442 · function

```
UE::Cameras::FRichCurveDetailsCustomization::Register::__anon62e8d7110602
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — []
442 Возвращает MakeShared<FRichRotatorCurveDetailsCustomization>()
```

<a id="sym-109185"></a>

## UE::Cameras::FRichCurveDetailsCustomization::Unregister

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 445 · function

```
void UE::Cameras::FRichCurveDetailsCustomization::Unregister(FPropertyEditorModule & PropertyEditorModule)
```

AST · строки 445–453

```
447 Если (UObjectInitialized())
449   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(FCameraSingleCurve::StaticStruct()->GetFName())
450   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(FCameraRotatorCurve::StaticStruct()->GetFName())
451   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(FCameraVectorCurve::StaticStruct()->GetFName())
```

<a id="sym-109186"></a>

## UE::Cameras::FRichCurveDetailsCustomization::~FRichCurveDetailsCustomization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 455 · function

```
UE::Cameras::FRichCurveDetailsCustomization::~FRichCurveDetailsCustomization()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-109187"></a>

## UE::Cameras::FRichCurveDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 460 · function

```
void UE::Cameras::FRichCurveDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 460–562

```
462 Записывает в PrivatePropertyHandle значение PropertyHandle
464 Вызывает PropertyHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP(this, &FRichCurveDetailsCustomization::OnPropertyValueChanged))
466 Вызывает PropertyHandle->SetOnPropertyResetToDefault( FSimpleDelegate::CreateSP(this, &FRichCurveDetailsCustomization::OnPropertyValueChanged))
469 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FRichCurveDetailsCustomization::OnObjectPropertyChanged)
471 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) .MinDesiredWidth(200.f) .MaxDesiredWidth(800.f) [ SAssignNew(HeaderLayout, SHorizontalBox) ]
484 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> GameplayCamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
486 Операция — HeaderLayout->AddSlot() .Padding(0.0f, 3.0f, 5.0f, 0.0f) .FillWidth(1.f) .FillContentWidth(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .Visibility(EVisibility::SelfHitTestInvisible) .Padding(FMargin(0.0f, 0.0f, 4.0f, 4.0f)) .BorderImage(FAppStyle::Get().GetBrush("PropertyEditor.AssetTileItem.DropShadow")) [ SNew(SOverlay) +SOverlay::Slot() .Padding(1.f) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FStyleDefaults::GetNoBrush()) .ToolTipText(LOCTEXT("CurvePreviewToolTip", "Preview of the curves")) [ SAssignNew(RichCurveViewport, SRichCurveViewport) ] ] +SOverlay::Slot() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("PropertyEditor.AssetThumbnailBorder")) ] ] ]
518 Операция — HeaderLayout->AddSlot() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(0.0f, 2.0f, 4.0f, 2.0f)) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.f) .HeightOverride(22.f) .ToolTipText(LOCTEXT("EditCurves", "Edit Curves")) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0.0f) .IsEnabled(!PropertyHandle->IsEditConst()) .OnClicked(this, &FRichCurveDetailsCustomization::OnFocusInCurvesTab) [ SNew(SImage) .Image(GameplayCamerasEditorStyle->GetBrush("CurveEditor.ShowInCurvesTab")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
547 Объявляет — TArray<void*> RawData;
548 Вызывает PropertyHandle->AccessRawData(RawData)
550 Объявляет — TArray<UObject*> OuterObjects;
551 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
553 Вызывает ensure(RawData.Num() == OuterObjects.Num())
555 Объявляет — const FText PropertyDisplayName = FText::FromName(PropertyHandle->GetProperty()->GetFName());
556 Объявляет — TSharedRef<SRichCurveViewport> RichCurveViewportRef = RichCurveViewport.ToSharedRef();
558 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
560   Вызывает AddCurves(PropertyHandle, RichCurveViewportRef, PropertyDisplayName, OuterObjects[Index], RawData[Index])
```

<a id="sym-109188"></a>

## UE::Cameras::FRichCurveDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 564 · function

```
void UE::Cameras::FRichCurveDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 564–584

```
566 Объявляет — TSharedRef<FCurveEditor> CurveEditor = CreateCurveEditor();
567 Объявляет — TSharedRef<SWidget> CurveEditorPanel = CreateCurveEditorPanel(CurveEditor);
571 Вызывает RichCurveViewport->InitializeCurveEditor(CurveEditor)
573 Операция — ChildBuilder.AddCustomRow(LOCTEXT("InlineCurveEditorSearchString", "Curve Editor")) .WholeRowContent() .HAlign(HAlign_Fill) .MinDesiredWidth(300.f) [ SNew(SVerticalResizeBox) .ContentHeight(300.f) [ CurveEditorPanel ] ]
```

<a id="sym-109189"></a>

## UE::Cameras::FRichCurveDetailsCustomization::OnPropertyValueChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 586 · function

```
void UE::Cameras::FRichCurveDetailsCustomization::OnPropertyValueChanged()
```

AST · строки 586–592

```
588 Если (RichCurveViewport)
590   Вызывает RichCurveViewport->InvalidateCurves()
```

<a id="sym-109190"></a>

## UE::Cameras::FRichCurveDetailsCustomization::OnObjectPropertyChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 594 · function

```
void UE::Cameras::FRichCurveDetailsCustomization::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 594–605

```
596 Если (RichCurveViewport && PropertyChangedEvent.Property == nullptr)
598   Объявляет — TArray<UObject*> OuterObjects;
599   Вызывает PrivatePropertyHandle->GetOuterObjects(OuterObjects)
600   Если (OuterObjects.Contains(Object))
602     Вызывает RichCurveViewport->InvalidateCurves()
```

<a id="sym-109191"></a>

## UE::Cameras::FRichCurveDetailsCustomization::OnFocusInCurvesTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 607 · function

```
FReply UE::Cameras::FRichCurveDetailsCustomization::OnFocusInCurvesTab()
```

AST · строки 607–620

```
609 Объявляет — TArray<UObject*> OuterObjects;
610 Вызывает PrivatePropertyHandle->GetOuterObjects(OuterObjects)
611 Если (OuterObjects.Num() > 0)
614   Вызывает PrivatePropertyHandle->SetExpanded(false)
616   Вызывает OnInvokeCurveEditorDelegate.Broadcast(OuterObjects[0], PrivatePropertyHandle->GetProperty()->GetFName())
619 Возвращает FReply::Handled()
```

<a id="sym-109192"></a>

## UE::Cameras::FRichCurveDetailsCustomization::CreateCurveEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 622 · function

```
TSharedRef<FCurveEditor> UE::Cameras::FRichCurveDetailsCustomization::CreateCurveEditor()
```

AST · строки 622–635

```
624 Объявляет — TSharedRef<FCurveEditor> CurveEditor = MakeShared<FCurveEditor>();
626 Объявляет — FCurveEditorInitParams InitParams;
627 Вызывает CurveEditor->InitCurveEditor(InitParams)
629 Записывает в CurveEditor->GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}")
631 Объявляет — TUniquePtr<ICurveEditorBounds> EditorBounds = MakeUnique<FStaticCurveEditorBounds>();
632 Вызывает CurveEditor->SetBounds(MoveTemp(EditorBounds))
634 Возвращает CurveEditor
```

<a id="sym-109193"></a>

## UE::Cameras::FRichCurveDetailsCustomization::CreateCurveEditorPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 637 · function

```
TSharedRef<SWidget> UE::Cameras::FRichCurveDetailsCustomization::CreateCurveEditorPanel(TSharedRef<FCurveEditor> CurveEditor)
```

AST · строки 637–685

```
640 Объявляет — TSharedRef<SCurveEditorPanel> CurveEditorPanel = SNew(SCurveEditorPanel, CurveEditor) .MinimumViewPanelHeight(50.0f);
645 Объявляет — TSharedPtr<FUICommandList> Commands = CurveEditorPanel->GetCommands();
646 Объявляет — TSharedPtr<FExtender> ToolbarExtender = CurveEditorPanel->GetToolbarExtender();
648 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(Commands, FMultiBoxCustomization::None, ToolbarExtender, true);
649 Вызывает ToolBarBuilder.BeginSection("Asset")
650 Вызывает ToolBarBuilder.EndSection()
651 Объявляет — TSharedRef<SWidget> ToolBarWidget = ToolBarBuilder.MakeWidget();
654 Объявляет — TSharedRef<SBorder> CurveEditorPanelWrapper = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(16.0f, 16.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ToolBarWidget //SNew(SHorizontalBox) //+SHorizontalBox::Slot() //.AutoWidth() //[ // SNew(STextBlock) // .Text(LOCTEXT("KeyDetails", "Key Details")) //] //+SHorizontalBox::Slot() //.FillWidth(1.f) //.HAlign(HAlign_Left) //[ // CurveEditorPanel->GetKeyDetailsView().ToSharedRef() //] ] +SVerticalBox::Slot() .FillHeight(1.f) [ CurveEditorPanel ] ];
684 Возвращает CurveEditorPanelWrapper
```

<a id="sym-109194"></a>

## UE::Cameras::FRichSingleCurveDetailsCustomization::AddCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 687 · function

```
void UE::Cameras::FRichSingleCurveDetailsCustomization::AddCurves(TSharedRef<IPropertyHandle> PropertyHandle,TSharedRef<SRichCurveViewport> InRichCurveViewport,const FText & PropertyDisplayName,UObject * OuterObject,void * RawData)
```

AST · строки 687–696

```
694 Объявляет — FCameraSingleCurve* SingleCurve = reinterpret_cast<FCameraSingleCurve*>(RawData);
695 Вызывает InRichCurveViewport->AddCurve(&SingleCurve->Curve, PropertyDisplayName, FLinearColor::Red, OuterObject)
```

<a id="sym-109195"></a>

## UE::Cameras::FRichRotatorCurveDetailsCustomization::AddCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 698 · function

```
void UE::Cameras::FRichRotatorCurveDetailsCustomization::AddCurves(TSharedRef<IPropertyHandle> PropertyHandle,TSharedRef<SRichCurveViewport> InRichCurveViewport,const FText & PropertyDisplayName,UObject * OuterObject,void * RawData)
```

AST · строки 698–717

```
705 Объявляет — static const FText CurvePropertyName = LOCTEXT("CurvePropertyNameFmt", "{0}.{1}");
707 Объявляет — FCameraRotatorCurve* RotatorCurve = reinterpret_cast<FCameraRotatorCurve*>(RawData);
708 Вызывает InRichCurveViewport->AddCurve( &RotatorCurve->Curves[0], FText::Format(CurvePropertyName, { PropertyDisplayName, LOCTEXT("Yaw", "Yaw") }), FLinearColor::Red, OuterObject)
711 Вызывает InRichCurveViewport->AddCurve( &RotatorCurve->Curves[1], FText::Format(CurvePropertyName, { PropertyDisplayName, LOCTEXT("Pitch", "Pitch") }), FLinearColor::Green, OuterObject)
714 Вызывает InRichCurveViewport->AddCurve( &RotatorCurve->Curves[2], FText::Format(CurvePropertyName, { PropertyDisplayName, LOCTEXT("Roll", "Roll") }), FLinearColor::Blue, OuterObject)
```

<a id="sym-109196"></a>

## UE::Cameras::FRichVectorCurveDetailsCustomization::AddCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Customizations/RichCurveDetailsCustomizations.cpp, строка 719 · function

```
void UE::Cameras::FRichVectorCurveDetailsCustomization::AddCurves(TSharedRef<IPropertyHandle> PropertyHandle,TSharedRef<SRichCurveViewport> InRichCurveViewport,const FText & PropertyDisplayName,UObject * OuterObject,void * RawData)
```

AST · строки 719–738

```
726 Объявляет — static const FText CurvePropertyName = LOCTEXT("CurvePropertyNameFmt", "{0}.{1}");
728 Объявляет — FCameraVectorCurve* VectorCurve = reinterpret_cast<FCameraVectorCurve*>(RawData);
729 Вызывает InRichCurveViewport->AddCurve( &VectorCurve->Curves[0], FText::Format(CurvePropertyName, { PropertyDisplayName, LOCTEXT("X", "X") }), FLinearColor::Red, OuterObject)
732 Вызывает InRichCurveViewport->AddCurve( &VectorCurve->Curves[1], FText::Format(CurvePropertyName, { PropertyDisplayName, LOCTEXT("Y", "Y") }), FLinearColor::Green, OuterObject)
735 Вызывает InRichCurveViewport->AddCurve( &VectorCurve->Curves[2], FText::Format(CurvePropertyName, { PropertyDisplayName, LOCTEXT("Z", "Z") }), FLinearColor::Blue, OuterObject)
```

<a id="sym-109197"></a>

## UE::Cameras::SBlendStacksDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SBlendStacksDebugPanel.cpp, строка 14 · function

```
void UE::Cameras::SBlendStacksDebugPanel::Construct(const FArguments & InArgs)
```

AST · строки 14–54

```
16 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Margin(4.f) .Text(LOCTEXT("FilterBlendStackNames", "Filter blend stack names:")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableTextBox( TEXT("GameplayCameras.Debug.BlendStacks.Filter")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowUnchanged", "Show unchanged properties"), TEXT("GameplayCameras.Debug.BlendStack.ShowUnchanged")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowVariableIDs", "Show variable IDs"), TEXT("GameplayCameras.Debug.BlendStack.ShowVariableIDs")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowDataIDs", "Show data IDs"), TEXT("GameplayCameras.Debug.BlendStack.ShowDataIDs")) ] ]
```

<a id="sym-109198"></a>

## UE::Cameras::SBlendStacksDebugPanel::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SBlendStacksDebugPanel.h, строка 17 · function

```
UE::Cameras::SBlendStacksDebugPanel::SLATE_BEGIN_ARGS(SBlendStacksDebugPanel)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-109199"></a>

## UE::Cameras::SBlendStacksDebugPanel::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SBlendStacksDebugPanel.h, строка 18 · prototype

```
UE::Cameras::SBlendStacksDebugPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-109200"></a>

## UE::Cameras::SBlendStacksDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SBlendStacksDebugPanel.h, строка 20 · prototype

```
void UE::Cameras::SBlendStacksDebugPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0110.md#sym-109197)

<a id="sym-109201"></a>

## UE::Cameras::SCameraDirectorTreeDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraDirectorTreeDebugPanel.cpp, строка 13 · function

```
void UE::Cameras::SCameraDirectorTreeDebugPanel::Construct(const FArguments & InArgs)
```

AST · строки 13–47

```
15 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowUnchanged", "Show unchanged properties"), TEXT("GameplayCameras.Debug.ContextInitialResult.ShowUnchanged")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowVariableIDs", "Show variable IDs"), TEXT("GameplayCameras.Debug.ContextInitialResult.ShowVariableIDs")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowDataIDs", "Show data IDs"), TEXT("GameplayCameras.Debug.ContextInitialResult.ShowDataIDs")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowCoordinateSystem", "Show context coordinate system"), TEXT("GameplayCameras.Debug.ContextInitialResult.ShowCoordinateSystem")) ] ]
```

<a id="sym-109202"></a>

## UE::Cameras::SCameraDirectorTreeDebugPanel::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraDirectorTreeDebugPanel.h, строка 17 · function

```
UE::Cameras::SCameraDirectorTreeDebugPanel::SLATE_BEGIN_ARGS(SCameraDirectorTreeDebugPanel)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-109203"></a>

## UE::Cameras::SCameraDirectorTreeDebugPanel::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraDirectorTreeDebugPanel.h, строка 18 · prototype

```
UE::Cameras::SCameraDirectorTreeDebugPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-109204"></a>

## UE::Cameras::SCameraDirectorTreeDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraDirectorTreeDebugPanel.h, строка 20 · prototype

```
void UE::Cameras::SCameraDirectorTreeDebugPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0110.md#sym-109201)

<a id="sym-109205"></a>

## UE::Cameras::SCameraNodeTreeDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraNodeTreeDebugPanel.cpp, строка 14 · function

```
void UE::Cameras::SCameraNodeTreeDebugPanel::Construct(const FArguments & InArgs)
```

AST · строки 14–40

```
16 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Margin(4.f) .Text(LOCTEXT("FilterNodeNames", "Filter node names:")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableTextBox( TEXT("GameplayCameras.Debug.NodeTree.Filter")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowDampingLocalSpace", "Show damping local spaces"), TEXT("GameplayCameras.Debug.Damping.ShowLocalSpace")) ] ]
```

<a id="sym-109206"></a>

## UE::Cameras::SCameraNodeTreeDebugPanel::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraNodeTreeDebugPanel.h, строка 17 · function

```
UE::Cameras::SCameraNodeTreeDebugPanel::SLATE_BEGIN_ARGS(SCameraNodeTreeDebugPanel)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-109207"></a>

## UE::Cameras::SCameraNodeTreeDebugPanel::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraNodeTreeDebugPanel.h, строка 18 · prototype

```
UE::Cameras::SCameraNodeTreeDebugPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-109208"></a>

## UE::Cameras::SCameraNodeTreeDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraNodeTreeDebugPanel.h, строка 20 · prototype

```
void UE::Cameras::SCameraNodeTreeDebugPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0110.md#sym-109205)

<a id="sym-109209"></a>

## UE::Cameras::SCameraPoseStatsDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraPoseStatsDebugPanel.cpp, строка 13 · function

```
void UE::Cameras::SCameraPoseStatsDebugPanel::Construct(const FArguments & InArgs)
```

AST · строки 13–40

```
15 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowUnchanged", "Show unchanged properties"), TEXT("GameplayCameras.Debug.PoseStats.ShowUnchanged")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowVariableIDs", "Show variable IDs"), TEXT("GameplayCameras.Debug.PoseStats.ShowVariableIDs")) ] + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowDataIDs", "Show data IDs"), TEXT("GameplayCameras.Debug.PoseStats.ShowDataIDs")) ] ]
```

<a id="sym-109210"></a>

## UE::Cameras::SCameraPoseStatsDebugPanel::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraPoseStatsDebugPanel.h, строка 17 · function

```
UE::Cameras::SCameraPoseStatsDebugPanel::SLATE_BEGIN_ARGS(SCameraPoseStatsDebugPanel)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-109211"></a>

## UE::Cameras::SCameraPoseStatsDebugPanel::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraPoseStatsDebugPanel.h, строка 18 · prototype

```
UE::Cameras::SCameraPoseStatsDebugPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-109212"></a>

## UE::Cameras::SCameraPoseStatsDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SCameraPoseStatsDebugPanel.h, строка 20 · prototype

```
void UE::Cameras::SCameraPoseStatsDebugPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0110.md#sym-109209)

<a id="sym-109213"></a>

## UE::Cameras::SDebugCategoryButton::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugCategoryButton.cpp, строка 16 · function

```
void UE::Cameras::SDebugCategoryButton::Construct(const FArguments & InArgs)
```

AST · строки 16–65

```
18 Записывает в DebugCategoryName значение InArgs._DebugCategoryName.Get()
19 Записывает в IsDebugCategoryActive значение InArgs._IsDebugCategoryActive
20 Записывает в RequestDebugCategoryChange значение InArgs._RequestDebugCategoryChange
22 Записывает в InactiveModeBorderImage значение FAppStyle::GetBrush("ModeSelector.ToggleButton.Normal")
23 Записывает в ActiveModeBorderImage значение FAppStyle::GetBrush("ModeSelector.ToggleButton.Pressed")
24 Записывает в HoverBorderImage значение FAppStyle::GetBrush("ModeSelector.ToggleButton.Hovered")
26 Объявляет — const FMargin IconPadding(8.0f, 8.0f, 4.0f, 8.0f);
27 Объявляет — const FMargin TextPadding(4.0f, 8.0f, 8.0f, 8.0f);
29 Объявляет — TSharedRef<SHorizontalBox> ButtonContents = SNew(SHorizontalBox);
31 Если (InArgs._IconImage.IsSet())
33   Операция — ButtonContents->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(IconPadding) [ SNew(SImage) .Image(InArgs._IconImage) .ColorAndOpacity(FSlateColor::UseForeground()) ]
44 Операция — ButtonContents->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(TextPadding) [ SNew(STextBlock) .Text(InArgs._DisplayText) ]
53 Операция — ChildSlot .VAlign(VAlign_Fill) [ SNew(SCheckBox) .ToolTipText(InArgs._ToolTipText) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .IsChecked(this, &SDebugCategoryButton::GetDebugCategoryCheckState) .OnCheckStateChanged(this, &SDebugCategoryButton::OnDebugCategoryCheckStateChanged) [ ButtonContents ] ]
```

<a id="sym-109214"></a>

## UE::Cameras::SDebugCategoryButton::GetDebugCategoryCheckState

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugCategoryButton.cpp, строка 67 · function

```
ECheckBoxState UE::Cameras::SDebugCategoryButton::GetDebugCategoryCheckState() const
```

AST · строки 67–71

```
69 Возвращает IsDebugCategoryActive.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-109215"></a>

## UE::Cameras::SDebugCategoryButton::OnDebugCategoryCheckStateChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugCategoryButton.cpp, строка 73 · function

```
void UE::Cameras::SDebugCategoryButton::OnDebugCategoryCheckStateChanged(ECheckBoxState CheckBoxState)
```

Передаёт управление RequestDebugCategoryChange.ExecuteIfBound с аргументами DebugCategoryName. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает RequestDebugCategoryChange.ExecuteIfBound(DebugCategoryName)
```

<a id="sym-109216"></a>

## UE::Cameras::DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugCategoryButton.h, строка 14 · prototype

```
UE::Cameras::DECLARE_DELEGATE_OneParam(FOnDebugCategoryChangeRequested,const FString &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDebugCategoryChangeRequested,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-109217"></a>

## UE::Cameras::SDebugCategoryButton::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugCategoryButton.h, строка 19 · function

```
UE::Cameras::SDebugCategoryButton::SLATE_BEGIN_ARGS(SDebugCategoryButton)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-109218"></a>

## UE::Cameras::SDebugCategoryButton::SLATE_ATTRIBUTE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugCategoryButton.h, строка 20 · prototype

```
UE::Cameras::SDebugCategoryButton::SLATE_ATTRIBUTE(const FSlateBrush *,IconImage)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-109219"></a>

## UE::Cameras::SDebugCategoryButton::GetDebugCategoryCheckState

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugCategoryButton.h, строка 32 · prototype

```
ECheckBoxState UE::Cameras::SDebugCategoryButton::GetDebugCategoryCheckState() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109214)

<a id="sym-109220"></a>

## UE::Cameras::SDebugCategoryButton::OnDebugCategoryCheckStateChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugCategoryButton.h, строка 33 · prototype

```
void UE::Cameras::SDebugCategoryButton::OnDebugCategoryCheckStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0110.md#sym-109215)

<a id="sym-109221"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableCheckBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 18 · function

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableCheckBox(const FText & Text,const FString & ConsoleVariableName)
```

AST · строки 18–44

```
20 Объявляет — IConsoleVariable* ConsoleVariable = SDebugWidgetUtils::GetConsoleVariable(ConsoleVariableName);
22 Возвращает SNew(SCheckBox) .Padding(4.f) .IsChecked_Lambda([ConsoleVariable]() { if (ConsoleVariable) { return ConsoleVariable->GetBool() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([ConsoleVariable](ECheckBoxState NewState) { if (ConsoleVariable) { ConsoleVariable->Set(NewState == ECheckBoxState::Checked); } }) [ SNew(STextBlock) .Text(Text) ]
```

<a id="sym-109222"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableCheckBox::__anon2ac9095c0102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 25 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableCheckBox::__anon2ac9095c0102()
```

Лямбда AST · строки 25–32

```
24 Захват лямбды — [ConsoleVariable]
26 Если (ConsoleVariable)
28   Возвращает ConsoleVariable->GetBool() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
31 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-109223"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableCheckBox::__anon2ac9095c0202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 34 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableCheckBox::__anon2ac9095c0202(ECheckBoxState NewState)
```

Лямбда AST · строки 34–39

```
33 Захват лямбды — [ConsoleVariable]
35 Если (ConsoleVariable)
37   Вызывает ConsoleVariable->Set(NewState == ECheckBoxState::Checked)
```

<a id="sym-109224"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 46 · function

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox(const FString & ConsoleVariableName)
```

AST · строки 46–69

```
48 Объявляет — IConsoleVariable* ConsoleVariable = SDebugWidgetUtils::GetConsoleVariable(ConsoleVariableName);
50 Возвращает SNew(SSpinBox<float>) .Value_Lambda([ConsoleVariable]() { return ConsoleVariable ? ConsoleVariable->GetFloat() : 0.f; }) .OnValueChanged_Lambda([ConsoleVariable](float NewValue) { if (ConsoleVariable) { ConsoleVariable->Set(NewValue); } }) .OnValueCommitted_Lambda([ConsoleVariable](float NewValue, ETextCommit::Type CommitType) { if (ConsoleVariable) { ConsoleVariable->Set(NewValue); } })
```

<a id="sym-109225"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox::__anon2ac9095c0302

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 52 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox::__anon2ac9095c0302()
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [ConsoleVariable]
53 Возвращает ConsoleVariable ? ConsoleVariable->GetFloat() : 0.f
```

<a id="sym-109226"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox::__anon2ac9095c0402

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 56 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox::__anon2ac9095c0402(float NewValue)
```

Лямбда AST · строки 56–61

```
55 Захват лямбды — [ConsoleVariable]
57 Если (ConsoleVariable)
59   Вызывает ConsoleVariable->Set(NewValue)
```

<a id="sym-109227"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox::__anon2ac9095c0502

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 63 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox::__anon2ac9095c0502(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — [ConsoleVariable]
64 Если (ConsoleVariable)
66   Вызывает ConsoleVariable->Set(NewValue)
```

<a id="sym-109228"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 71 · function

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox(const FText & Text,const FString & ConsoleVariableName)
```

AST · строки 71–85

```
73 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.f) [ SNew(STextBlock) .Text(Text) ] + SHorizontalBox::Slot() .Padding(4.f) [ CreateConsoleVariableSpinBox(ConsoleVariableName) ]
```

<a id="sym-109229"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 87 · function

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox(const FString & ConsoleVariableName,TArray<TSharedPtr<FString>> * OptionsSource)
```

AST · строки 87–133

```
89 Объявляет — IConsoleVariable* ConsoleVariable = SDebugWidgetUtils::GetConsoleVariable(ConsoleVariableName);
91 Объявляет — TSharedPtr<FString> InitialSelection;
92 Если (ConsoleVariable)
94   Объявляет — const FString CurrentValue = ConsoleVariable->GetString();
95   Объявляет — TSharedPtr<FString>* FoundItem = OptionsSource->FindByPredicate([&CurrentValue](TSharedPtr<FString> Item) { return Item && CurrentValue == *Item.Get(); });
99   Если (FoundItem)
101     Записывает в InitialSelection значение *FoundItem
105 Возвращает SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(OptionsSource) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InOption) { return SNew(STextBlock) .Text(FText::FromString(*InOption)); }) .OnSelectionChanged_Lambda([ConsoleVariable](TSharedPtr<FString> NewSelection, ESelectInfo::Type SelectInfo) { if (ConsoleVariable) { ConsoleVariable->Set(**NewSelection.Get()); } }) .InitiallySelectedItem(InitialSelection) .ContentPadding(2.f) .Content() [ SNew(STextBlock) .Text_Lambda([ConsoleVariable]() -> FText { if (ConsoleVariable) { return FText::FromString(ConsoleVariable->GetString()); } return LOCTEXT("NoSuchVariable", "<no such variable>"); }) ]
```

<a id="sym-109230"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox::__anon2ac9095c0602

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 96 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox::__anon2ac9095c0602(TSharedPtr<FString> Item)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&CurrentValue]
97 Возвращает Item && CurrentValue == *Item.Get()
```

<a id="sym-109231"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox::__anon2ac9095c0702

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 108 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox::__anon2ac9095c0702(TSharedPtr<FString> InOption)
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — []
109 Возвращает SNew(STextBlock) .Text(FText::FromString(*InOption))
```

<a id="sym-109232"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox::__anon2ac9095c0802

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 113 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox::__anon2ac9095c0802(TSharedPtr<FString> NewSelection, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 113–118

```
112 Захват лямбды — [ConsoleVariable]
114 Если (ConsoleVariable)
116   Вызывает ConsoleVariable->Set(**NewSelection.Get())
```

<a id="sym-109233"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox::__anon2ac9095c0902

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 125 · function

```
FText UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox::__anon2ac9095c0902()
```

Лямбда AST · строки 125–131

```
124 Захват лямбды — [ConsoleVariable]
126 Если (ConsoleVariable)
128   Возвращает FText::FromString(ConsoleVariable->GetString())
130 Возвращает LOCTEXT("NoSuchVariable", "<no such variable>")
```

<a id="sym-109234"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableTextBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 135 · function

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableTextBox(const FString & ConsoleVariableName)
```

AST · строки 135–156

```
137 Объявляет — IConsoleVariable* ConsoleVariable = SDebugWidgetUtils::GetConsoleVariable(ConsoleVariableName);
139 Возвращает SNew(SEditableTextBox) .Padding(4.f) .Text_Lambda([ConsoleVariable]() { if (ConsoleVariable) { return FText::FromString(ConsoleVariable->GetString()); } return FText(); }) .OnTextChanged_Lambda([ConsoleVariable](const FText& NewText) { if (ConsoleVariable) { ConsoleVariable->Set(*NewText.ToString()); } })
```

<a id="sym-109235"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableTextBox::__anon2ac9095c0a02

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 142 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableTextBox::__anon2ac9095c0a02()
```

Лямбда AST · строки 142–148

```
141 Захват лямбды — [ConsoleVariable]
143 Если (ConsoleVariable)
145   Возвращает FText::FromString(ConsoleVariable->GetString())
147 Возвращает FText()
```

<a id="sym-109236"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableTextBox::__anon2ac9095c0b02

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 150 · function

```
UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableTextBox::__anon2ac9095c0b02(const FText& NewText)
```

Лямбда AST · строки 150–155

```
149 Захват лямбды — [ConsoleVariable]
151 Если (ConsoleVariable)
153   Вызывает ConsoleVariable->Set(*NewText.ToString())
```

<a id="sym-109237"></a>

## UE::Cameras::SDebugWidgetUtils::GetConsoleVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.cpp, строка 158 · function

```
IConsoleVariable * UE::Cameras::SDebugWidgetUtils::GetConsoleVariable(const FString & ConsoleVariableName)
```

AST · строки 158–163

```
160 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName);
161 Вызывает ensureMsgf(ConsoleVariable, TEXT("No such console variable: %s"), *ConsoleVariableName)
162 Возвращает ConsoleVariable
```

<a id="sym-109238"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableCheckBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.h, строка 24 · prototype

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableCheckBox(const FText & Text,const FString & ConsoleVariableName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109221)

Комментарий исходника

```
Creates a checkbox that sets a boolean console variable.
```

<a id="sym-109239"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.h, строка 26 · prototype

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox(const FString & ConsoleVariableName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109224)

Комментарий исходника

```
Creates a spinbox that sets a float console variable.
```

<a id="sym-109240"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableSpinBox(const FText & Text,const FString & ConsoleVariableName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109228)

Комментарий исходника

```
Creates a spinbox that sets a float console variable, with a text label.
```

<a id="sym-109241"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableComboBox(const FString & ConsoleVariableName,TArray<TSharedPtr<FString>> * OptionsSource)
```

[Разбор связанной реализации](symbols-0110.md#sym-109229)

Комментарий исходника

```
Creates a combox box that sets a string console variable.
```

<a id="sym-109242"></a>

## UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableTextBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::Cameras::SDebugWidgetUtils::CreateConsoleVariableTextBox(const FString & ConsoleVariableName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109234)

Комментарий исходника

```
Creates a text box that sets a string console variable.
```

<a id="sym-109243"></a>

## UE::Cameras::SDebugWidgetUtils::GetConsoleVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SDebugWidgetUtils.h, строка 36 · prototype

```
IConsoleVariable * UE::Cameras::SDebugWidgetUtils::GetConsoleVariable(const FString & ConsoleVariableName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109237)

<a id="sym-109244"></a>

## UE::Cameras::SEvaluationServicesDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SEvaluationServicesDebugPanel.cpp, строка 15 · function

```
void UE::Cameras::SEvaluationServicesDebugPanel::Construct(const FArguments & InArgs)
```

AST · строки 15–28

```
17 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SDebugWidgetUtils::CreateConsoleVariableCheckBox( LOCTEXT("ShowLastTargetPreservation", "Show last target preservation"), TEXT("GameplayCameras.Debug.OrientationInitialization.ShowLastTargetPreservation")) ] ]
```

<a id="sym-109245"></a>

## UE::Cameras::SEvaluationServicesDebugPanel::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SEvaluationServicesDebugPanel.h, строка 17 · function

```
UE::Cameras::SEvaluationServicesDebugPanel::SLATE_BEGIN_ARGS(SEvaluationServicesDebugPanel)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-109246"></a>

## UE::Cameras::SEvaluationServicesDebugPanel::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SEvaluationServicesDebugPanel.h, строка 18 · prototype

```
UE::Cameras::SEvaluationServicesDebugPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-109247"></a>

## UE::Cameras::SEvaluationServicesDebugPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SEvaluationServicesDebugPanel.h, строка 20 · prototype

```
void UE::Cameras::SEvaluationServicesDebugPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0110.md#sym-109244)

<a id="sym-109248"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::FGameplayCamerasDebuggerContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 49 · function

```
UE::Cameras::FGameplayCamerasDebuggerContext::FGameplayCamerasDebuggerContext()
```

AST · строки 49–60

```
51 Вызывает FEditorDelegates::MapChange.AddRaw(this, &FGameplayCamerasDebuggerContext::OnMapChange)
52 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FGameplayCamerasDebuggerContext::OnPieEvent)
53 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FGameplayCamerasDebuggerContext::OnPieEvent)
55 Если (GEngine)
57   Вызывает GEngine->OnWorldAdded().AddRaw(this, &FGameplayCamerasDebuggerContext::OnWorldListChanged)
58   Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FGameplayCamerasDebuggerContext::OnWorldListChanged)
```

<a id="sym-109249"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::~FGameplayCamerasDebuggerContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 62 · function

```
UE::Cameras::FGameplayCamerasDebuggerContext::~FGameplayCamerasDebuggerContext()
```

AST · строки 62–73

```
64 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
65 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
66 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
68 Если (GEngine)
70   Вызывает GEngine->OnWorldAdded().RemoveAll(this)
71   Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
```

<a id="sym-109250"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::GetContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 75 · function

```
UWorld * UE::Cameras::FGameplayCamerasDebuggerContext::GetContext()
```

AST · строки 75–79

```
77 Вызывает UpdateContext()
78 Возвращает WeakContext.Get()
```

<a id="sym-109251"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::UpdateContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 81 · function

```
void UE::Cameras::FGameplayCamerasDebuggerContext::UpdateContext()
```

AST · строки 81–109

```
83 Если (WeakContext.IsValid())
85   Завершает вызов без значения
88 Объявляет — const UGameplayCamerasEditorSettings* Settings = GetDefault<UGameplayCamerasEditorSettings>();
91 Объявляет — UWorld* NewContext = nullptr;
92 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
94   Если (WorldContext.WorldType == EWorldType::PIE)
96     Записывает в NewContext значение WorldContext.World()
97     Выходит из ближайшего цикла или switch — break;
99   Иначе
99     Если (WorldContext.WorldType == EWorldType::Editor)
101       Если (NewContext == nullptr)
103         Записывает в NewContext значение WorldContext.World()
107 Вызывает ensure(NewContext)
108 Записывает в WeakContext значение NewContext
```

<a id="sym-109252"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::InvalidateContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 111 · function

```
void UE::Cameras::FGameplayCamerasDebuggerContext::InvalidateContext()
```

AST · строки 111–115

```
113 Записывает в WeakContext значение nullptr
114 Вызывает OnContextChangedEvent.Broadcast()
```

<a id="sym-109253"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::OnPieEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 117 · function

```
void UE::Cameras::FGameplayCamerasDebuggerContext::OnPieEvent(bool bIsSimulating)
```

Передаёт управление InvalidateContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает InvalidateContext()
```

<a id="sym-109254"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::OnMapChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 122 · function

```
void UE::Cameras::FGameplayCamerasDebuggerContext::OnMapChange(uint32 MapChangeFlags)
```

Передаёт управление InvalidateContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает InvalidateContext()
```

<a id="sym-109255"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::OnWorldListChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 127 · function

```
void UE::Cameras::FGameplayCamerasDebuggerContext::OnWorldListChanged(UWorld * InWorld)
```

Передаёт управление InvalidateContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает InvalidateContext()
```

<a id="sym-109256"></a>

## UE::Cameras::SGameplayCamerasDebugger::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 132 · function

```
void UE::Cameras::SGameplayCamerasDebugger::RegisterTabSpawners()
```

AST · строки 132–145

```
134 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> CamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
136 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( SGameplayCamerasDebugger::WindowName, FOnSpawnTab::CreateStatic(&SGameplayCamerasDebugger::SpawnGameplayCamerasDebugger) ) .SetDisplayName(LOCTEXT("TabDisplayName", "Camera Debugger")) .SetTooltipText(LOCTEXT("TabTooltipText", "Open the Gameplay Cameras Debugger tab.")) .SetIcon(FSlateIcon(CamerasEditorStyle->GetStyleSetName(), "Debugger.TabIcon")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetCanSidebarTab(false)
```

<a id="sym-109257"></a>

## UE::Cameras::SGameplayCamerasDebugger::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 147 · function

```
void UE::Cameras::SGameplayCamerasDebugger::UnregisterTabSpawners()
```

AST · строки 147–153

```
149 Если (FSlateApplication::IsInitialized())
151   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(SGameplayCamerasDebugger::WindowName)
```

<a id="sym-109258"></a>

## UE::Cameras::SGameplayCamerasDebugger::SpawnGameplayCamerasDebugger

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 155 · function

```
TSharedRef<SDockTab> UE::Cameras::SGameplayCamerasDebugger::SpawnGameplayCamerasDebugger(const FSpawnTabArgs & Args)
```

AST · строки 155–164

```
157 Объявляет — auto NomadTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(LOCTEXT("TabTitle", "Camera Debugger"));
161 Объявляет — TSharedRef<SWidget> MainWidget = SNew(SGameplayCamerasDebugger);
162 Вызывает NomadTab->SetContent(MainWidget)
163 Возвращает NomadTab
```

<a id="sym-109259"></a>

## UE::Cameras::SGameplayCamerasDebugger::SGameplayCamerasDebugger

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 166 · function

```
UE::Cameras::SGameplayCamerasDebugger::SGameplayCamerasDebugger()
```

AST · строки 166–169

```
168 Вызывает DebugContext.OnContextChanged().AddRaw(this, &SGameplayCamerasDebugger::OnDebugContextChanged)
```

<a id="sym-109260"></a>

## UE::Cameras::SGameplayCamerasDebugger::~SGameplayCamerasDebugger

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 171 · function

```
UE::Cameras::SGameplayCamerasDebugger::~SGameplayCamerasDebugger()
```

AST · строки 171–174

```
173 Вызывает DebugContext.OnContextChanged().RemoveAll(this)
```

<a id="sym-109261"></a>

## UE::Cameras::SGameplayCamerasDebugger::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 176 · function

```
void UE::Cameras::SGameplayCamerasDebugger::Construct(const FArguments & InArgs)
```

AST · строки 176–238

```
178 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> GameplayCamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
179 Записывает в GameplayCamerasEditorStyleName значение GameplayCamerasEditorStyle->GetStyleSetName()
181 Вызывает InitializeColorSchemeNames()
184 Объявляет — const FGameplayCamerasDebuggerCommands& Commands = FGameplayCamerasDebuggerCommands::Get();
185 Объявляет — TSharedRef<FUICommandList> CommandList = MakeShareable(new FUICommandList);
186 Вызывает CommandList->MapAction( Commands.EnableDebugInfo, FExecuteAction::CreateSP(this, &SGameplayCamerasDebugger::ToggleDebugDraw), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SGameplayCamerasDebugger::IsDebugDrawing))
193 Объявляет — TSharedRef<SWidget> MenubarContents = ConstructMenubar();
194 Объявляет — TSharedRef<SWidget> ToolbarContents = ConstructToolbar(CommandList);
195 Объявляет — TSharedRef<SWidget> GeneralOptionsContents = ConstructGeneralOptions(CommandList);
196 Вызывает ConstructDebugPanels()
199 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MenubarContents ] + SVerticalBox::Slot() .AutoHeight() [ ToolbarContents ] + SVerticalBox::Slot() .Padding(2.0) [ SAssignNew(PanelHost, SBox) .Padding(8.f) [ EmptyPanel.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0) [ GeneralOptionsContents ] ]
230 Объявляет — TArray<FStringView, TInlineAllocator<4>> ActiveCategories;
231 Вызывает UE::String::ParseTokens(GGameplayCamerasDebugCategories, ',', ActiveCategories)
232 Если (!ActiveCategories.IsEmpty())
234   Вызывает SetActiveDebugCategoryPanel(FString(ActiveCategories[0]))
237 Записывает в bRefreshDebugID значение true
```

<a id="sym-109262"></a>

## UE::Cameras::SGameplayCamerasDebugger::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 240 · function

```
void UE::Cameras::SGameplayCamerasDebugger::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 240–268

```
242 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
244 Если (bRefreshDebugID)
247   Объявляет — FCameraSystemDebugID DebugID;
248   Объявляет — UWorld* DebugWorld = DebugContext.GetContext();
249   Если (DebugWorld)
251     Объявляет — const bool bIsEditorWorld = ( DebugWorld->WorldType == EWorldType::Editor || DebugWorld->WorldType == EWorldType::EditorPreview);
255     Если (bIsEditorWorld)
257       Записывает в DebugID значение FCameraSystemDebugID::Any()
259     Иначе
261       Записывает в DebugID значение FCameraSystemDebugID::Auto()
265   Записывает в GGameplayCamerasDebugSystemID значение DebugID.GetValue()
266   Записывает в bRefreshDebugID значение false
```

<a id="sym-109263"></a>

## UE::Cameras::SGameplayCamerasDebugger::InitializeColorSchemeNames

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 270 · function

```
void UE::Cameras::SGameplayCamerasDebugger::InitializeColorSchemeNames()
```

AST · строки 270–278

```
272 Объявляет — TArray<FString> RawNames;
273 Вызывает FCameraDebugColors::GetColorSchemeNames(RawNames)
274 Перебор — for (const FString& RawName :RawNames)
276   Вызывает ColorSchemeNames.Add(MakeShared<FString>(RawName))
```

<a id="sym-109264"></a>

## UE::Cameras::SGameplayCamerasDebugger::FromContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 280 · function

```
SGameplayCamerasDebugger * UE::Cameras::SGameplayCamerasDebugger::FromContext(UToolMenu * InMenu)
```

AST · строки 280–289

```
282 Объявляет — UGameplayCamerasDebuggerMenuContext* Context = InMenu->FindContext<UGameplayCamerasDebuggerMenuContext>();
283 Если (ensure(Context))
285   Объявляет — TSharedPtr<SGameplayCamerasDebugger> This = Context->CamerasDebugger.Pin();
286   Возвращает This.Get()
288 Возвращает nullptr
```

<a id="sym-109265"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructMenubar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 291 · function

```
TSharedRef<SWidget> UE::Cameras::SGameplayCamerasDebugger::ConstructMenubar()
```

AST · строки 291–304

```
293 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
294 Если (!ToolMenus->IsMenuRegistered(SGameplayCamerasDebugger::MenubarName))
296   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
298   Объявляет — UToolMenu* Menubar = ToolMenus->RegisterMenu( SGameplayCamerasDebugger::MenubarName, NAME_None, EMultiBoxType::MenuBar);
302 Объявляет — FToolMenuContext MenubarContext;
303 Возвращает ToolMenus->GenerateWidget(SGameplayCamerasDebugger::MenubarName, MenubarContext)
```

<a id="sym-109266"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 306 · function

```
TSharedRef<SWidget> UE::Cameras::SGameplayCamerasDebugger::ConstructToolbar(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 306–377

```
308 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
309 Если (!ToolMenus->IsMenuRegistered(SGameplayCamerasDebugger::ToolbarName))
311   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
313   Объявляет — UToolMenu* Toolbar = ToolMenus->RegisterMenu( SGameplayCamerasDebugger::ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
316   Вызывает Toolbar->AddDynamicSection(TEXT("Main"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { const FGameplayCamerasDebuggerCommands& Commands = FGameplayCamerasDebuggerCommands::Get(); SGameplayCamerasDebugger* This = SGameplayCamerasDebugger::FromContext(InMenu); FToolMenuSection& MainSection = InMenu->AddSection(TEXT("Main")); FToolMenuEntry ToggleDebugInfo = FToolMenuEntry::InitToolBarButton( Commands.EnableDebugInfo, TAttribute<FText>::CreateSP(This, &SGameplayCamerasDebugger::GetToggleDebugDrawText), TAttribute<FText>(), TAttribute<FSlateIcon>::CreateSP(This, &SGameplayCamerasDebugger::GetToggleDebugDrawIcon)); MainSection.AddEntry(ToggleDebugInfo); FToolMenuEntry BindComboEntry = FToolMenuEntry::InitComboButton( "BindToCameraSystemsMenu", FUIAction(), FNewToolMenuDelegate::CreateSP(This, &SGameplayCamerasDebugger::GetCameraSystemPickerContent), LOCTEXT("BindToCameraSystemsMenu", "Bind to..."), LOCTEXT("BindToCameraSystemsMenuToolTip", "Pick a camera system instance to bind to"), FSlateIcon(This->GameplayCamerasEditorStyleName, "Debugger.BindToCameraSystem"), true); MainSection.AddEntry(BindComboEntry); }))
342   Вызывает Toolbar->AddDynamicSection(TEXT("DebugCategories"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { IGameplayCamerasEditorModule& ThisModule = FModuleManager::GetModuleChecked<IGameplayCamerasEditorModule>( TEXT("GameplayCamerasEditor")); TArray<FCameraDebugCategoryInfo> RegisteredDebugCategories; ThisModule.GetRegisteredDebugCategories(RegisteredDebugCategories); SGameplayCamerasDebugger* This = SGameplayCamerasDebugger::FromContext(InMenu); FToolMenuSection& DebugCategoriesSection = InMenu->AddSection(TEXT("DebugCategories")); for (const FCameraDebugCategoryInfo& DebugCategory : RegisteredDebugCategories) { FToolMenuEntry ToggleDebugCategory = FToolMenuEntry::InitToolBarButton( FName(DebugCategory.Name), FUIAction( FExecuteAction::CreateSP(This, &SGameplayCamerasDebugger::SetActiveDebugCategoryPanel, DebugCategory.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&SGameplayCamerasDebugger::IsDebugCategoryActive, DebugCategory.Name)), DebugCategory.DisplayText, DebugCategory.ToolTipText, DebugCategory.IconImage, EUserInterfaceActionType::ToggleButton); DebugCategoriesSection.AddEntry(ToggleDebugCategory); } }))
371 Объявляет — UGameplayCamerasDebuggerMenuContext* ThisContextWrapper = NewObject<UGameplayCamerasDebuggerMenuContext>();
372 Записывает в ThisContextWrapper->CamerasDebugger значение SharedThis(this)
373 Объявляет — FToolMenuContext ToolbarContext(InCommandList, TSharedPtr<FExtender>());
374 Вызывает ToolbarContext.AddObject(ThisContextWrapper)
376 Возвращает ToolMenus->GenerateWidget(SGameplayCamerasDebugger::ToolbarName, ToolbarContext)
```

<a id="sym-109267"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructToolbar::__anona20dd8910102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 318 · function

```
UE::Cameras::SGameplayCamerasDebugger::ConstructToolbar::__anona20dd8910102(UToolMenu* InMenu)
```

Лямбда AST · строки 318–340

```
317 Захват лямбды — []
319 Объявляет — const FGameplayCamerasDebuggerCommands& Commands = FGameplayCamerasDebuggerCommands::Get();
320 Объявляет — SGameplayCamerasDebugger* This = SGameplayCamerasDebugger::FromContext(InMenu);
322 Объявляет — FToolMenuSection& MainSection = InMenu->AddSection(TEXT("Main"));
324 Объявляет — FToolMenuEntry ToggleDebugInfo = FToolMenuEntry::InitToolBarButton( Commands.EnableDebugInfo, TAttribute<FText>::CreateSP(This, &SGameplayCamerasDebugger::GetToggleDebugDrawText), TAttribute<FText>(), TAttribute<FSlateIcon>::CreateSP(This, &SGameplayCamerasDebugger::GetToggleDebugDrawIcon));
329 Вызывает MainSection.AddEntry(ToggleDebugInfo)
331 Объявляет — FToolMenuEntry BindComboEntry = FToolMenuEntry::InitComboButton( "BindToCameraSystemsMenu", FUIAction(), FNewToolMenuDelegate::CreateSP(This, &SGameplayCamerasDebugger::GetCameraSystemPickerContent), LOCTEXT("BindToCameraSystemsMenu", "Bind to..."), LOCTEXT("BindToCameraSystemsMenuToolTip", "Pick a camera system instance to bind to"), FSlateIcon(This->GameplayCamerasEditorStyleName, "Debugger.BindToCameraSystem"), true);
339 Вызывает MainSection.AddEntry(BindComboEntry)
```

<a id="sym-109268"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructToolbar::__anona20dd8910202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 344 · function

```
UE::Cameras::SGameplayCamerasDebugger::ConstructToolbar::__anona20dd8910202(UToolMenu* InMenu)
```

Лямбда AST · строки 344–368

```
343 Захват лямбды — []
345 Объявляет — IGameplayCamerasEditorModule& ThisModule = FModuleManager::GetModuleChecked<IGameplayCamerasEditorModule>( TEXT("GameplayCamerasEditor"));
347 Объявляет — TArray<FCameraDebugCategoryInfo> RegisteredDebugCategories;
348 Вызывает ThisModule.GetRegisteredDebugCategories(RegisteredDebugCategories)
350 Объявляет — SGameplayCamerasDebugger* This = SGameplayCamerasDebugger::FromContext(InMenu);
352 Объявляет — FToolMenuSection& DebugCategoriesSection = InMenu->AddSection(TEXT("DebugCategories"));
354 Перебор — for (const FCameraDebugCategoryInfo& DebugCategory : RegisteredDebugCategories)
356   Объявляет — FToolMenuEntry ToggleDebugCategory = FToolMenuEntry::InitToolBarButton( FName(DebugCategory.Name), FUIAction( FExecuteAction::CreateSP(This, &SGameplayCamerasDebugger::SetActiveDebugCategoryPanel, DebugCategory.Name), FCanExecuteAction(), FIsActionChecked::CreateStatic(&SGameplayCamerasDebugger::IsDebugCategoryActive, DebugCategory.Name)), DebugCategory.DisplayText, DebugCategory.ToolTipText, DebugCategory.IconImage, EUserInterfaceActionType::ToggleButton);
366   Вызывает DebugCategoriesSection.AddEntry(ToggleDebugCategory)
```

<a id="sym-109269"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructGeneralOptions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 379 · function

```
TSharedRef<SWidget> UE::Cameras::SGameplayCamerasDebugger::ConstructGeneralOptions(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 379–479

```
381 Объявляет — const ISlateStyle& AppStyle = FAppStyle::Get();
382 Объявляет — const FMargin GridCellPadding(4.f);
384 Возвращает SNew(SExpandableArea) .BorderImage(AppStyle.GetBrush("Brushes.Header")) .BodyBorderImage(AppStyle.GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(4.0f)) .Padding(FMargin(0, 1, 0, 0)) .InitiallyCollapsed(true) .AllowAnimatedTransition(false) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("GeneralOptions", "General Options")) .TextStyle(AppStyle, "ButtonText") .Font(AppStyle.GetFontStyle("NormalFontBold")) ] ] .BodyContent() [ SNew(SBorder) .BorderImage(AppStyle.GetBrush("Brushes.Header")) .Padding(2.f) [ SNew(SGridPanel) .FillColumn(0, 1.f) .FillColumn(2, 1.f) + SGridPanel::Slot(0, 0) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TopMargin", "Top margin")) ] + SGridPanel::Slot(1, 0) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SDebugWidgetUtils::CreateConsoleVariableSpinBox(TEXT("GameplayCameras.Debug.TopMargin")) ] + SGridPanel::Slot(0, 1) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LeftMargin", "Left margin")) ] + SGridPanel::Slot(1, 1) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SDebugWidgetUtils::CreateConsoleVariableSpinBox(TEXT("GameplayCameras.Debug.LeftMargin")) ] + SGridPanel::Slot(0, 2) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("InnerMargin", "Inner margin")) ] + SGridPanel::Slot(1, 2) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SDebugWidgetUtils::CreateConsoleVariableSpinBox(TEXT("GameplayCameras.Debug.InnerMargin")) ] + SGridPanel::Slot(0, 3) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("IndentSize", "Indent size")) ] + SGridPanel::Slot(1, 3) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SDebugWidgetUtils::CreateConsoleVariableSpinBox(TEXT("GameplayCameras.Debug.Indent")) ] + SGridPanel::Slot(2, 0) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ColorScheme", "Color scheme")) ] + SGridPanel::Slot(3, 0) .Padding(GridCellPadding) .VAlign(VAlign_Center) [ SDebugWidgetUtils::CreateConsoleVariableComboBox(TEXT("GameplayCameras.Debug.ColorScheme"), &ColorSchemeNames) ] ] ]
```

<a id="sym-109270"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructDebugPanels

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 481 · function

```
void UE::Cameras::SGameplayCamerasDebugger::ConstructDebugPanels()
```

AST · строки 481–512

```
484 Записывает в EmptyPanel значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("EmptyPanelWarning", "No custom controls for this debug category.")) ]
494 Объявляет — IGameplayCamerasEditorModule& ThisModule = FModuleManager::GetModuleChecked<IGameplayCamerasEditorModule>( TEXT("GameplayCamerasEditor"));
496 Объявляет — TArray<FCameraDebugCategoryInfo> RegisteredDebugCategories;
497 Вызывает ThisModule.GetRegisteredDebugCategories(RegisteredDebugCategories)
499 Перебор — for (const FCameraDebugCategoryInfo& DebugCategory : RegisteredDebugCategories)
501   Объявляет — TSharedPtr<SWidget> DebugCategoryPanel = ThisModule.CreateDebugCategoryPanel(DebugCategory.Name);
502   Если (DebugCategoryPanel.IsValid())
504     Вызывает DebugPanels.Add(DebugCategory.Name, DebugCategoryPanel)
506   Иначе
509     Вызывает DebugPanels.Add(DebugCategory.Name, EmptyPanel)
```

<a id="sym-109271"></a>

## UE::Cameras::SGameplayCamerasDebugger::ToggleDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 514 · function

```
void UE::Cameras::SGameplayCamerasDebugger::ToggleDebugDraw()
```

AST · строки 514–517

```
516 Записывает в GGameplayCamerasDebugEnable значение !GGameplayCamerasDebugEnable
```

<a id="sym-109272"></a>

## UE::Cameras::SGameplayCamerasDebugger::IsDebugDrawing

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 519 · function

```
bool UE::Cameras::SGameplayCamerasDebugger::IsDebugDrawing() const
```

AST · строки 519–522

```
521 Возвращает GGameplayCamerasDebugEnable
```

<a id="sym-109273"></a>

## UE::Cameras::SGameplayCamerasDebugger::GetToggleDebugDrawText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 524 · function

```
FText UE::Cameras::SGameplayCamerasDebugger::GetToggleDebugDrawText() const
```

AST · строки 524–534

```
526 Если (GGameplayCamerasDebugEnable)
528   Возвращает LOCTEXT("DebugInfoEnabled", "Debug Info Enabled")
530 Иначе
532   Возвращает LOCTEXT("DebugInfoDisabled", "Debug Info Disabled")
```

<a id="sym-109274"></a>

## UE::Cameras::SGameplayCamerasDebugger::GetToggleDebugDrawIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 536 · function

```
FSlateIcon UE::Cameras::SGameplayCamerasDebugger::GetToggleDebugDrawIcon() const
```

AST · строки 536–546

```
538 Если (GGameplayCamerasDebugEnable)
540   Возвращает FSlateIcon(GameplayCamerasEditorStyleName, "Debugger.DebugInfoEnabled.Icon")
542 Иначе
544   Возвращает FSlateIcon(GameplayCamerasEditorStyleName, "Debugger.DebugInfoDisabled.Icon")
```

<a id="sym-109275"></a>

## UE::Cameras::SGameplayCamerasDebugger::GetCameraSystemPickerContent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 548 · function

```
void UE::Cameras::SGameplayCamerasDebugger::GetCameraSystemPickerContent(UToolMenu * ToolMenu)
```

AST · строки 548–636

```
550 Объявляет — FCameraSystemDebugRegistry::FRegisteredCameraSystems CameraSystems;
551 Вызывает FCameraSystemDebugRegistry::Get().GetRegisteredCameraSystemEvaluators(CameraSystems)
553 Объявляет — UWorld* DebugWorld = DebugContext.GetContext();
554 Если (DebugWorld)
556   Объявляет — const bool bIsEditorWorld = ( DebugWorld->WorldType == EWorldType::Editor || DebugWorld->WorldType == EWorldType::EditorPreview);
560   Объявляет — FToolMenuSection& CameraSystemsSection = ToolMenu->AddSection( "CameraSystems", FText::Format( LOCTEXT("BoundToWorldName", "Camera Systems in {0}"), FText::FromName(DebugWorld->GetFName())) );
567   Если (bIsEditorWorld)
569     Вызывает CameraSystemsSection.AddMenuEntry( TEXT("SelectToBindInEditorWorld"), LOCTEXT("SelectToBindInEditorWorld", "Select actor to show debug info"), LOCTEXT("SelectToBindInEditorWorldToolTip", "In editor worlds, debug info is shown for the selected camera actor."), FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })) )
579   Иначе
579     Если (CameraSystems.Num() > 0)
581       Вызывает CameraSystemsSection.AddMenuEntry( TEXT("AutoBindToViewTarget"), LOCTEXT("AutoBindToViewTarget", "Auto-bind to the current view target"), LOCTEXT("AutoBindToViewTargetToolTip", "Show the debug info for the view target of the local player."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SGameplayCamerasDebugger::BindToCameraSystem, FCameraSystemDebugID::Auto()), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SGameplayCamerasDebugger::IsBoundToCameraSystem, FCameraSystemDebugID::Auto())), EUserInterfaceActionType::Check)
594       Вызывает CameraSystemsSection.AddSeparator(NAME_None)
596       Перебор — for (TSharedPtr<FCameraSystemEvaluator> CameraSystem : CameraSystems)
598         Объявляет — UObject* CameraSystemOwner = CameraSystem->GetOwner();
599         Если (CameraSystemOwner && CameraSystemOwner->GetWorld() == DebugWorld)
601           Объявляет — AActor* OwnerActor = Cast<AActor>(CameraSystemOwner);
602           Если (!OwnerActor)
604             Записывает в OwnerActor значение CameraSystemOwner->GetTypedOuter<AActor>()
606           Объявляет — const FName OwnerName = (OwnerActor ? OwnerActor->GetFName() : CameraSystemOwner->GetFName());
608           Вызывает CameraSystemsSection.AddMenuEntry( NAME_None, FText::Format( LOCTEXT("BindToCameraSystem", "{0} (ID={1})"), FText::FromName(OwnerName), FText::FromString(LexToString(CameraSystem->GetDebugID()))), LOCTEXT("BindToCameraSystemToolTip", "Bind to this camera system instance"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SGameplayCamerasDebugger::BindToCameraSystem, CameraSystem->GetDebugID()), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SGameplayCamerasDebugger::IsBoundToCameraSystem, CameraSystem->GetDebugID())), EUserInterfaceActionType::Check)
626     Иначе
628       Вызывает CameraSystemsSection.AddMenuEntry( TEXT("NoCameraSystem"), LOCTEXT("NoCameraSystem", "None"), LOCTEXT("NoCameraSystemToolTip", "No camera systems found"), FSlateIcon(), FUIAction())
```

<a id="sym-109276"></a>

## UE::Cameras::SGameplayCamerasDebugger::GetCameraSystemPickerContent::__anona20dd8910302

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 576 · function

```
UE::Cameras::SGameplayCamerasDebugger::GetCameraSystemPickerContent::__anona20dd8910302()
```

Лямбда AST · строки 576–576

```
576 Захват лямбды — []
576 Возвращает false
```

<a id="sym-109277"></a>

## UE::Cameras::SGameplayCamerasDebugger::BindToCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 638 · function

```
void UE::Cameras::SGameplayCamerasDebugger::BindToCameraSystem(FCameraSystemDebugID InDebugID)
```

AST · строки 638–641

```
640 Записывает в GGameplayCamerasDebugSystemID значение InDebugID.GetValue()
```

<a id="sym-109278"></a>

## UE::Cameras::SGameplayCamerasDebugger::IsBoundToCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 643 · function

```
bool UE::Cameras::SGameplayCamerasDebugger::IsBoundToCameraSystem(FCameraSystemDebugID InDebugID)
```

AST · строки 643–646

```
645 Возвращает GGameplayCamerasDebugSystemID == InDebugID.GetValue()
```

<a id="sym-109279"></a>

## UE::Cameras::SGameplayCamerasDebugger::OnDebugContextChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 648 · function

```
void UE::Cameras::SGameplayCamerasDebugger::OnDebugContextChanged()
```

Выполняет присваивание bRefreshDebugID из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 648–651

```
650 Записывает в bRefreshDebugID значение true
```

<a id="sym-109280"></a>

## UE::Cameras::SGameplayCamerasDebugger::IsDebugCategoryActive

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 653 · function

```
bool UE::Cameras::SGameplayCamerasDebugger::IsDebugCategoryActive(FString InCategoryName)
```

AST · строки 653–658

```
655 Объявляет — TArray<FStringView, TInlineAllocator<4>> ActiveCategories;
656 Вызывает UE::String::ParseTokens(GGameplayCamerasDebugCategories, ',', ActiveCategories)
657 Возвращает ActiveCategories.Contains(InCategoryName)
```

<a id="sym-109281"></a>

## UE::Cameras::SGameplayCamerasDebugger::SetActiveDebugCategoryPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.cpp, строка 660 · function

```
void UE::Cameras::SGameplayCamerasDebugger::SetActiveDebugCategoryPanel(FString InCategoryName)
```

AST · строки 660–676

```
662 Если (ensureMsgf( DebugPanels.Contains(InCategoryName), TEXT("Debug category was not registered with IGameplayCamerasEditorModule: %s"), *InCategoryName))
666   Объявляет — TSharedPtr<SWidget> DebugPanel = DebugPanels.FindChecked(InCategoryName);
667   Вызывает check(DebugPanel.IsValid())
668   Вызывает PanelHost->SetContent(DebugPanel.ToSharedRef())
670   Записывает в GGameplayCamerasDebugCategories значение InCategoryName
672 Иначе
674   Вызывает PanelHost->SetContent(SNullWidget::NullWidget)
```

<a id="sym-109282"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::FGameplayCamerasDebuggerContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 27 · prototype

```
UE::Cameras::FGameplayCamerasDebuggerContext::FGameplayCamerasDebuggerContext()
```

[Разбор связанной реализации](symbols-0110.md#sym-109248)

<a id="sym-109283"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::~FGameplayCamerasDebuggerContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 28 · prototype

```
UE::Cameras::FGameplayCamerasDebuggerContext::~FGameplayCamerasDebuggerContext()
```

[Разбор связанной реализации](symbols-0110.md#sym-109249)

<a id="sym-109284"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::GetContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 30 · prototype

```
UWorld * UE::Cameras::FGameplayCamerasDebuggerContext::GetContext()
```

[Разбор связанной реализации](symbols-0110.md#sym-109250)

<a id="sym-109285"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::OnContextChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 32 · function

```
FSimpleMulticastDelegate & UE::Cameras::FGameplayCamerasDebuggerContext::OnContextChanged()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnContextChangedEvent
```

<a id="sym-109286"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::UpdateContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 36 · prototype

```
void UE::Cameras::FGameplayCamerasDebuggerContext::UpdateContext()
```

[Разбор связанной реализации](symbols-0110.md#sym-109251)

<a id="sym-109287"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::InvalidateContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 37 · prototype

```
void UE::Cameras::FGameplayCamerasDebuggerContext::InvalidateContext()
```

[Разбор связанной реализации](symbols-0110.md#sym-109252)

<a id="sym-109288"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::OnPieEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 39 · prototype

```
void UE::Cameras::FGameplayCamerasDebuggerContext::OnPieEvent(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0110.md#sym-109253)

<a id="sym-109289"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::OnMapChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 40 · prototype

```
void UE::Cameras::FGameplayCamerasDebuggerContext::OnMapChange(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-0110.md#sym-109254)

<a id="sym-109290"></a>

## UE::Cameras::FGameplayCamerasDebuggerContext::OnWorldListChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 41 · prototype

```
void UE::Cameras::FGameplayCamerasDebuggerContext::OnWorldListChanged(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0110.md#sym-109255)

<a id="sym-109291"></a>

## UE::Cameras::SGameplayCamerasDebugger::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 57 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0110.md#sym-109256)

<a id="sym-109292"></a>

## UE::Cameras::SGameplayCamerasDebugger::SpawnGameplayCamerasDebugger

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 58 · prototype

```
TSharedRef<SDockTab> UE::Cameras::SGameplayCamerasDebugger::SpawnGameplayCamerasDebugger(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0110.md#sym-109258)

<a id="sym-109293"></a>

## UE::Cameras::SGameplayCamerasDebugger::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 59 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0110.md#sym-109257)

<a id="sym-109294"></a>

## UE::Cameras::SGameplayCamerasDebugger::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 63 · function

```
UE::Cameras::SGameplayCamerasDebugger::SLATE_BEGIN_ARGS(SGameplayCamerasDebugger)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-109295"></a>

## UE::Cameras::SGameplayCamerasDebugger::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 64 · prototype

```
UE::Cameras::SGameplayCamerasDebugger::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-109296"></a>

## UE::Cameras::SGameplayCamerasDebugger::SGameplayCamerasDebugger

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 66 · prototype

```
UE::Cameras::SGameplayCamerasDebugger::SGameplayCamerasDebugger()
```

[Разбор связанной реализации](symbols-0110.md#sym-109259)

<a id="sym-109297"></a>

## UE::Cameras::SGameplayCamerasDebugger::~SGameplayCamerasDebugger

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 67 · prototype

```
UE::Cameras::SGameplayCamerasDebugger::~SGameplayCamerasDebugger()
```

[Разбор связанной реализации](symbols-0110.md#sym-109260)

<a id="sym-109298"></a>

## UE::Cameras::SGameplayCamerasDebugger::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 69 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0110.md#sym-109261)

<a id="sym-109299"></a>

## UE::Cameras::SGameplayCamerasDebugger::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 74 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0110.md#sym-109262)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-109300"></a>

## UE::Cameras::SGameplayCamerasDebugger::FromContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 78 · prototype

```
SGameplayCamerasDebugger * UE::Cameras::SGameplayCamerasDebugger::FromContext(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0110.md#sym-109264)

<a id="sym-109301"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructMenubar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 79 · prototype

```
TSharedRef<SWidget> UE::Cameras::SGameplayCamerasDebugger::ConstructMenubar()
```

[Разбор связанной реализации](symbols-0110.md#sym-109265)

<a id="sym-109302"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 80 · prototype

```
TSharedRef<SWidget> UE::Cameras::SGameplayCamerasDebugger::ConstructToolbar(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0110.md#sym-109266)

<a id="sym-109303"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructGeneralOptions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 81 · prototype

```
TSharedRef<SWidget> UE::Cameras::SGameplayCamerasDebugger::ConstructGeneralOptions(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0110.md#sym-109269)

<a id="sym-109304"></a>

## UE::Cameras::SGameplayCamerasDebugger::ConstructDebugPanels

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 82 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::ConstructDebugPanels()
```

[Разбор связанной реализации](symbols-0110.md#sym-109270)

<a id="sym-109305"></a>

## UE::Cameras::SGameplayCamerasDebugger::InitializeColorSchemeNames

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 84 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::InitializeColorSchemeNames()
```

[Разбор связанной реализации](symbols-0110.md#sym-109263)

<a id="sym-109306"></a>

## UE::Cameras::SGameplayCamerasDebugger::IsDebugCategoryActive

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 86 · prototype

```
bool UE::Cameras::SGameplayCamerasDebugger::IsDebugCategoryActive(FString InCategoryName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109280)

<a id="sym-109307"></a>

## UE::Cameras::SGameplayCamerasDebugger::SetActiveDebugCategoryPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 87 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::SetActiveDebugCategoryPanel(FString InCategoryName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109281)

<a id="sym-109308"></a>

## UE::Cameras::SGameplayCamerasDebugger::ToggleDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 89 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::ToggleDebugDraw()
```

[Разбор связанной реализации](symbols-0110.md#sym-109271)

<a id="sym-109309"></a>

## UE::Cameras::SGameplayCamerasDebugger::IsDebugDrawing

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 90 · prototype

```
bool UE::Cameras::SGameplayCamerasDebugger::IsDebugDrawing() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109272)

<a id="sym-109310"></a>

## UE::Cameras::SGameplayCamerasDebugger::GetToggleDebugDrawText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 91 · prototype

```
FText UE::Cameras::SGameplayCamerasDebugger::GetToggleDebugDrawText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109273)

<a id="sym-109311"></a>

## UE::Cameras::SGameplayCamerasDebugger::GetToggleDebugDrawIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 92 · prototype

```
FSlateIcon UE::Cameras::SGameplayCamerasDebugger::GetToggleDebugDrawIcon() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109274)

<a id="sym-109312"></a>

## UE::Cameras::SGameplayCamerasDebugger::GetCameraSystemPickerContent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 94 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::GetCameraSystemPickerContent(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-0110.md#sym-109275)

<a id="sym-109313"></a>

## UE::Cameras::SGameplayCamerasDebugger::BindToCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 96 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::BindToCameraSystem(FCameraSystemDebugID InDebugID)
```

[Разбор связанной реализации](symbols-0110.md#sym-109277)

<a id="sym-109314"></a>

## UE::Cameras::SGameplayCamerasDebugger::IsBoundToCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 97 · prototype

```
bool UE::Cameras::SGameplayCamerasDebugger::IsBoundToCameraSystem(FCameraSystemDebugID InDebugID)
```

[Разбор связанной реализации](symbols-0110.md#sym-109278)

<a id="sym-109315"></a>

## UE::Cameras::SGameplayCamerasDebugger::OnDebugContextChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Debugger/SGameplayCamerasDebugger.h, строка 99 · prototype

```
void UE::Cameras::SGameplayCamerasDebugger::OnDebugContextChanged()
```

[Разбор связанной реализации](symbols-0110.md#sym-109279)

<a id="sym-109316"></a>

## FCameraNodeGraphInterfaceParameterDragDropOp::New

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphDragDropOp.cpp, строка 12 · function

```
TSharedRef<FCameraNodeGraphInterfaceParameterDragDropOp> FCameraNodeGraphInterfaceParameterDragDropOp::New(UCameraObjectInterfaceParameterBase * InInterfaceParameter)
```

AST · строки 12–18

```
14 Объявляет — TSharedRef<FCameraNodeGraphInterfaceParameterDragDropOp> Operation = MakeShared<FCameraNodeGraphInterfaceParameterDragDropOp>();
15 Записывает в Operation->InterfaceParameter значение InInterfaceParameter
16 Вызывает Operation->Construct()
17 Возвращает Operation
```

<a id="sym-109317"></a>

## FCameraNodeGraphInterfaceParameterDragDropOp::ExecuteDragOver

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphDragDropOp.cpp, строка 20 · function

```
FReply FCameraNodeGraphInterfaceParameterDragDropOp::ExecuteDragOver(TSharedPtr<SGraphEditor> GraphEditor)
```

AST · строки 20–29

```
22 Если (InterfaceParameter)
24   Объявляет — const FSlateBrush* OKIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
25   Вызывает SetToolTip(LOCTEXT("OnDragOver_Success", "Add interface parameter getter"), OKIcon)
28 Возвращает FReply::Handled()
```

<a id="sym-109318"></a>

## FCameraNodeGraphInterfaceParameterDragDropOp::ExecuteDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphDragDropOp.cpp, строка 31 · function

```
FReply FCameraNodeGraphInterfaceParameterDragDropOp::ExecuteDrop(TSharedPtr<SGraphEditor> GraphEditor,const FSlateCompatVector2f & NewLocation)
```

AST · строки 31–50

```
33 Если (!InterfaceParameter)
35   Возвращает FReply::Handled()
38 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropObjectClasses", "Drop New Nodes"));
40 Объявляет — UEdGraph* Graph = GraphEditor->GetCurrentGraph();
42 Вызывает GraphEditor->ClearSelectionSet()
44 Объявляет — FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode Action;
45 Записывает в Action.InterfaceParameter значение InterfaceParameter
46 Объявляет — UEdGraphNode* NewNode = Action.PerformAction(Graph, nullptr, NewLocation, false);
47 Вызывает GraphEditor->SetNodeSelection(NewNode, true)
49 Возвращает FReply::Handled()
```

<a id="sym-109319"></a>

## UCameraNodeGraphNode::UCameraNodeGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphNode.cpp, строка 18 · function

```
UCameraNodeGraphNode::UCameraNodeGraphNode(const FObjectInitializer & ObjInit)
```

AST · строки 18–21

```
19 Инициализирует — : UObjectTreeGraphNode(ObjInit)
20 Пустое тело функции.
```

<a id="sym-109320"></a>

## UCameraNodeGraphNode::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphNode.cpp, строка 23 · function

```
void UCameraNodeGraphNode::OnInitialize()
```

AST · строки 23–33

```
25 Объявляет — using namespace UE::Cameras;
27 Объявляет — const bool bIsCustomParameterProvider = GetObject()->Implements<UCustomCameraNodeParameterProvider>();
28 Если (bIsCustomParameterProvider)
30   Вызывает FGameplayCamerasDelegates::OnCustomCameraNodeParametersChanged().AddUObject( this, &UCameraNodeGraphNode::OnCustomCameraNodeParametersChanged)
```

<a id="sym-109321"></a>

## UCameraNodeGraphNode::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphNode.cpp, строка 35 · function

```
void UCameraNodeGraphNode::BeginDestroy()
```

AST · строки 35–42

```
37 Объявляет — using namespace UE::Cameras;
39 Вызывает FGameplayCamerasDelegates::OnCustomCameraNodeParametersChanged().RemoveAll(this)
41 Вызывает Super::BeginDestroy()
```

<a id="sym-109322"></a>

## UCameraNodeGraphNode::OnCustomCameraNodeParametersChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphNode.cpp, строка 44 · function

```
void UCameraNodeGraphNode::OnCustomCameraNodeParametersChanged(const UCameraNode * CameraNode)
```

AST · строки 44–50

```
46 Если (CameraNode == GetObject())
48   Вызывает ReconstructNode()
```

<a id="sym-109323"></a>

## UCameraNodeGraphNode::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphNode.cpp, строка 52 · function

```
void UCameraNodeGraphNode::AllocateDefaultPins()
```

AST с фрагментами · строки 52–213

```
54 Объявляет — using namespace UE::Cameras;
56 Вызывает Super::AllocateDefaultPins()
59 Объявляет — UObject* Object = GetObject();
60 Объявляет — UClass* CameraNodeClass = Object->GetClass();
61 Объявляет — const FName ContextDataMetaData = TEXT("CameraContextData");
62 Цикл — for (TFieldIterator<FProperty> PropertyIt(CameraNodeClass); PropertyIt; ++PropertyIt)
64   Объявляет — const FName PropertyName = PropertyIt->GetFName();
66   Объявляет — FEdGraphPinType PinType;
67   Объявляет — const FText PinFriendlyName = FText::FromName(PropertyName);
69   Если (FStructProperty* StructProperty = CastField<FStructProperty>(*PropertyIt))
71     Объявляет — const FString PinToolTip = StructProperty->Struct->GetDisplayNameText().ToString();
73     Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ if (StructProperty->Struct == F##ValueName##CameraParameter::StaticStruct())\ {\ PinType.PinCategory = UCameraObjectGraphSchemaBase::PC_CameraParameter;\ PinType.PinSubCategory = UEnum::GetValueAsName(ECameraVariableType::ValueName);\ PinType.PinSubCategoryObject = F##ValueName##CameraParameter::StaticStruct();\ UEdGraphPin* ParameterPin = CreatePin(EGPD_Input, PinType, PropertyName);\ ParameterPin->PinFriendlyName = PinFriendlyName;\ ParameterPin->PinToolTip = PinToolTip;\ continue;\ }\ if (StructProperty->Struct == F##ValueName##CameraVariableReference::StaticStruct())\ {\ PinType.PinCategory = UCameraObjectGraphSchemaBase::PC_CameraVariableReference;\ PinType.PinSubCategory = UEnum::GetValueAsName(ECameraVariableType::ValueName);\ PinType.PinSubCategoryObject = F##ValueName##CameraVariableReference::StaticStruct();\ UEdGraphPin* VariableReferencePin = CreatePin(EGPD_Input, PinType, PropertyName);\ VariableReferencePin->PinFriendlyName = PinFriendlyName;\ VariableReferencePin->PinToolTip = PinToolTip;\ continue;\ }
94     Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
95     Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
98   Если (PropertyIt->HasMetaData(ContextDataMetaData))
100     Объявляет — bool bGotValidDataProperty = true;
101     Объявляет — FProperty* DataProperty = *PropertyIt;
102     Объявляет — FString PinToolTip;
104     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(DataProperty))
106       Записывает в PinType.ContainerType значение EPinContainerType::Array
107       Записывает в DataProperty значение ArrayProperty->Inner
110     Если (FNameProperty* NameProperty = CastField<FNameProperty>(DataProperty))
112       Записывает в PinType.PinSubCategory значение UEnum::GetValueAsName(ECameraContextDataType::Name)
114     Иначе
114       Если (FStrProperty* StringProperty = CastField<FStrProperty>(DataProperty))
116         Записывает в PinType.PinSubCategory значение UEnum::GetValueAsName(ECameraContextDataType::String)
118       Иначе
118         Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(DataProperty))
120           Записывает в PinType.PinSubCategory значение UEnum::GetValueAsName(ECameraContextDataType::Enum)
121           Записывает в PinType.PinSubCategoryObject значение EnumProperty->GetEnum()
122           Записывает в PinToolTip значение EnumProperty->GetEnum()->GetDisplayNameText().ToString()
124         Иначе
124           Если (FStructProperty* StructProperty = CastField<FStructProperty>(DataProperty))
126             Записывает в PinType.PinSubCategory значение UEnum::GetValueAsName(ECameraContextDataType::Struct)
127             Записывает в PinType.PinSubCategoryObject значение StructProperty->Struct
128             Записывает в PinToolTip значение StructProperty->Struct->GetDisplayNameText().ToString()
130           Иначе
130             Если (FClassProperty* ClassProperty = CastField<FClassProperty>(DataProperty))
132               Записывает в PinType.PinSubCategory значение UEnum::GetValueAsName(ECameraContextDataType::Class)
133               Записывает в PinType.PinSubCategoryObject значение ClassProperty->MetaClass
135             Иначе
135               Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(DataProperty))
137                 Записывает в PinType.PinSubCategory значение UEnum::GetValueAsName(ECameraContextDataType::Object)
138                 Записывает в PinType.PinSubCategoryObject значение ObjectProperty->PropertyClass
140               Иначе
142                 Записывает в bGotValidDataProperty значение false
145     Если (bGotValidDataProperty)
147       Записывает в PinType.PinCategory значение UCameraObjectGraphSchemaBase::PC_CameraContextData
148       Объявляет — UEdGraphPin* ContextDataPin = CreatePin(EGPD_Input, PinType, PropertyName);
149       Записывает в ContextDataPin->PinFriendlyName значение PinFriendlyName
150       Записывает в ContextDataPin->PinToolTip значение PinToolTip
151       Переходит к следующей итерации — continue;
156 Объявляет — ICustomCameraNodeParameterProvider* CustomParameterProvider = Cast<ICustomCameraNodeParameterProvider>(Object);
157 Если (CustomParameterProvider)
159   Объявляет — FCameraNodeParameterInfos ObjectParameters;
160   Вызывает CustomParameterProvider->GetCustomCameraNodeParameters(ObjectParameters)
163   Объявляет — const UEnum* VariableTypeEnum = StaticEnum<ECameraVariableType>();
164   Перебор — for (const FCameraNodeBlendableParameterInfo& BlendableParameter : ObjectParameters.GetBlendableParameters())
166     Объявляет — FEdGraphPinType PinType;
167     Записывает в PinType.PinCategory значение UCameraObjectGraphSchemaBase::PC_CameraParameter
168     Записывает в PinType.PinSubCategory значение VariableTypeEnum->GetValueAsName(BlendableParameter.VariableType)
170     Выбор ветви — switch (BlendableParameter.VariableType)
172       Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ PinType.PinSubCategoryObject = F##ValueName##CameraVariableReference::StaticStruct();\ break;
176       Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
177       Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
178       Ветка ECameraVariableType::BlendableStruct
179         Записывает в PinType.PinSubCategoryObject значение const_cast<UScriptStruct*>(BlendableParameter.BlendableStructType)
180         Выходит из ближайшего цикла или switch — break;
183     Объявляет — UEdGraphPin* ParameterPin = CreatePin(EGPD_Input, PinType, BlendableParameter.ParameterName);
184     Записывает в ParameterPin->PinFriendlyName значение FText::FromName(BlendableParameter.ParameterName)
185     Записывает в ParameterPin->PinToolTip значение VariableTypeEnum->GetNameStringByValue((int64)BlendableParameter.VariableType)
189   Объявляет — const UEnum* DataTypeEnum = StaticEnum<ECameraContextDataType>();
190   Перебор — for (const FCameraNodeDataParameterInfo& DataParameter : ObjectParameters.GetDataParameters())
192     Объявляет — FEdGraphPinType PinType;
193     Записывает в PinType.PinCategory значение UCameraObjectGraphSchemaBase::PC_CameraContextData
194     Записывает в PinType.PinSubCategory значение DataTypeEnum->GetNameByValue((int64)DataParameter.DataType)
195     Записывает в PinType.PinSubCategoryObject значение const_cast<UObject*>(DataParameter.DataTypeObject)
197     Если (DataParameter.DataContainerType == ECameraContextDataContainerType::Array)
199       Записывает в PinType.ContainerType значение EPinContainerType::Array
202     Объявляет — UEdGraphPin* ContextDataPin = CreatePin(EGPD_Input, PinType, DataParameter.ParameterName);
203     Записывает в ContextDataPin->PinFriendlyName значение FText::FromName(DataParameter.ParameterName)
205     Объявляет — FString PinToolTip = DataTypeEnum->GetNameStringByValue((int64)DataParameter.DataType);
206     Если (DataParameter.DataTypeObject)
208       Записывает в PinToolTip значение DataParameter.DataTypeObject->GetName()
210     Записывает в ContextDataPin->PinToolTip значение PinToolTip
```

<a id="sym-109324"></a>

## UCameraNodeGraphNode::CreateVisualWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphNode.cpp, строка 215 · function

```
TSharedPtr<SGraphNode> UCameraNodeGraphNode::CreateVisualWidget()
```

AST · строки 215–218

```
217 Возвращает SNew(SCameraNodeGraphNode).GraphNode(this)
```

<a id="sym-109325"></a>

## UE::Cameras::FCameraNodeGraphPinColors::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphPinColors.cpp, строка 14 · function

```
void UE::Cameras::FCameraNodeGraphPinColors::Initialize()
```

AST · строки 14–74

```
16 Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
18 Вызывает PinColors.Reset()
20 Объявляет — const UEnum* TypeEnum = StaticEnum<ECameraVariableType>();
21 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Boolean), Settings->BooleanPinTypeColor)
22 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Integer32), Settings->IntPinTypeColor)
23 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Float), Settings->FloatPinTypeColor)
24 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Double), Settings->DoublePinTypeColor)
25 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Vector2f), Settings->VectorPinTypeColor)
26 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Vector2d), Settings->VectorPinTypeColor)
27 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Vector3f), Settings->VectorPinTypeColor)
28 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Vector3d), Settings->VectorPinTypeColor)
29 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Vector4f), Settings->VectorPinTypeColor)
30 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Vector4d), Settings->VectorPinTypeColor)
31 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Rotator3f), Settings->RotatorPinTypeColor)
32 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Rotator3d), Settings->RotatorPinTypeColor)
33 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Transform3f), Settings->TransformPinTypeColor)
34 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::Transform3d), Settings->TransformPinTypeColor)
35 Вызывает PinColors.Add(TypeEnum->GetNameByValue((int64)ECameraVariableType::BlendableStruct), Settings->StructPinTypeColor)
37 Вызывает PinColors.Add(FBooleanCameraParameter::StaticStruct()->GetFName(), Settings->BooleanPinTypeColor)
38 Вызывает PinColors.Add(FInteger32CameraParameter::StaticStruct()->GetFName(), Settings->IntPinTypeColor)
39 Вызывает PinColors.Add(FFloatCameraParameter::StaticStruct()->GetFName(), Settings->FloatPinTypeColor)
40 Вызывает PinColors.Add(FDoubleCameraParameter::StaticStruct()->GetFName(), Settings->DoublePinTypeColor)
41 Вызывает PinColors.Add(FVector2fCameraParameter::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
42 Вызывает PinColors.Add(FVector2dCameraParameter::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
43 Вызывает PinColors.Add(FVector3fCameraParameter::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
44 Вызывает PinColors.Add(FVector3dCameraParameter::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
45 Вызывает PinColors.Add(FVector4fCameraParameter::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
46 Вызывает PinColors.Add(FVector4dCameraParameter::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
47 Вызывает PinColors.Add(FRotator3fCameraParameter::StaticStruct()->GetFName(), Settings->RotatorPinTypeColor)
48 Вызывает PinColors.Add(FRotator3dCameraParameter::StaticStruct()->GetFName(), Settings->RotatorPinTypeColor)
49 Вызывает PinColors.Add(FTransform3fCameraParameter::StaticStruct()->GetFName(), Settings->TransformPinTypeColor)
50 Вызывает PinColors.Add(FTransform3dCameraParameter::StaticStruct()->GetFName(), Settings->TransformPinTypeColor)
52 Вызывает PinColors.Add(FBooleanCameraVariableReference::StaticStruct()->GetFName(), Settings->BooleanPinTypeColor)
53 Вызывает PinColors.Add(FInteger32CameraVariableReference::StaticStruct()->GetFName(), Settings->IntPinTypeColor)
54 Вызывает PinColors.Add(FFloatCameraVariableReference::StaticStruct()->GetFName(), Settings->FloatPinTypeColor)
55 Вызывает PinColors.Add(FDoubleCameraVariableReference::StaticStruct()->GetFName(), Settings->DoublePinTypeColor)
56 Вызывает PinColors.Add(FVector2fCameraVariableReference::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
57 Вызывает PinColors.Add(FVector2dCameraVariableReference::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
58 Вызывает PinColors.Add(FVector3fCameraVariableReference::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
59 Вызывает PinColors.Add(FVector3dCameraVariableReference::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
60 Вызывает PinColors.Add(FVector4fCameraVariableReference::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
61 Вызывает PinColors.Add(FVector4dCameraVariableReference::StaticStruct()->GetFName(), Settings->VectorPinTypeColor)
62 Вызывает PinColors.Add(FRotator3fCameraVariableReference::StaticStruct()->GetFName(), Settings->RotatorPinTypeColor)
63 Вызывает PinColors.Add(FRotator3dCameraVariableReference::StaticStruct()->GetFName(), Settings->RotatorPinTypeColor)
64 Вызывает PinColors.Add(FTransform3fCameraVariableReference::StaticStruct()->GetFName(), Settings->TransformPinTypeColor)
65 Вызывает PinColors.Add(FTransform3dCameraVariableReference::StaticStruct()->GetFName(), Settings->TransformPinTypeColor)
67 Записывает в DefaultPinColor значение Settings->DefaultPinTypeColor
68 Записывает в NamePinColor значение Settings->NamePinTypeColor
69 Записывает в StringPinColor значение Settings->StringPinTypeColor
70 Записывает в EnumPinColor значение Settings->Int64PinTypeColor
71 Записывает в StructPinColor значение Settings->StructPinTypeColor
72 Записывает в ObjectPinColor значение Settings->ObjectPinTypeColor
73 Записывает в ClassPinColor значение Settings->ClassPinTypeColor
```

<a id="sym-109326"></a>

## UE::Cameras::FCameraNodeGraphPinColors::GetPinColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphPinColors.cpp, строка 76 · function

```
FLinearColor UE::Cameras::FCameraNodeGraphPinColors::GetPinColor(const FName & TypeName) const
```

Возвращает результат PinColors.FindRef с аргументами TypeName, DefaultPinColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает PinColors.FindRef(TypeName, DefaultPinColor)
```

<a id="sym-109327"></a>

## UE::Cameras::FCameraNodeGraphPinColors::GetContextDataPinColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphPinColors.cpp, строка 81 · function

```
FLinearColor UE::Cameras::FCameraNodeGraphPinColors::GetContextDataPinColor(const FName & DataTypeName) const
```

AST · строки 81–102

```
83 Объявляет — const UEnum* DataTypeEnum = StaticEnum<ECameraContextDataType>();
84 Объявляет — const ECameraContextDataType DataType = (ECameraContextDataType)DataTypeEnum->GetValueByName(DataTypeName);
85 Выбор ветви — switch (DataType)
87   Ветка ECameraContextDataType::Name
88     Возвращает NamePinColor
89   Ветка ECameraContextDataType::String
90     Возвращает StringPinColor
91   Ветка ECameraContextDataType::Enum
92     Возвращает EnumPinColor
93   Ветка ECameraContextDataType::Struct
94     Возвращает StructPinColor
95   Ветка ECameraContextDataType::Object
96     Возвращает ObjectPinColor
97   Ветка ECameraContextDataType::Class
98     Возвращает ClassPinColor
99   Ветка default
100     Возвращает DefaultPinColor
```

<a id="sym-109328"></a>

## UE::Cameras::FCameraNodeGraphPinColors::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphPinColors.h, строка 14 · prototype

```
void UE::Cameras::FCameraNodeGraphPinColors::Initialize()
```

[Разбор связанной реализации](symbols-0110.md#sym-109325)

<a id="sym-109329"></a>

## UE::Cameras::FCameraNodeGraphPinColors::GetPinColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphPinColors.h, строка 16 · prototype

```
FLinearColor UE::Cameras::FCameraNodeGraphPinColors::GetPinColor(const FName & TypeName) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109326)

<a id="sym-109330"></a>

## UE::Cameras::FCameraNodeGraphPinColors::GetContextDataPinColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraNodeGraphPinColors.h, строка 17 · prototype

```
FLinearColor UE::Cameras::FCameraNodeGraphPinColors::GetContextDataPinColor(const FName & DataTypeName) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109327)

<a id="sym-109331"></a>

## UCameraObjectGraphSchemaBase::UCameraObjectGraphSchemaBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 30 · function

```
UCameraObjectGraphSchemaBase::UCameraObjectGraphSchemaBase(const FObjectInitializer & ObjInit)
```

AST · строки 30–34

```
31 Инициализирует — : Super(ObjInit)
33 Вызывает PinColors.Initialize()
```

<a id="sym-109332"></a>

## UCameraObjectGraphSchemaBase::BuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 36 · function

```
FObjectTreeGraphConfig UCameraObjectGraphSchemaBase::BuildGraphConfig() const
```

AST · строки 36–50

```
38 Объявляет — const UGameplayCamerasEditorSettings* Settings = GetDefault<UGameplayCamerasEditorSettings>();
40 Объявляет — FObjectTreeGraphConfig GraphConfig;
42 Записывает в GraphConfig.DefaultSelfPinName значение NAME_None
43 Вызывает GraphConfig.ConnectableObjectClasses.Add(UCameraObjectInterfaceParameterGetter::StaticClass())
44 Вызывает GraphConfig.ObjectClassConfigs.Emplace(UCameraObjectInterfaceParameterGetter::StaticClass()) .GraphNodeClass(UCameraObjectInterfaceParameterGraphNode::StaticClass())
47 Вызывает OnBuildGraphConfig(GraphConfig)
49 Возвращает GraphConfig
```

<a id="sym-109333"></a>

## UCameraObjectGraphSchemaBase::OnCreateAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 52 · function

```
void UCameraObjectGraphSchemaBase::OnCreateAllNodes(UObjectTreeGraph * InGraph,const FCreatedNodes & InCreatedNodes) const
```

AST · строки 52–58

```
54 Вызывает Super::OnCreateAllNodes(InGraph, InCreatedNodes)
57 Вызывает CreateValueFlowConnections(InGraph, InCreatedNodes)
```

<a id="sym-109334"></a>

## UCameraObjectGraphSchemaBase::CreateValueFlowConnections

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 60 · function

```
void UCameraObjectGraphSchemaBase::CreateValueFlowConnections(UObjectTreeGraph * InGraph,const FCreatedNodes & InCreatedNodes) const
```

AST · строки 60–108

```
62 Объявляет — UBaseCameraObject* CameraObject = Cast<UBaseCameraObject>(InGraph->GetRootObject());
63 Если (!CameraObject)
65   Завершает вызов без значения
68 Объявляет — const FName SelfPinName = UObjectTreeGraphSchema::PC_Self;
71 Перебор — for (const FCameraObjectConnection& Connection : CameraObject->Connections.Connections)
73   Если (!Connection.Source || !Connection.Target)
75     Переходит к следующей итерации — continue;
78   Объявляет — UEdGraphNode* SourceNode = InCreatedNodes.CreatedNodes.FindRef(Connection.Source);
79   Объявляет — UEdGraphNode* TargetNode = InCreatedNodes.CreatedNodes.FindRef(Connection.Target);
82   Вызывает ensure((SourceNode && TargetNode) || (!SourceNode && !TargetNode))
83   Если (!SourceNode || !TargetNode)
85     Переходит к следующей итерации — continue;
88   Объявляет — UEdGraphPin* SourcePin = Connection.SourcePropertyName.IsNone() ? FindPinByType(SourceNode, PC_Self) : SourceNode->FindPin(Connection.SourcePropertyName);
91   Если (!SourcePin)
93     Записывает в SourcePin значение SourceNode->CreatePin(EGPD_Output, NAME_None, Connection.SourcePropertyName)
94     Записывает в SourcePin->bOrphanedPin значение true
97   Объявляет — UEdGraphPin* TargetPin = Connection.TargetPropertyName.IsNone() ? FindPinByType(TargetNode, PC_Self) : TargetNode->FindPin(Connection.TargetPropertyName);
100   Если (!TargetPin)
102     Записывает в TargetPin значение TargetNode->CreatePin(EGPD_Input, NAME_None, Connection.TargetPropertyName)
103     Записывает в TargetPin->bOrphanedPin значение true
106   Вызывает SourcePin->MakeLinkTo(TargetPin)
```

<a id="sym-109335"></a>

## UCameraObjectGraphSchemaBase::FindPinByType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 110 · function

```
UEdGraphPin * UCameraObjectGraphSchemaBase::FindPinByType(UEdGraphNode * InNode,const FName & InPinCategory) const
```

AST · строки 110–122

```
112 Объявляет — UEdGraphPin* const* FoundItem = InNode->Pins.FindByPredicate( [InPinCategory](UEdGraphPin* Item) { return Item->PinType.PinCategory == InPinCategory; });
117 Если (FoundItem)
119   Возвращает *FoundItem
121 Возвращает nullptr
```

<a id="sym-109336"></a>

## UCameraObjectGraphSchemaBase::FindPinByType::__anon082b44400102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 114 · function

```
UCameraObjectGraphSchemaBase::FindPinByType::__anon082b44400102(UEdGraphPin* Item)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [InPinCategory]
115 Возвращает Item->PinType.PinCategory == InPinCategory
```

<a id="sym-109337"></a>

## UCameraObjectGraphSchemaBase::GetGraphContextActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 124 · function

```
void UCameraObjectGraphSchemaBase::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST с фрагментами · строки 124–281

```
126 Объявляет — using namespace UE::Cameras;
129 Если (const UEdGraphPin* DraggedPin = ContextMenuBuilder.FromPin)
131   Объявляет — UCameraNodeGraphNode* CameraNodeNode = Cast<UCameraNodeGraphNode>(DraggedPin->GetOwningNode());
133   Если (DraggedPin->PinType.PinCategory == PC_CameraParameter || DraggedPin->PinType.PinCategory == PC_CameraVariableReference || DraggedPin->PinType.PinCategory == PC_CameraContextData)
137     Вызывает ensure(DraggedPin->PinName != NAME_None)
140     Если (DraggedPin->bOrphanedPin)
142       Завершает вызов без значения
146     Объявляет — const UClass* CameraNodeClass = CameraNodeNode->GetObject()->GetClass();
147     Объявляет — FProperty* Property = CameraNodeClass->FindPropertyByName(DraggedPin->PinName);
149     Объявляет — FCameraNodeParameterInfos CameraNodeParameters;
150     Объявляет — ICustomCameraNodeParameterProvider* CustomParameterProvider = Cast<ICustomCameraNodeParameterProvider>(CameraNodeNode->GetObject());
151     Если (CustomParameterProvider)
153       Вызывает CustomParameterProvider->GetCustomCameraNodeParameters(CameraNodeParameters)
156     Объявляет — TSharedRef<FCameraObjectGraphSchemaAction_NewInterfaceParameterNode> Action = MakeShared<FCameraObjectGraphSchemaAction_NewInterfaceParameterNode>( FText::GetEmpty(), LOCTEXT("NewInterfaceParameterAction", "Camera Interface Parameter"), LOCTEXT("NewInterfaceParameterActionToolTip", "Exposes this parameter on the camera object"));
162     Если (DraggedPin->PinType.PinCategory == PC_CameraParameter || DraggedPin->PinType.PinCategory == PC_CameraVariableReference)
165       Объявляет — ECameraVariableType VariableType;
166       Объявляет — const UScriptStruct* BlendableStructType = nullptr;
168       Если (const FCameraNodeBlendableParameterInfo* BlendableParameter = CameraNodeParameters.FindBlendableParameter(DraggedPin->PinName))
170         Записывает в VariableType значение BlendableParameter->VariableType
171         Записывает в BlendableStructType значение BlendableParameter->BlendableStructType
173       Иначе
173         Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
175           Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ if ((StructProperty->Struct == F##ValueName##CameraParameter::StaticStruct()) ||\ (StructProperty->Struct == F##ValueName##CameraVariableReference::StaticStruct()))\ {\ VariableType = ECameraVariableType::ValueName;\ }\ else
182           Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
183           Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
187           Вызывает ensure(false)
188           Завершает вызов без значения
191         Иначе
194           Вызывает ensure(false)
195           Завершает вызов без значения
198       Объявляет — FCameraObjectInterfaceParameterDefinition NewParameterDefinition;
199       Записывает в NewParameterDefinition.ParameterType значение ECameraObjectInterfaceParameterType::Blendable
200       Записывает в NewParameterDefinition.VariableType значение VariableType
201       Записывает в NewParameterDefinition.BlendableStructType значение BlendableStructType
202       Записывает в Action->ParameterDefinition значение NewParameterDefinition
204     Иначе
204       Если (DraggedPin->PinType.PinCategory == PC_CameraContextData)
206         Объявляет — ECameraContextDataType DataType;
207         Объявляет — ECameraContextDataContainerType DataContainerType = ECameraContextDataContainerType::None;
208         Объявляет — const UObject* DataTypeObject = nullptr;
210         Если (const FCameraNodeDataParameterInfo* DataParameter = CameraNodeParameters.FindDataParameter(DraggedPin->PinName))
212           Записывает в DataType значение DataParameter->DataType
213           Записывает в DataContainerType значение DataParameter->DataContainerType
214           Записывает в DataTypeObject значение DataParameter->DataTypeObject
216         Иначе
216           Если (Property)
218             Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
220               Записывает в DataContainerType значение ECameraContextDataContainerType::Array
221               Записывает в Property значение ArrayProperty->Inner
224             Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
226               Записывает в DataType значение ECameraContextDataType::Name
228             Иначе
228               Если (FStrProperty* StringProperty = CastField<FStrProperty>(Property))
230                 Записывает в DataType значение ECameraContextDataType::String
232               Иначе
232                 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
234                   Записывает в DataType значение ECameraContextDataType::Enum
235                   Записывает в DataTypeObject значение EnumProperty->GetEnum()
237                 Иначе
237                   Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
239                     Записывает в DataType значение ECameraContextDataType::Struct
240                     Записывает в DataTypeObject значение StructProperty->Struct
242                   Иначе
242                     Если (FClassProperty* ClassProperty = CastField<FClassProperty>(Property))
244                       Записывает в DataType значение ECameraContextDataType::Class
245                       Записывает в DataTypeObject значение ClassProperty->PropertyClass
247                     Иначе
247                       Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
249                         Записывает в DataType значение ECameraContextDataType::Object
250                         Записывает в DataTypeObject значение ObjectProperty->PropertyClass
252                       Иначе
255                         Вызывает ensure(false)
256                         Завершает вызов без значения
259           Иначе
262             Вызывает ensure(false)
263             Завершает вызов без значения
266         Объявляет — FCameraObjectInterfaceParameterDefinition NewParameterDefinition;
267         Записывает в NewParameterDefinition.ParameterType значение ECameraObjectInterfaceParameterType::Data
268         Записывает в NewParameterDefinition.DataType значение DataType
269         Записывает в NewParameterDefinition.DataContainerType значение DataContainerType
270         Записывает в NewParameterDefinition.DataTypeObject значение DataTypeObject
271         Записывает в Action->ParameterDefinition значение NewParameterDefinition
274     Вызывает ContextMenuBuilder.AddAction(StaticCastSharedPtr<FEdGraphSchemaAction>(Action.ToSharedPtr()))
276     Завершает вызов без значения
280 Вызывает Super::GetGraphContextActions(ContextMenuBuilder)
```

<a id="sym-109338"></a>

## UCameraObjectGraphSchemaBase::CanCreateConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 283 · function

```
const FPinConnectionResponse UCameraObjectGraphSchemaBase::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

AST · строки 283–340

```
286 Если ((A->PinType.PinCategory == PC_CameraParameter || A->PinType.PinCategory == PC_CameraVariableReference || A->PinType.PinCategory == PC_CameraContextData) && B->PinType.PinCategory == PC_Self && !A->bOrphanedPin)
292   Объявляет — UCameraObjectInterfaceParameterGraphNode* NodeB = Cast<UCameraObjectInterfaceParameterGraphNode>(B->GetOwningNode());
293   Если (NodeB)
295     Объявляет — UCameraObjectInterfaceParameterGetter* ParameterGetter = NodeB->CastObject<UCameraObjectInterfaceParameterGetter>();
296     Объявляет — UCameraObjectInterfaceParameterBase* Parameter = ParameterGetter->GetInterfaceParameter();
297     Объявляет — UCameraObjectInterfaceBlendableParameter* BlendableParameter = Cast<UCameraObjectInterfaceBlendableParameter>(Parameter);
298     Если (BlendableParameter && A->PinType.PinSubCategory == UEnum::GetValueAsName(BlendableParameter->VariableType))
301       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT("Compatible pin types"))
303     Объявляет — UCameraObjectInterfaceDataParameter* DataParameter = Cast<UCameraObjectInterfaceDataParameter>(Parameter);
304     Если (DataParameter && A->PinType.PinSubCategory == UEnum::GetValueAsName(DataParameter->DataType) && A->PinType.PinSubCategoryObject == DataParameter->DataTypeObject)
308       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT("Compatible pin types"))
312 Иначе
312   Если (A->PinType.PinCategory == PC_Self && (B->PinType.PinCategory == PC_CameraParameter || B->PinType.PinCategory == PC_CameraVariableReference || B->PinType.PinCategory == PC_CameraContextData) && !B->bOrphanedPin)
318     Объявляет — UCameraObjectInterfaceParameterGraphNode* NodeA = Cast<UCameraObjectInterfaceParameterGraphNode>(A->GetOwningNode());
319     Если (NodeA)
321       Объявляет — UCameraObjectInterfaceParameterGetter* ParameterGetter = NodeA->CastObject<UCameraObjectInterfaceParameterGetter>();
322       Объявляет — UCameraObjectInterfaceParameterBase* Parameter = ParameterGetter->GetInterfaceParameter();
323       Объявляет — UCameraObjectInterfaceBlendableParameter* BlendableParameter = Cast<UCameraObjectInterfaceBlendableParameter>(Parameter);
324       Если (BlendableParameter && B->PinType.PinSubCategory == UEnum::GetValueAsName(BlendableParameter->VariableType))
327         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT("Compatible pin types"))
329       Объявляет — UCameraObjectInterfaceDataParameter* DataParameter = Cast<UCameraObjectInterfaceDataParameter>(Parameter);
330       Если (DataParameter && B->PinType.PinSubCategory == UEnum::GetValueAsName(DataParameter->DataType) && B->PinType.PinSubCategoryObject == DataParameter->DataTypeObject)
334         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT("Compatible pin types"))
339 Возвращает Super::CanCreateConnection(A, B)
```

<a id="sym-109339"></a>

## UCameraObjectGraphSchemaBase::OnTryCreateCustomConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 342 · function

```
bool UCameraObjectGraphSchemaBase::OnTryCreateCustomConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

AST · строки 342–429

```
344 Объявляет — UEdGraphPin* SourcePin = nullptr;
345 Объявляет — UEdGraphPin* TargetPin = nullptr;
346 Если (A->Direction == EGPD_Output && B->Direction == EGPD_Input)
348   Записывает в SourcePin значение A
349   Записывает в TargetPin значение B
351 Иначе
351   Если (B->Direction == EGPD_Output && A->Direction == EGPD_Input)
353     Записывает в SourcePin значение B
354     Записывает в TargetPin значение A
356 Если (!ensure(SourcePin && TargetPin))
358   Возвращает false
361 Объявляет — UObjectTreeGraphNode* SourceNode = Cast<UObjectTreeGraphNode>(SourcePin->GetOwningNode());
362 Объявляет — UObjectTreeGraphNode* TargetNode = Cast<UObjectTreeGraphNode>(TargetPin->GetOwningNode());
363 Если (!SourceNode || !TargetNode)
365   Возвращает false
368 Вызывает ensure(SourceNode->GetGraph() == TargetNode->GetGraph())
369 Объявляет — UObjectTreeGraph* Graph = Cast<UObjectTreeGraph>(SourceNode->GetGraph());
370 Если (!ensure(Graph))
372   Возвращает false
375 Объявляет — UBaseCameraObject* CameraObject = Cast<UBaseCameraObject>(Graph->GetRootObject());
376 Если (!CameraObject)
378   Возвращает false
382 Если (UCameraObjectInterfaceParameterGraphNode* ParameterNode = Cast<UCameraObjectInterfaceParameterGraphNode>(SourceNode))
384   Если (SourcePin->PinType.PinCategory == PC_Self && (TargetPin->PinType.PinCategory == PC_CameraParameter || TargetPin->PinType.PinCategory == PC_CameraVariableReference || TargetPin->PinType.PinCategory == PC_CameraContextData))
389     Вызывает CameraObject->Modify()
391     Объявляет — FCameraObjectConnection NewConnection;
392     Записывает в NewConnection.Source значение SourceNode->GetObject()
393     Записывает в NewConnection.Target значение TargetNode->GetObject()
394     Записывает в NewConnection.TargetPropertyName значение TargetPin->PinName
395     Вызывает CameraObject->Connections.Connections.Add(NewConnection)
397     Возвращает true
402 Объявляет — bool bDoFlowConnection = false;
403 Если (SourcePin->PinType.PinCategory == PC_CameraVariableReference && (TargetPin->PinType.PinCategory == PC_CameraParameter || TargetPin->PinType.PinCategory == PC_CameraVariableReference))
407   Записывает в bDoFlowConnection значение true
409 Иначе
409   Если (SourcePin->PinType.PinCategory == PC_CameraContextData && TargetPin->PinType.PinCategory == PC_CameraContextData)
412     Записывает в bDoFlowConnection значение true
414 Если (bDoFlowConnection)
416   Вызывает CameraObject->Modify()
418   Объявляет — FCameraObjectConnection NewConnection;
419   Записывает в NewConnection.Source значение SourceNode->GetObject()
420   Записывает в NewConnection.SourcePropertyName значение SourcePin->PinName
421   Записывает в NewConnection.Target значение TargetNode->GetObject()
422   Записывает в NewConnection.TargetPropertyName значение TargetPin->PinName
423   Вызывает CameraObject->Connections.Connections.Add(NewConnection)
425   Возвращает true
428 Возвращает false
```

<a id="sym-109340"></a>

## UCameraObjectGraphSchemaBase::OnBreakCustomPinLinks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 431 · function

```
bool UCameraObjectGraphSchemaBase::OnBreakCustomPinLinks(UEdGraphPin & TargetPin) const
```

AST · строки 431–476

```
433 Объявляет — UObjectTreeGraphNode* Node = Cast<UObjectTreeGraphNode>(TargetPin.GetOwningNode());
434 Если (!Node)
436   Возвращает false
439 Объявляет — UObjectTreeGraph* Graph = Cast<UObjectTreeGraph>(Node->GetGraph());
440 Если (!ensure(Graph))
442   Возвращает false
445 Объявляет — UBaseCameraObject* CameraObject = Cast<UBaseCameraObject>(Graph->GetRootObject());
446 Если (!CameraObject)
448   Возвращает false
451 Объявляет — UObject* Object = Node->GetObject();
452 Если (!Object)
454   Возвращает false
457 Объявляет — bool bFoundAny = false;
458 Цикл — for (auto It = CameraObject->Connections.Connections.CreateIterator(); It; ++It)
460   Операция — FCameraObjectConnection& Connection(*It)
461   Если ( (Connection.Source == Object && TargetPin.PinName == Connection.SourcePropertyName) || (Connection.Target == Object && TargetPin.PinName == Connection.TargetPropertyName) )
466     Если (!bFoundAny)
468       Вызывает CameraObject->Modify()
469       Записывает в bFoundAny значение true
472     Вызывает It.RemoveCurrent()
475 Возвращает bFoundAny
```

<a id="sym-109341"></a>

## UCameraObjectGraphSchemaBase::OnBreakSingleCustomPinLink

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 478 · function

```
bool UCameraObjectGraphSchemaBase::OnBreakSingleCustomPinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 478–521

```
480 Объявляет — UObjectTreeGraphNode* SourceNode = Cast<UObjectTreeGraphNode>(SourcePin->GetOwningNode());
481 Объявляет — UObjectTreeGraphNode* TargetNode = Cast<UObjectTreeGraphNode>(TargetPin->GetOwningNode());
482 Если (!SourceNode || !TargetNode)
484   Возвращает false
487 Объявляет — UObjectTreeGraph* Graph = Cast<UObjectTreeGraph>(SourceNode->GetGraph());
488 Если (!ensure(Graph))
490   Возвращает false
493 Объявляет — UBaseCameraObject* CameraObject = Cast<UBaseCameraObject>(Graph->GetRootObject());
494 Если (!CameraObject)
496   Возвращает false
499 Объявляет — UObject* SourceObject = SourceNode->GetObject();
500 Объявляет — UObject* TargetObject = TargetNode->GetObject();
502 Объявляет — bool bFoundAny = false;
503 Цикл — for (auto It = CameraObject->Connections.Connections.CreateIterator(); It; ++It)
505   Операция — FCameraObjectConnection& Connection(*It)
506   Если ( (Connection.Source == SourceObject && SourcePin->PinName == Connection.SourcePropertyName) && (Connection.Target == TargetObject && TargetPin->PinName == Connection.TargetPropertyName) )
511     Если (!bFoundAny)
513       Вызывает CameraObject->Modify()
514       Записывает в bFoundAny значение true
517     Вызывает It.RemoveCurrent()
520 Возвращает bFoundAny
```

<a id="sym-109342"></a>

## UCameraObjectGraphSchemaBase::GetPinTypeColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 523 · function

```
FLinearColor UCameraObjectGraphSchemaBase::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 523–537

```
525 Если (PinType.PinCategory == PC_CameraParameter || PinType.PinCategory == PC_CameraVariableReference)
527   Объявляет — const FName TypeName = PinType.PinSubCategory;
528   Возвращает PinColors.GetPinColor(TypeName)
530 Если (PinType.PinCategory == PC_CameraContextData)
532   Объявляет — const FName DataTypeName = PinType.PinSubCategory;
533   Возвращает PinColors.GetContextDataPinColor(DataTypeName)
536 Возвращает UObjectTreeGraphSchema::GetPinTypeColor(PinType)
```

<a id="sym-109343"></a>

## FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::FCameraObjectGraphSchemaAction_NewInterfaceParameterNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 539 · function

```
FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::FCameraObjectGraphSchemaAction_NewInterfaceParameterNode()
```

AST · строки 539–541

```
540 Пустое тело функции.
```

<a id="sym-109344"></a>

## FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::FCameraObjectGraphSchemaAction_NewInterfaceParameterNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 543 · function

```
FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::FCameraObjectGraphSchemaAction_NewInterfaceParameterNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords)
```

AST · строки 543–546

```
544 Инициализирует — : FEdGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InGrouping, InKeywords)
545 Пустое тело функции.
```

<a id="sym-109345"></a>

## FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::PerformAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 548 · function

```
UEdGraphNode * FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,FPerformGraphActionLocation Location,bool bSelectNewNode)
```

AST · строки 548–634

```
550 Объявляет — using namespace UE::Cameras;
552 Объявляет — UObjectTreeGraph* ObjectTreeGraph = Cast<UObjectTreeGraph>(ParentGraph);
553 Если (!ensure(ObjectTreeGraph))
555   Возвращает nullptr
558 Объявляет — UBaseCameraObject* CameraObject = Cast<UBaseCameraObject>(ObjectTreeGraph->GetRootObject());
559 Если (!ensure(CameraObject))
561   Возвращает nullptr
564 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateNewNodeAction", "Create New Node"));
566 Объявляет — const UCameraObjectGraphSchemaBase* Schema = CastChecked<UCameraObjectGraphSchemaBase>(ParentGraph->GetSchema());
568 Вызывает CameraObject->Modify()
571 Объявляет — UCameraObjectInterfaceParameterBase* NewInterfaceParameter = nullptr;
572 Если (ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Blendable)
574   Объявляет — UCameraObjectInterfaceBlendableParameter* NewBlendableParameter = NewObject<UCameraObjectInterfaceBlendableParameter>(CameraObject, NAME_None, RF_Transactional);
575   Записывает в NewBlendableParameter->VariableType значение ParameterDefinition.VariableType
576   Записывает в NewBlendableParameter->BlendableStructType значение ParameterDefinition.BlendableStructType
577   Вызывает CameraObject->Interface.BlendableParameters.Add(NewBlendableParameter)
578   Записывает в NewInterfaceParameter значение NewBlendableParameter
580 Иначе
580   Если (ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Data)
582     Объявляет — UCameraObjectInterfaceDataParameter* NewDataParameter = NewObject<UCameraObjectInterfaceDataParameter>(CameraObject, NAME_None, RF_Transactional);
583     Записывает в NewDataParameter->DataType значение ParameterDefinition.DataType
584     Записывает в NewDataParameter->DataContainerType значение ParameterDefinition.DataContainerType
585     Записывает в NewDataParameter->DataTypeObject значение ParameterDefinition.DataTypeObject
586     Вызывает CameraObject->Interface.DataParameters.Add(NewDataParameter)
587     Записывает в NewInterfaceParameter значение NewDataParameter
590 Если (!ensure(NewInterfaceParameter))
592   Возвращает nullptr
595 Записывает в NewInterfaceParameter->InterfaceParameterName значение FromPin ? FromPin->GetName() : NewInterfaceParameter->GetName()
599 Если (FromPin)
601   Если (UObjectTreeGraphNode* FromGraphNode = Cast<UObjectTreeGraphNode>(FromPin->GetOwningNode()))
603     Если (UCameraNode* FromCameraNode = FromGraphNode->CastObject<UCameraNode>())
605       Объявляет — const FName TargetPropertyName = FromPin->GetFName();
606       Объявляет — FCameraObjectInterfaceParameterDefinition NewParameterDefinition;
607       Вызывает NewInterfaceParameter->GetParameterDefinition(NewParameterDefinition)
608       Вызывает FCameraObjectInterfaceParameterBuilder::SetDefaultParameterValue( CameraObject, NewParameterDefinition, FromCameraNode, TargetPropertyName, true)
615 Объявляет — UCameraObjectInterfaceParameterGetter* NewGetter = NewObject<UCameraObjectInterfaceParameterGetter>(CameraObject, NAME_None, RF_Transactional);
616 Записывает в NewGetter->ParameterGuid значение NewInterfaceParameter->GetGuid()
617 Вызывает ensure(NewGetter->ParameterGuid.IsValid())
619 Вызывает ObjectTreeGraph->Modify()
621 Объявляет — UObjectTreeGraphNode* NewGetterNode = CastChecked<UObjectTreeGraphNode>(Schema->CreateObjectNode(ObjectTreeGraph, NewGetter));
623 Вызывает Schema->AddConnectableObject(ObjectTreeGraph, NewGetter)
625 Записывает в NewGetterNode->NodePosX значение Location.X
626 Записывает в NewGetterNode->NodePosY значение Location.Y
627 Вызывает NewGetterNode->OnGraphNodeMoved(false)
629 Вызывает NewGetterNode->AutowireNewNode(FromPin)
631 Вызывает CameraObject->EventHandlers.Notify(&UE::Cameras::ICameraObjectEventHandler::OnCameraObjectInterfaceChanged)
633 Возвращает NewGetterNode
```

<a id="sym-109346"></a>

## FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 636 · function

```
FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode()
```

AST · строки 636–638

```
637 Пустое тело функции.
```

<a id="sym-109347"></a>

## FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 640 · function

```
FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords)
```

AST · строки 640–643

```
641 Инициализирует — : FEdGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InGrouping, InKeywords)
642 Пустое тело функции.
```

<a id="sym-109348"></a>

## FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::PerformAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectGraphSchemaBase.cpp, строка 645 · function

```
UEdGraphNode * FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,FPerformGraphActionLocation Location,bool bSelectNewNode)
```

AST · строки 645–690

```
647 Если (!ensure(InterfaceParameter))
649   Возвращает nullptr
652 Объявляет — UObjectTreeGraph* ObjectTreeGraph = Cast<UObjectTreeGraph>(ParentGraph);
653 Если (!ensure(ObjectTreeGraph))
655   Возвращает nullptr
658 Объявляет — UBaseCameraObject* CameraObject = Cast<UBaseCameraObject>(ObjectTreeGraph->GetRootObject());
659 Если (!ensure(CameraObject))
661   Возвращает nullptr
664 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateNewNodeAction", "Create New Node"));
666 Объявляет — const UCameraObjectGraphSchemaBase* Schema = CastChecked<UCameraObjectGraphSchemaBase>(ParentGraph->GetSchema());
668 Вызывает CameraObject->Modify()
671 Объявляет — UCameraObjectInterfaceParameterGetter* NewGetter = NewObject<UCameraObjectInterfaceParameterGetter>(CameraObject, NAME_None, RF_Transactional);
672 Записывает в NewGetter->ParameterGuid значение InterfaceParameter->GetGuid()
673 Вызывает ensure(NewGetter->ParameterGuid.IsValid())
675 Вызывает ParentGraph->Modify()
677 Объявляет — UObjectTreeGraphNode* NewGetterNode = CastChecked<UObjectTreeGraphNode>(Schema->CreateObjectNode(ObjectTreeGraph, NewGetter));
679 Вызывает Schema->AddConnectableObject(ObjectTreeGraph, NewGetter)
681 Записывает в NewGetterNode->NodePosX значение Location.X
682 Записывает в NewGetterNode->NodePosY значение Location.Y
683 Вызывает NewGetterNode->OnGraphNodeMoved(false)
685 Вызывает NewGetterNode->AutowireNewNode(FromPin)
687 Вызывает CameraObject->EventHandlers.Notify(&UE::Cameras::ICameraObjectEventHandler::OnCameraObjectInterfaceChanged)
689 Возвращает NewGetterNode
```

<a id="sym-109349"></a>

## UCameraObjectInterfaceParameterGraphNode::UCameraObjectInterfaceParameterGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectInterfaceParameterGraphNode.cpp, строка 11 · function

```
UCameraObjectInterfaceParameterGraphNode::UCameraObjectInterfaceParameterGraphNode(const FObjectInitializer & ObjInit)
```

AST · строки 11–14

```
12 Инициализирует — : UObjectTreeGraphNode(ObjInit)
13 Пустое тело функции.
```

<a id="sym-109350"></a>

## UCameraObjectInterfaceParameterGraphNode::GetInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectInterfaceParameterGraphNode.cpp, строка 16 · function

```
UCameraObjectInterfaceParameterBase * UCameraObjectInterfaceParameterGraphNode::GetInterfaceParameter() const
```

AST · строки 16–23

```
18 Если (UCameraObjectInterfaceParameterGetter* GetterNode = CastChecked<UCameraObjectInterfaceParameterGetter>(GetObject(), ECastCheckedType::NullAllowed))
20   Возвращает GetterNode->GetInterfaceParameter()
22 Возвращает nullptr
```

<a id="sym-109351"></a>

## UCameraObjectInterfaceParameterGraphNode::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectInterfaceParameterGraphNode.cpp, строка 25 · function

```
FText UCameraObjectInterfaceParameterGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 25–32

```
27 Если (UCameraObjectInterfaceParameterGetter* GetterNode = CastChecked<UCameraObjectInterfaceParameterGetter>(GetObject(), ECastCheckedType::NullAllowed))
29   Возвращает FText::FromString(GetterNode->GetInterfaceParameterName())
31 Возвращает FText()
```

<a id="sym-109352"></a>

## UCameraObjectInterfaceParameterGraphNode::CreateVisualWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraObjectInterfaceParameterGraphNode.cpp, строка 34 · function

```
TSharedPtr<SGraphNode> UCameraObjectInterfaceParameterGraphNode::CreateVisualWidget()
```

AST · строки 34–37

```
36 Возвращает SNew(SCameraObjectInterfaceParameterGraphNode).GraphNode(this)
```

<a id="sym-109353"></a>

## UCameraRigCameraNodeGraphSchema::UCameraRigCameraNodeGraphSchema

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigCameraNodeGraphSchema.cpp, строка 21 · function

```
UCameraRigCameraNodeGraphSchema::UCameraRigCameraNodeGraphSchema(const FObjectInitializer & ObjInit)
```

AST · строки 21–24

```
22 Инициализирует — : Super(ObjInit)
23 Пустое тело функции.
```

<a id="sym-109354"></a>

## UCameraRigCameraNodeGraphSchema::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigCameraNodeGraphSchema.cpp, строка 26 · function

```
void UCameraRigCameraNodeGraphSchema::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

AST · строки 26–56

```
28 Вызывает Super::OnBuildGraphConfig(InOutGraphConfig)
30 Объявляет — const UGameplayCamerasEditorSettings* Settings = GetDefault<UGameplayCamerasEditorSettings>();
32 Записывает в InOutGraphConfig.GraphName значение UCameraRigAsset::NodeTreeGraphName
33 Записывает в InOutGraphConfig.GraphDisplayInfo.PlainName значение LOCTEXT("NodeGraphPlainName", "CameraNodes")
34 Записывает в InOutGraphConfig.GraphDisplayInfo.DisplayName значение LOCTEXT("NodeGraphDisplayName", "Camera Nodes")
35 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(UCameraNode::StaticClass())
36 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(UCameraRigAsset::StaticClass())
37 Вызывает InOutGraphConfig.NonConnectableObjectClasses.Add(UBlendCameraNode::StaticClass())
38 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UCameraNode::StaticClass()) .StripDisplayNameSuffix(TEXT("Camera Node")) .CreateCategoryMetaData(TEXT("CameraNodeCategories")) .NodeTitleColor(Settings->CameraNodeTitleColor) .GraphNodeClass(UCameraNodeGraphNode::StaticClass())
43 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UCameraRigAsset::StaticClass()) .OnlyAsRoot() .HasSelfPin(false) .NodeTitleUsesObjectName(true) .NodeTitleColor(Settings->CameraRigAssetTitleColor)
48 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UArrayCameraNode::StaticClass()) .OnSetupNewObject(FOnSetupNewObject::CreateLambda([](UObject* NewObject) { // Add two new pins by default. UArrayCameraNode* ArrayNode = CastChecked<UArrayCameraNode>(NewObject); ArrayNode->Children.AddDefaulted(); ArrayNode->Children.AddDefaulted(); }))
```

<a id="sym-109355"></a>

## UCameraRigCameraNodeGraphSchema::OnBuildGraphConfig::__anon6c886b1f0102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigCameraNodeGraphSchema.cpp, строка 50 · function

```
UCameraRigCameraNodeGraphSchema::OnBuildGraphConfig::__anon6c886b1f0102(UObject* NewObject)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — []
52 Объявляет — UArrayCameraNode* ArrayNode = CastChecked<UArrayCameraNode>(NewObject);
53 Вызывает ArrayNode->Children.AddDefaulted()
54 Вызывает ArrayNode->Children.AddDefaulted()
```

<a id="sym-109356"></a>

## UCameraRigCameraNodeGraphSchema::CollectAllObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigCameraNodeGraphSchema.cpp, строка 58 · function

```
void UCameraRigCameraNodeGraphSchema::CollectAllObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects) const
```

AST · строки 58–92

```
60 Объявляет — using namespace UE::Cameras;
63 Вызывает CollectAllConnectableObjectsFromRootInterface(InGraph, OutAllObjects, false)
66 Объявляет — UCameraRigAsset* CameraRig = Cast<UCameraRigAsset>(InGraph->GetRootObject());
67 Если (CameraRig)
69   Объявляет — FCameraNodeHierarchy Hierarchy(CameraRig);
71   Объявляет — TSet<UObject*> AllNodeTreeObjects;
72   Вызывает ((IObjectTreeGraphRootObject*)CameraRig)->GetConnectableObjects(UCameraRigAsset::NodeTreeGraphName, AllNodeTreeObjects)
74   Объявляет — TSet<UObject*> MissingNodeTreeObjects;
75   Если (Hierarchy.FindMissingConnectableObjects(AllNodeTreeObjects, MissingNodeTreeObjects))
77     Объявляет — FNotificationInfo NotificationInfo( FText::Format( LOCTEXT("AllNodeTreeObjectsMismatch", "Found {0} nodes missing from the internal list. Please re-save the asset."), MissingNodeTreeObjects.Num()));
82     Записывает в NotificationInfo.ExpireDuration значение 4.0f
83     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
85     Перебор — for (UObject* MissingObject : MissingNodeTreeObjects)
87       Вызывает ((IObjectTreeGraphRootObject*)CameraRig)->AddConnectableObject(UCameraRigAsset::NodeTreeGraphName, MissingObject)
88       Вызывает OutAllObjects.Add(MissingObject)
```

<a id="sym-109357"></a>

## UCameraRigTransitionGraphSchema::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigTransitionGraphSchema.cpp, строка 14 · function

```
void UCameraRigTransitionGraphSchema::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

AST · строки 14–29

```
16 Вызывает Super::OnBuildGraphConfig(InOutGraphConfig)
18 Объявляет — const UGameplayCamerasEditorSettings* Settings = GetDefault<UGameplayCamerasEditorSettings>();
20 Записывает в InOutGraphConfig.GraphName значение UCameraRigAsset::TransitionsGraphName
21 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(UCameraRigAsset::StaticClass())
22 Записывает в InOutGraphConfig.GraphDisplayInfo.PlainName значение LOCTEXT("NodeGraphPlainName", "Transitions")
23 Записывает в InOutGraphConfig.GraphDisplayInfo.DisplayName значение LOCTEXT("NodeGraphDisplayName", "Transitions")
24 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UCameraRigAsset::StaticClass()) .HasSelfPin(false) .OnlyAsRoot() .NodeTitleUsesObjectName(true) .NodeTitleColor(Settings->CameraRigAssetTitleColor)
```

<a id="sym-109358"></a>

## UE::Cameras::FCameraRigTransitionObjectCollector::FindMissingConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigTransitionGraphSchemaBase.cpp, строка 26 · function

```
bool UE::Cameras::FCameraRigTransitionObjectCollector::FindMissingConnectableObjects(UCameraRigAsset * InCameraRig,const TSet<UObject * > & InTransitionObjects,TSet<UObject * > & OutMissingObjects)
```

AST · строки 26–33

```
28 Объявляет — TSet<UObject*> CollectedObjects;
29 Вызывает CollectObjects(InCameraRig, CollectedObjects)
31 Записывает в OutMissingObjects значение CollectedObjects.Difference(InTransitionObjects)
32 Возвращает !OutMissingObjects.IsEmpty()
```

<a id="sym-109359"></a>

## UE::Cameras::FCameraRigTransitionObjectCollector::CollectObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigTransitionGraphSchemaBase.cpp, строка 37 · function

```
void UE::Cameras::FCameraRigTransitionObjectCollector::CollectObjects(UCameraRigAsset * InCameraRig,TSet<UObject * > & OutObjects)
```

AST · строки 37–46

```
39 Если (!InCameraRig)
41   Завершает вызов без значения
44 Вызывает CollectTransitions(InCameraRig->EnterTransitions, OutObjects)
45 Вызывает CollectTransitions(InCameraRig->ExitTransitions, OutObjects)
```

<a id="sym-109360"></a>

## UE::Cameras::FCameraRigTransitionObjectCollector::CollectTransitions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigTransitionGraphSchemaBase.cpp, строка 48 · function

```
void UE::Cameras::FCameraRigTransitionObjectCollector::CollectTransitions(TArrayView<TObjectPtr<UCameraRigTransition>> Transitions,TSet<UObject * > & OutObjects)
```

AST · строки 48–72

```
50 Перебор — for (TObjectPtr<UCameraRigTransition> Transition : Transitions)
52   Если (Transition)
54     Вызывает OutObjects.Add(Transition)
58     Если (Transition->Blend)
60       Вызывает OutObjects.Add(Transition->Blend)
63     Перебор — for (UCameraRigTransitionCondition* Condition : Transition->Conditions)
65       Если (Condition)
67         Вызывает OutObjects.Add(Condition)
```

<a id="sym-109361"></a>

## UCameraRigTransitionGraphSchemaBase::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigTransitionGraphSchemaBase.cpp, строка 77 · function

```
void UCameraRigTransitionGraphSchemaBase::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

AST · строки 77–98

```
79 Объявляет — using namespace UE::Cameras;
81 Вызывает Super::OnBuildGraphConfig(InOutGraphConfig)
83 Объявляет — const UGameplayCamerasEditorSettings* Settings = GetDefault<UGameplayCamerasEditorSettings>();
85 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(UCameraRigTransition::StaticClass())
86 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(UCameraRigTransitionCondition::StaticClass())
87 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(UBlendCameraNode::StaticClass())
88 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UCameraRigTransition::StaticClass()) .NodeTitleColor(Settings->CameraRigTransitionTitleColor)
90 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UCameraRigTransitionCondition::StaticClass()) .StripDisplayNameSuffix(TEXT("Transition Condition")) .NodeTitleColor(Settings->CameraRigTransitionConditionTitleColor)
93 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UBlendCameraNode::StaticClass()) .StripDisplayNameSuffix(TEXT("Camera Node")) .CreateCategoryMetaData(TEXT("CameraNodeCategories")) .NodeTitleColor(Settings->CameraBlendNodeTitleColor) .GraphNodeClass(UCameraNodeGraphNode::StaticClass())
```

<a id="sym-109362"></a>

## UCameraRigTransitionGraphSchemaBase::CollectAllObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraRigTransitionGraphSchemaBase.cpp, строка 100 · function

```
void UCameraRigTransitionGraphSchemaBase::CollectAllObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects) const
```

AST · строки 100–133

```
102 Объявляет — using namespace UE::Cameras;
105 Вызывает CollectAllConnectableObjectsFromRootInterface(InGraph, OutAllObjects, false)
108 Объявляет — UCameraRigAsset* CameraRig = Cast<UCameraRigAsset>(InGraph->GetRootObject());
109 Если (CameraRig)
111   Объявляет — TSet<UObject*> AllTransitionObjects;
112   Вызывает ((IObjectTreeGraphRootObject*)CameraRig)->GetConnectableObjects(UCameraRigAsset::TransitionsGraphName, AllTransitionObjects)
114   Объявляет — TSet<UObject*> MissingTransitionObjects;
115   Если (FCameraRigTransitionObjectCollector::FindMissingConnectableObjects( CameraRig, AllTransitionObjects, MissingTransitionObjects))
118     Объявляет — FNotificationInfo NotificationInfo( FText::Format( LOCTEXT("AllTransitionObjectsMismatch", "Found {0} nodes missing from the internal list. Please re-save the asset."), MissingTransitionObjects.Num()));
123     Записывает в NotificationInfo.ExpireDuration значение 4.0f
124     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
126     Перебор — for (UObject* MissingObject : MissingTransitionObjects)
128       Вызывает ((IObjectTreeGraphRootObject*)CameraRig)->AddConnectableObject(UCameraRigAsset::TransitionsGraphName, MissingObject)
129       Вызывает OutAllObjects.Add(MissingObject)
```

<a id="sym-109363"></a>

## UCameraShakeCameraNodeGraphSchema::UCameraShakeCameraNodeGraphSchema

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraShakeCameraNodeGraphSchema.cpp, строка 16 · function

```
UCameraShakeCameraNodeGraphSchema::UCameraShakeCameraNodeGraphSchema(const FObjectInitializer & ObjInit)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjInit)
18 Пустое тело функции.
```

<a id="sym-109364"></a>

## UCameraShakeCameraNodeGraphSchema::CollectAllObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraShakeCameraNodeGraphSchema.cpp, строка 21 · function

```
void UCameraShakeCameraNodeGraphSchema::CollectAllObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects) const
```

AST · строки 21–27

```
23 Объявляет — using namespace UE::Cameras;
26 Вызывает CollectAllConnectableObjectsFromRootInterface(InGraph, OutAllObjects, false)
```

<a id="sym-109365"></a>

## UCameraShakeCameraNodeGraphSchema::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraShakeCameraNodeGraphSchema.cpp, строка 29 · function

```
void UCameraShakeCameraNodeGraphSchema::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

AST · строки 29–50

```
31 Вызывает Super::OnBuildGraphConfig(InOutGraphConfig)
33 Объявляет — const UGameplayCamerasEditorSettings* Settings = GetDefault<UGameplayCamerasEditorSettings>();
35 Записывает в InOutGraphConfig.GraphDisplayInfo.PlainName значение LOCTEXT("NodeGraphPlainName", "CameraShakeNodes")
36 Записывает в InOutGraphConfig.GraphDisplayInfo.DisplayName значение LOCTEXT("NodeGraphDisplayName", "Camera Shake Nodes")
37 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(UShakeCameraNode::StaticClass())
38 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(USimpleFixedTimeBlendCameraNode::StaticClass())
39 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(UCameraShakeAsset::StaticClass())
40 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UCameraShakeAsset::StaticClass()) .OnlyAsRoot() .HasSelfPin(false) .NodeTitleUsesObjectName(true) .NodeTitleColor(Settings->CameraShakeAssetTitleColor)
45 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UShakeCameraNode::StaticClass()) .StripDisplayNameSuffix(TEXT("Camera Node")) .CreateCategoryMetaData(TEXT("CameraNodeCategories")) .NodeTitleColor(Settings->CameraNodeTitleColor) .GraphNodeClass(UCameraNodeGraphNode::StaticClass())
```

<a id="sym-109366"></a>

## UCameraSharedTransitionGraphSchema::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/CameraSharedTransitionGraphSchema.cpp, строка 13 · function

```
void UCameraSharedTransitionGraphSchema::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

AST · строки 13–28

```
15 Вызывает Super::OnBuildGraphConfig(InOutGraphConfig)
17 Объявляет — const UGameplayCamerasEditorSettings* Settings = GetDefault<UGameplayCamerasEditorSettings>();
19 Записывает в InOutGraphConfig.GraphName значение UCameraAsset::SharedTransitionsGraphName
20 Вызывает InOutGraphConfig.ConnectableObjectClasses.Add(UCameraAsset::StaticClass())
21 Записывает в InOutGraphConfig.GraphDisplayInfo.PlainName значение LOCTEXT("NodeGraphPlainName", "SharedTransitions")
22 Записывает в InOutGraphConfig.GraphDisplayInfo.DisplayName значение LOCTEXT("NodeGraphDisplayName", "Shared Transitions")
23 Вызывает InOutGraphConfig.ObjectClassConfigs.Emplace(UCameraAsset::StaticClass()) .HasSelfPin(false) .OnlyAsRoot() .NodeTitleUsesObjectName(true) .NodeTitleColor(Settings->CameraAssetTitleColor)
```

<a id="sym-109367"></a>

## UE::Cameras::FGameplayCamerasGraphPanelPinFactory::CreatePin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/GameplayCamerasGraphPanelPinFactory.cpp, строка 14 · function

```
TSharedPtr<SGraphPin> UE::Cameras::FGameplayCamerasGraphPanelPinFactory::CreatePin(UEdGraphPin * Pin) const
```

AST · строки 14–32

```
16 Если (!Pin)
18   Возвращает nullptr
21 Объявляет — const FEdGraphPinType& PinType = Pin->PinType;
22 Объявляет — const UClass* PinPropertyClass = Cast<const UClass>(PinType.PinSubCategoryObject);
23 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Object && PinPropertyClass)
25   Если (PinPropertyClass->IsChildOf<UCameraVariableAsset>())
27     Возвращает SNew(SCameraVariableNameGraphPin, Pin)
31 Возвращает nullptr
```

<a id="sym-109368"></a>

## FObjectTreeConnectionDrawingPolicy::FObjectTreeConnectionDrawingPolicy

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeConnectionDrawingPolicy.cpp, строка 5 · function

```
FObjectTreeConnectionDrawingPolicy::FObjectTreeConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

AST · строки 5–11

```
6 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
9 Записывает в ArrowImage значение nullptr
10 Записывает в ArrowRadius значение FVector2D::ZeroVector
```

<a id="sym-109369"></a>

## FObjectTreeClassDragDropOp::New

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeDragDropOp.cpp, строка 14 · function

```
TSharedRef<FObjectTreeClassDragDropOp> FObjectTreeClassDragDropOp::New(UClass * ObjectClass)
```

AST · строки 14–19

```
16 Объявляет — TArray<UClass*> ObjectClasses;
17 Вызывает ObjectClasses.Add(ObjectClass)
18 Возвращает New(ObjectClasses)
```

<a id="sym-109370"></a>

## FObjectTreeClassDragDropOp::New

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeDragDropOp.cpp, строка 21 · function

```
TSharedRef<FObjectTreeClassDragDropOp> FObjectTreeClassDragDropOp::New(TArrayView<UClass * > ObjectClasses)
```

AST · строки 21–27

```
23 Объявляет — TSharedRef<FObjectTreeClassDragDropOp> Operation = MakeShared<FObjectTreeClassDragDropOp>();
24 Записывает в Operation->ObjectClasses значение ObjectClasses
25 Вызывает Operation->Construct()
26 Возвращает Operation
```

<a id="sym-109371"></a>

## FObjectTreeClassDragDropOp::ExecuteDragOver

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeDragDropOp.cpp, строка 29 · function

```
FReply FObjectTreeClassDragDropOp::ExecuteDragOver(TSharedPtr<SGraphEditor> GraphEditor)
```

AST · строки 29–61

```
31 Объявляет — UObjectTreeGraph* Graph = CastChecked<UObjectTreeGraph>(GraphEditor->GetCurrentGraph());
32 Объявляет — TArray<UClass*> PlaceableClasses = FilterPlaceableObjectClasses(Graph);
34 Если (PlaceableClasses.Num() == ObjectClasses.Num())
36   Объявляет — const FSlateBrush* OKIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
37   Вызывает SetToolTip( FText::Format( LOCTEXT("OnDragOver_Success", "Create {0} node(s) from the dragged object classes"), ObjectClasses.Num()), OKIcon)
43 Иначе
43   Если (PlaceableClasses.Num() > 0)
45     Объявляет — const FSlateBrush* WarnIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OKWarn"));
46     Вызывает SetToolTip( FText::Format( LOCTEXT("OnDragOver_Warning", "Create {0} node(s) from the dragged object classes, ignoring {1} that can't be created in this graph"), PlaceableClasses.Num(), (ObjectClasses.Num() - PlaceableClasses.Num())), WarnIcon)
52   Иначе
54     Объявляет — const FSlateBrush* ErrorIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
55     Вызывает SetToolTip( LOCTEXT("OnDragOver_Error", "The dragged object classes can't be created in this graph"), ErrorIcon)
60 Возвращает FReply::Handled()
```

<a id="sym-109372"></a>

## FObjectTreeClassDragDropOp::ExecuteDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeDragDropOp.cpp, строка 63 · function

```
FReply FObjectTreeClassDragDropOp::ExecuteDrop(TSharedPtr<SGraphEditor> GraphEditor,const FSlateCompatVector2f & NewLocation)
```

AST · строки 63–84

```
65 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropObjectClasses", "Drop New Nodes"));
67 Объявляет — UObjectTreeGraph* Graph = CastChecked<UObjectTreeGraph>(GraphEditor->GetCurrentGraph());
68 Объявляет — TArray<UClass*> PlaceableClasses = FilterPlaceableObjectClasses(Graph);
70 Вызывает GraphEditor->ClearSelectionSet()
72 Объявляет — FSlateCompatVector2f CurLocation = NewLocation;
73 Перебор — for (UClass* PlaceableClass : PlaceableClasses)
75   Объявляет — FObjectTreeGraphSchemaAction_NewNode Action;
76   Записывает в Action.ObjectClass значение PlaceableClass
77   Объявляет — UEdGraphNode* NewNode = Action.PerformAction(Graph, nullptr, CurLocation, false);
78   Вызывает GraphEditor->SetNodeSelection(NewNode, true)
80   Обновляет CurLocation операцией += с FSlateCompatVector2f(20.0f, 20.0f)
83 Возвращает FReply::Handled()
```

<a id="sym-109373"></a>

## FObjectTreeClassDragDropOp::FilterPlaceableObjectClasses

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeDragDropOp.cpp, строка 86 · function

```
TArray<UClass * > FObjectTreeClassDragDropOp::FilterPlaceableObjectClasses(UObjectTreeGraph * InGraph)
```

AST · строки 86–95

```
88 Объявляет — const FObjectTreeGraphConfig& GraphConfig = InGraph->GetConfig();
89 Объявляет — TArray<UClass*> PlaceableClasses = ObjectClasses.FilterByPredicate( [&GraphConfig](UClass* ObjectClass) { return GraphConfig.IsConnectable(ObjectClass); });
94 Возвращает PlaceableClasses
```

<a id="sym-109374"></a>

## FObjectTreeClassDragDropOp::FilterPlaceableObjectClasses::__anon96f5ad1b0102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeDragDropOp.cpp, строка 91 · function

```
FObjectTreeClassDragDropOp::FilterPlaceableObjectClasses::__anon96f5ad1b0102(UClass* ObjectClass)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&GraphConfig]
92 Возвращает GraphConfig.IsConnectable(ObjectClass)
```

<a id="sym-109375"></a>

## UObjectTreeGraph::UObjectTreeGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraph.cpp, строка 13 · function

```
UObjectTreeGraph::UObjectTreeGraph(const FObjectInitializer & ObjInit)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjInit)
16 Записывает в Schema значение UObjectTreeGraphSchema::StaticClass()
```

<a id="sym-109376"></a>

## UObjectTreeGraph::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraph.cpp, строка 19 · function

```
void UObjectTreeGraph::Reset(TObjectPtr<UObject> InRootObject,const FObjectTreeGraphConfig & InConfig)
```

AST · строки 19–30

```
21 Записывает в WeakRootObject значение InRootObject
23 Записывает в Config значение InConfig
24 Если (!Config.DefaultGraphNodeClass)
26   Записывает в Config.DefaultGraphNodeClass значение UObjectTreeGraphNode::StaticClass()
29 Вызывает RebuildGraph()
```

<a id="sym-109377"></a>

## UObjectTreeGraph::FindObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraph.cpp, строка 32 · function

```
UObjectTreeGraphNode * UObjectTreeGraph::FindObjectNode(UObject * InObject) const
```

AST · строки 32–45

```
34 Перебор — for (UEdGraphNode* Node : Nodes)
36   Если (UObjectTreeGraphNode* ObjectNode = Cast<UObjectTreeGraphNode>(Node))
38     Если (ObjectNode->GetObject() == InObject)
40       Возвращает ObjectNode
44 Возвращает nullptr
```

<a id="sym-109378"></a>

## UObjectTreeGraph::GetConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraph.cpp, строка 47 · function

```
const FObjectTreeGraphConfig & UObjectTreeGraph::GetConfig() const
```

Границы Ctags · строки 47–50

```
49 Возвращает Config
```

<a id="sym-109379"></a>

## UObjectTreeGraph::RebuildGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraph.cpp, строка 52 · function

```
void UObjectTreeGraph::RebuildGraph()
```

AST · строки 52–59

```
54 Объявляет — const UObjectTreeGraphSchema* GraphSchema = Cast<UObjectTreeGraphSchema>(GetSchema());
55 Если (ensure(GraphSchema))
57   Вызывает GraphSchema->RebuildGraph(this)
```

<a id="sym-109380"></a>

## UObjectTreeGraphCommentNode::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphCommentNode.cpp, строка 18 · function

```
void UObjectTreeGraphCommentNode::Initialize(UObjectTreeGraphComment * InObject)
```

Выполняет присваивание WeakObject из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в WeakObject значение InObject
```

<a id="sym-109381"></a>

## UObjectTreeGraphCommentNode::CreateVisualWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphCommentNode.cpp, строка 23 · function

```
TSharedPtr<SGraphNode> UObjectTreeGraphCommentNode::CreateVisualWidget()
```

AST · строки 23–26

```
25 Возвращает SNew(SObjectTreeGraphCommentNode).GraphNode(this)
```

<a id="sym-109382"></a>

## UObjectTreeGraphCommentNode::GetNodeContextMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphCommentNode.cpp, строка 28 · function

```
void UObjectTreeGraphCommentNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 28–78

```
30 Объявляет — const FGraphEditorCommandsImpl& GraphEditorCommands = FGraphEditorCommands::Get();
31 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
35 Объявляет — FToolMenuSection& Section = Menu->AddSection( "ObjectTreeGraphNodeGenericActions", LOCTEXT("GenericActionsMenuHeader", "General"));
38 Вызывает Section.AddMenuEntry(GenericCommands.Delete)
39 Вызывает Section.AddMenuEntry(GenericCommands.Cut)
40 Вызывает Section.AddMenuEntry(GenericCommands.Copy)
41 Вызывает Section.AddMenuEntry(GenericCommands.Duplicate)
46 Объявляет — FToolMenuSection& Section = Menu->AddSection( "ObjectTreeGraphOrganizationActions", LOCTEXT("OrganizationActionsMenuHeader", "Organization"));
49 Вызывает Section.AddSubMenu( "Alignment", LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewToolMenuDelegate::CreateLambda([&GraphEditorCommands](UToolMenu* InMenu) { FToolMenuSection& SubMenuSection = InMenu->AddSection( "ObjectTreeGraphAlignmentActions", LOCTEXT("AlignmentHeader", "Alignment")); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesTop); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesMiddle); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesBottom); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesLeft); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesCenter); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesRight); SubMenuSection.AddMenuEntry(GraphEditorCommands.StraightenConnections); }))
66 Вызывает Section.AddSubMenu( "Distribution", LOCTEXT("DistributionHeader", "Distribution"), FText(), FNewToolMenuDelegate::CreateLambda([&GraphEditorCommands](UToolMenu* InMenu) { FToolMenuSection& SubMenuSection = InMenu->AddSection( "ObjectTreeGraphDistributionActions", LOCTEXT("DistributionHeader", "Distribution")); SubMenuSection.AddMenuEntry(GraphEditorCommands.DistributeNodesHorizontally); SubMenuSection.AddMenuEntry(GraphEditorCommands.DistributeNodesVertically); }))
```

<a id="sym-109383"></a>

## UObjectTreeGraphCommentNode::GetNodeContextMenuActions::__anond4c048b40102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphCommentNode.cpp, строка 54 · function

```
UObjectTreeGraphCommentNode::GetNodeContextMenuActions::__anond4c048b40102(UToolMenu* InMenu)
```

Лямбда AST · строки 54–64

```
53 Захват лямбды — [&GraphEditorCommands]
55 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection( "ObjectTreeGraphAlignmentActions", LOCTEXT("AlignmentHeader", "Alignment"));
57 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesTop)
58 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesMiddle)
59 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesBottom)
60 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesLeft)
61 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesCenter)
62 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesRight)
63 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.StraightenConnections)
```

<a id="sym-109384"></a>

## UObjectTreeGraphCommentNode::GetNodeContextMenuActions::__anond4c048b40202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphCommentNode.cpp, строка 71 · function

```
UObjectTreeGraphCommentNode::GetNodeContextMenuActions::__anond4c048b40202(UToolMenu* InMenu)
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [&GraphEditorCommands]
72 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection( "ObjectTreeGraphDistributionActions", LOCTEXT("DistributionHeader", "Distribution"));
74 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.DistributeNodesHorizontally)
75 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.DistributeNodesVertically)
```

<a id="sym-109385"></a>

## UObjectTreeGraphCommentNode::PostPlacedNewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphCommentNode.cpp, строка 80 · function

```
void UObjectTreeGraphCommentNode::PostPlacedNewNode()
```

AST · строки 80–100

```
82 Вызывает Super::PostPlacedNewNode()
84 Записывает в MoveMode значение ECommentBoxMode::GroupMovement
86 Объявляет — UObjectTreeGraphComment* CommentObject = WeakObject.Get();
87 Если (CommentObject)
89   Объявляет — UObjectTreeGraph* OuterGraph = CastChecked<UObjectTreeGraph>(GetGraph());
90   Объявляет — const FObjectTreeGraphConfig& OuterGraphConfig = OuterGraph->GetConfig();
92   Вызывает CommentObject->GetGraphNodePosition(OuterGraphConfig.GraphName, NodePosX, NodePosY)
94   Записывает в NodeWidth значение CommentObject->GraphNodeSize.X
95   Записывает в NodeHeight значение CommentObject->GraphNodeSize.Y
97   Записывает в NodeComment значение CommentObject->CommentText
98   Записывает в CommentColor значение CommentObject->CommentColor
```

<a id="sym-109386"></a>

## UObjectTreeGraphCommentNode::ResizeNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphCommentNode.cpp, строка 102 · function

```
void UObjectTreeGraphCommentNode::ResizeNode(const FSlateCompatVector2f & NewSize)
```

AST · строки 102–113

```
104 Вызывает Super::ResizeNode(NewSize)
106 Если (UObjectTreeGraphComment* Object = WeakObject.Get())
108   Вызывает Object->Modify()
109   Записывает в Object->GraphNodeSize значение FIntVector2((int32)NewSize.X, (int32)NewSize.Y)
111   Записывает в Object->GraphNodePos значение FIntVector2(NodePosX, NodePosY)
```

<a id="sym-109387"></a>

## UObjectTreeGraphCommentNode::OnRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphCommentNode.cpp, строка 115 · function

```
void UObjectTreeGraphCommentNode::OnRenameNode(const FString & NewName)
```

AST · строки 115–129

```
117 Вызывает Super::OnRenameNode(NewName)
119 Объявляет — UObjectTreeGraphComment* CommentObject = WeakObject.Get();
120 Если (CommentObject)
122   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameNode", "Rename Node"));
124   Объявляет — UObjectTreeGraph* OuterGraph = CastChecked<UObjectTreeGraph>(GetGraph());
125   Объявляет — const FObjectTreeGraphConfig& OuterGraphConfig = OuterGraph->GetConfig();
127   Вызывает CommentObject->OnRenameGraphNode(OuterGraphConfig.GraphName, NewName)
```

<a id="sym-109388"></a>

## UObjectTreeGraphCommentNode::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphCommentNode.cpp, строка 131 · function

```
void UObjectTreeGraphCommentNode::OnGraphNodeMoved(bool bMarkDirty)
```

AST · строки 131–142

```
133 Объявляет — UObject* Object = WeakObject.Get();
134 Объявляет — IObjectTreeGraphObject* GraphObject = Cast<IObjectTreeGraphObject>(Object);
135 Если (GraphObject)
137   Объявляет — UObjectTreeGraph* OuterGraph = CastChecked<UObjectTreeGraph>(GetGraph());
138   Объявляет — const FObjectTreeGraphConfig& OuterGraphConfig = OuterGraph->GetConfig();
140   Вызывает GraphObject->OnGraphNodeMoved(OuterGraphConfig.GraphName, NodePosX, NodePosY, bMarkDirty)
```

<a id="sym-109389"></a>

## FObjectTreeGraphClassConfig::FObjectTreeGraphClassConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 13 · function

```
FObjectTreeGraphClassConfig::FObjectTreeGraphClassConfig()
```

AST · строки 13–21

```
14 Инициализирует — : _SelfPinName(NAME_None) , _HasSelfPin(true) , _NodeTitleUsesObjectName(false) , _CanCreateNew(true) , _CanDelete(true) , _CreateCategoryMetaData(TEXT("ObjectTreeGraphCategory"))
20 Пустое тело функции.
```

<a id="sym-109390"></a>

## FObjectTreeGraphClassConfig::OnlyAsRoot

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 23 · function

```
FObjectTreeGraphClassConfig & FObjectTreeGraphClassConfig::OnlyAsRoot()
```

Границы Ctags · строки 23–28

```
25 Вызывает CanCreateNew(false)
26 Вызывает CanDelete(false)
27 Возвращает *this
```

<a id="sym-109391"></a>

## FObjectTreeGraphClassConfigs::FObjectTreeGraphClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 32 · function

```
FObjectTreeGraphClassConfigs::FObjectTreeGraphClassConfigs()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-109392"></a>

## FObjectTreeGraphClassConfigs::FObjectTreeGraphClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 36 · function

```
FObjectTreeGraphClassConfigs::FObjectTreeGraphClassConfigs(TArrayView<const FObjectTreeGraphClassConfig * > InClassConfigs)
```

AST · строки 36–39

```
37 Инициализирует — : InnerConfigs(InClassConfigs)
38 Пустое тело функции.
```

<a id="sym-109393"></a>

## FObjectTreeGraphClassConfigs::GetStripDisplayNameSuffixes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 41 · function

```
void FObjectTreeGraphClassConfigs::GetStripDisplayNameSuffixes(TArray<FString> & OutSuffixes) const
```

AST · строки 41–47

```
43 Перебор — for (const FObjectTreeGraphClassConfig* InnerConfig : InnerConfigs)
45   Вызывает OutSuffixes.Append(InnerConfig->StripDisplayNameSuffixes())
```

<a id="sym-109394"></a>

## FObjectTreeGraphClassConfigs::GetPropertyPinDirectionOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 49 · function

```
TOptional<EEdGraphPinDirection> FObjectTreeGraphClassConfigs::GetPropertyPinDirectionOverride(const FName & InPropertyName) const
```

AST · строки 49–60

```
51 Перебор — for (const FObjectTreeGraphClassConfig* InnerConfig : InnerConfigs)
53   Объявляет — TOptional<EEdGraphPinDirection> DirectionOverride = InnerConfig->GetPropertyPinDirectionOverride(InPropertyName);
54   Если (DirectionOverride.IsSet())
56     Возвращает DirectionOverride
59 Возвращает TOptional<EEdGraphPinDirection>()
```

<a id="sym-109395"></a>

## FObjectTreeGraphConfig::FObjectTreeGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 62 · function

```
FObjectTreeGraphConfig::FObjectTreeGraphConfig()
```

AST · строки 62–68

```
63 Инициализирует — : DefaultSelfPinName(NAME_Self) , DefaultGraphNodeTitleColor(FLinearColor(0.549f, 0.745f, 0.698f)) , DefaultGraphNodeTitleTextColor(FLinearColor::White) , DefaultGraphNodeBodyTintColor(FLinearColor::White)
67 Пустое тело функции.
```

<a id="sym-109396"></a>

## FObjectTreeGraphConfig::IsConnectable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 70 · function

```
bool FObjectTreeGraphConfig::IsConnectable(UClass * InObjectClass) const
```

AST · строки 70–96

```
72 Если (!ensure(InObjectClass))
74   Возвращает false
77 Объявляет — const bool bIsConnectable = Algo::AnyOf(ConnectableObjectClasses, [InObjectClass](UClass* Item) { return InObjectClass->IsChildOf(Item); });
81 Если (!bIsConnectable)
83   Возвращает false
86 Объявляет — const bool bIsExcluded = Algo::AnyOf(NonConnectableObjectClasses, [InObjectClass](UClass* Item) { return InObjectClass->IsChildOf(Item); });
90 Если (bIsExcluded)
92   Возвращает false
95 Возвращает true
```

<a id="sym-109397"></a>

## FObjectTreeGraphConfig::IsConnectable::__anon20b697310102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 78 · function

```
FObjectTreeGraphConfig::IsConnectable::__anon20b697310102(UClass* Item)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [InObjectClass]
79 Возвращает InObjectClass->IsChildOf(Item)
```

<a id="sym-109398"></a>

## FObjectTreeGraphConfig::IsConnectable::__anon20b697310202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 87 · function

```
FObjectTreeGraphConfig::IsConnectable::__anon20b697310202(UClass* Item)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [InObjectClass]
88 Возвращает InObjectClass->IsChildOf(Item)
```

<a id="sym-109399"></a>

## FObjectTreeGraphConfig::IsConnectable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 98 · function

```
bool FObjectTreeGraphConfig::IsConnectable(FObjectProperty * InObjectProperty) const
```

AST · строки 98–116

```
100 Если (!ensure(InObjectProperty))
102   Возвращает false
105 Если (InObjectProperty->GetBoolMetaData(TEXT("ObjectTreeGraphHidden")))
107   Возвращает false
110 Если (!IsConnectable(InObjectProperty->PropertyClass))
112   Возвращает false
115 Возвращает true
```

<a id="sym-109400"></a>

## FObjectTreeGraphConfig::IsConnectable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 118 · function

```
bool FObjectTreeGraphConfig::IsConnectable(FArrayProperty * InArrayProperty) const
```

AST · строки 118–142

```
120 Если (!ensure(InArrayProperty))
122   Возвращает false
125 Если (InArrayProperty->GetBoolMetaData(TEXT("ObjectTreeGraphHidden")))
127   Возвращает false
130 Объявляет — FObjectProperty* InnerProperty = CastField<FObjectProperty>(InArrayProperty->Inner);
131 Если (!InnerProperty)
133   Возвращает false
136 Если (!IsConnectable(InnerProperty->PropertyClass))
138   Возвращает false
141 Возвращает true
```

<a id="sym-109401"></a>

## FObjectTreeGraphConfig::GetConnectableClasses

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 144 · function

```
void FObjectTreeGraphConfig::GetConnectableClasses(TArray<UClass * > & OutClasses,bool bPlaceableOnly)
```

AST · строки 144–169

```
146 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
148   Если (!IsConnectable(*ClassIt))
150     Переходит к следующей итерации — continue;
153   Если (bPlaceableOnly)
155     Если (ClassIt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Hidden))
157       Переходит к следующей итерации — continue;
160     Объявляет — const FObjectTreeGraphClassConfigs ClassConfig = GetObjectClassConfigs(*ClassIt);
161     Если (!ClassConfig.CanCreateNew())
163       Переходит к следующей итерации — continue;
167   Вызывает OutClasses.Add(*ClassIt)
```

<a id="sym-109402"></a>

## FObjectTreeGraphConfig::GetObjectClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 171 · function

```
FObjectTreeGraphClassConfigs FObjectTreeGraphConfig::GetObjectClassConfigs(const UClass * InObjectClass) const
```

AST · строки 171–187

```
173 Объявляет — TArray<const FObjectTreeGraphClassConfig*, TInlineAllocator<2>> ClassConfigs;
175 Цикл с условием — while (InObjectClass)
177   Объявляет — const FObjectTreeGraphClassConfig* ClassConfig = ObjectClassConfigs.Find(InObjectClass);
178   Если (ClassConfig)
180     Вызывает ClassConfigs.Add(ClassConfig)
183   Записывает в InObjectClass значение InObjectClass->GetSuperClass()
186 Возвращает FObjectTreeGraphClassConfigs(ClassConfigs)
```

<a id="sym-109403"></a>

## FObjectTreeGraphConfig::GetDisplayNameText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 189 · function

```
FText FObjectTreeGraphConfig::GetDisplayNameText(const UObject * InObject) const
```

AST · строки 189–217

```
191 Если (InObject)
193   Объявляет — FText DisplayNameText;
194   Объявляет — const FObjectTreeGraphClassConfigs ClassConfig = GetObjectClassConfigs(InObject->GetClass());
196   Объявляет — const IObjectTreeGraphObject* GraphObject = Cast<IObjectTreeGraphObject>(InObject);
197   Если (GraphObject && GraphObject->HasAnySupportFlags( GraphName, EObjectTreeGraphObjectSupportFlags::CustomTitle | EObjectTreeGraphObjectSupportFlags::CustomRename))
200     Вызывает GraphObject->GetGraphNodeName(GraphName, DisplayNameText)
203   Если (DisplayNameText.IsEmpty() && ClassConfig.NodeTitleUsesObjectName())
205     Записывает в DisplayNameText значение FText::FromString(InObject->GetName())
208   Если (!DisplayNameText.IsEmpty())
210     Вызывает FormatDisplayNameText(InObject, ClassConfig, DisplayNameText)
211     Возвращает DisplayNameText
214   Возвращает GetDisplayNameText(InObject->GetClass(), ClassConfig)
216 Возвращает FText::GetEmpty()
```

<a id="sym-109404"></a>

## FObjectTreeGraphConfig::GetDisplayNameText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 219 · function

```
FText FObjectTreeGraphConfig::GetDisplayNameText(const UClass * InClass) const
```

AST · строки 219–227

```
221 Если (InClass)
223   Объявляет — const FObjectTreeGraphClassConfigs ClassConfig = GetObjectClassConfigs(InClass);
224   Возвращает GetDisplayNameText(InClass, ClassConfig)
226 Возвращает FText::GetEmpty()
```

<a id="sym-109405"></a>

## FObjectTreeGraphConfig::GetDisplayNameText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 229 · function

```
FText FObjectTreeGraphConfig::GetDisplayNameText(const UClass * InClass,const FObjectTreeGraphClassConfigs & InClassConfig) const
```

AST · строки 229–241

```
231 Вызывает check(InClass)
233 Если (InClassConfig.OnGetObjectClassDisplayName().IsBound())
235   Возвращает InClassConfig.OnGetObjectClassDisplayName().Execute(InClass)
238 Объявляет — FText DisplayNameText = InClass->GetDisplayNameText();
239 Вызывает FormatDisplayNameText(InClass, InClassConfig, DisplayNameText)
240 Возвращает DisplayNameText
```

<a id="sym-109406"></a>

## FObjectTreeGraphConfig::FormatDisplayNameText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 243 · function

```
void FObjectTreeGraphConfig::FormatDisplayNameText(const UObject * InObject,const FObjectTreeGraphClassConfigs & InClassConfig,FText & InOutDisplayNameText) const
```

AST · строки 243–263

```
245 Объявляет — TArray<FString> StripSuffixes;
246 Вызывает InClassConfig.GetStripDisplayNameSuffixes(StripSuffixes)
247 Если (StripSuffixes.Num() > 0)
249   Объявляет — FString DisplayName = InOutDisplayNameText.ToString();
250   Перебор — for (const FString& StripSuffix : StripSuffixes)
252     Если (DisplayName.RemoveFromEnd(StripSuffix))
254       Вызывает DisplayName.TrimEndInline()
255       Выходит из ближайшего цикла или switch — break;
259   Записывает в InOutDisplayNameText значение FText::FromString(DisplayName)
262 Вызывает OnFormatObjectDisplayName.ExecuteIfBound(InObject, InOutDisplayNameText)
```

<a id="sym-109407"></a>

## FObjectTreeGraphConfig::GetSelfPinDirection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 265 · function

```
EEdGraphPinDirection FObjectTreeGraphConfig::GetSelfPinDirection(const UClass * InObjectClass) const
```

AST · строки 265–290

```
267 Объявляет — const FObjectTreeGraphClassConfigs ClassConfig = GetObjectClassConfigs(InObjectClass);
268 Объявляет — TOptional<EEdGraphPinDirection> PinDirectionOverride = ClassConfig.SelfPinDirectionOverride();
269 Если (PinDirectionOverride.IsSet())
271   Возвращает PinDirectionOverride.GetValue()
274 Цикл с условием — while (InObjectClass)
276   Объявляет — const FString& CustomDefaultDirection = InObjectClass->GetMetaData(TEXT("ObjectTreeGraphSelfPinDirection"));
277   Если (CustomDefaultDirection == TEXT("Input"))
279     Возвращает EGPD_Input
281   Иначе
281     Если (CustomDefaultDirection == TEXT("Output"))
283       Возвращает EGPD_Output
286   Записывает в InObjectClass значение InObjectClass->GetSuperClass()
289 Возвращает EGPD_Input
```

<a id="sym-109408"></a>

## FObjectTreeGraphConfig::GetPropertyPinDirection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphConfig.cpp, строка 292 · function

```
EEdGraphPinDirection FObjectTreeGraphConfig::GetPropertyPinDirection(const UClass * InObjectClass,const FName & InPropertyName) const
```

AST · строки 292–334

```
294 Объявляет — const FObjectTreeGraphClassConfigs ClassConfig = GetObjectClassConfigs(InObjectClass);
295 Объявляет — TOptional<EEdGraphPinDirection> PinDirectionOverride = ClassConfig.GetPropertyPinDirectionOverride(InPropertyName);
296 Если (PinDirectionOverride.IsSet())
298   Возвращает PinDirectionOverride.GetValue()
301 Объявляет — const FProperty* Property = InObjectClass->FindPropertyByName(InPropertyName);
302 Объявляет — const FString& CustomDirection = Property->GetMetaData(TEXT("ObjectTreeGraphPinDirection"));
303 Если (CustomDirection == TEXT("Input"))
305   Возвращает EGPD_Input
307 Иначе
307   Если (CustomDirection == TEXT("Output"))
309     Возвращает EGPD_Output
312 Объявляет — TOptional<EEdGraphPinDirection> DefaultPinDirectionOverride = ClassConfig.DefaultPropertyPinDirectionOverride();
313 Если (DefaultPinDirectionOverride.IsSet())
315   Возвращает DefaultPinDirectionOverride.GetValue()
318 Цикл с условием — while (InObjectClass)
320   Объявляет — const FString& CustomDefaultDirection = InObjectClass->GetMetaData(TEXT("ObjectTreeGraphDefaultPropertyPinDirection"));
321   Если (CustomDefaultDirection == TEXT("Input"))
323     Возвращает EGPD_Input
325   Иначе
325     Если (CustomDefaultDirection == TEXT("Output"))
327       Возвращает EGPD_Output
330   Записывает в InObjectClass значение InObjectClass->GetSuperClass()
333 Возвращает EGPD_Output
```

<a id="sym-109409"></a>

## UObjectTreeGraphNode::UObjectTreeGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 19 · function

```
UObjectTreeGraphNode::UObjectTreeGraphNode(const FObjectInitializer & ObjInit)
```

AST · строки 19–23

```
20 Инициализирует — : Super(ObjInit)
22 Записывает в bCanRenameNode значение true
```

<a id="sym-109410"></a>

## UObjectTreeGraphNode::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 25 · function

```
void UObjectTreeGraphNode::Initialize(UObject * InObject)
```

AST · строки 25–39

```
27 Вызывает ensure(InObject)
29 Записывает в WeakObject значение InObject
31 Объявляет — const FNodeContext NodeContext = GetNodeContext();
32 Объявляет — IObjectTreeGraphObject* GraphObject = Cast<IObjectTreeGraphObject>(InObject);
33 Если (GraphObject && GraphObject->HasAnySupportFlags(NodeContext.GraphConfig.GraphName, EObjectTreeGraphObjectSupportFlags::CommentText))
35   Записывает в NodeComment значение GraphObject->GetGraphNodeCommentText(NodeContext.GraphConfig.GraphName)
38 Вызывает OnInitialize()
```

<a id="sym-109411"></a>

## UObjectTreeGraphNode::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 41 · function

```
FText UObjectTreeGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 41–50

```
43 Объявляет — UObject* Object = WeakObject.Get();
44 Если (Object)
46   Объявляет — const FNodeContext NodeContext = GetNodeContext();
47   Возвращает NodeContext.GraphConfig.GetDisplayNameText(Object)
49 Возвращает FText::GetEmpty()
```

<a id="sym-109412"></a>

## UObjectTreeGraphNode::CreateVisualWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 52 · function

```
TSharedPtr<SGraphNode> UObjectTreeGraphNode::CreateVisualWidget()
```

AST · строки 52–55

```
54 Возвращает SNew(SObjectTreeGraphNode).GraphNode(this)
```

<a id="sym-109413"></a>

## UObjectTreeGraphNode::GetNodeTitleColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 57 · function

```
FLinearColor UObjectTreeGraphNode::GetNodeTitleColor() const
```

AST · строки 57–61

```
59 Объявляет — const FNodeContext NodeContext = GetNodeContext();
60 Возвращает NodeContext.ObjectClassConfigs.NodeTitleColor().Get(NodeContext.GraphConfig.DefaultGraphNodeTitleColor)
```

<a id="sym-109414"></a>

## UObjectTreeGraphNode::GetNodeTitleTextColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 64 · function

```
FLinearColor UObjectTreeGraphNode::GetNodeTitleTextColor() const
```

AST · строки 64–68

```
66 Объявляет — const FNodeContext NodeContext = GetNodeContext();
67 Возвращает NodeContext.ObjectClassConfigs.NodeTitleTextColor().Get(NodeContext.GraphConfig.DefaultGraphNodeTitleTextColor)
```

<a id="sym-109415"></a>

## UObjectTreeGraphNode::GetNodeBodyTintColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 71 · function

```
FLinearColor UObjectTreeGraphNode::GetNodeBodyTintColor() const
```

AST · строки 71–75

```
73 Объявляет — const FNodeContext NodeContext = GetNodeContext();
74 Возвращает NodeContext.ObjectClassConfigs.NodeBodyTintColor().Get(NodeContext.GraphConfig.DefaultGraphNodeBodyTintColor)
```

<a id="sym-109416"></a>

## UObjectTreeGraphNode::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 77 · function

```
FText UObjectTreeGraphNode::GetTooltipText() const
```

AST · строки 77–85

```
79 Объявляет — UObject* Object = WeakObject.Get();
80 Если (Object)
82   Возвращает Object->GetClass()->GetToolTipText()
84 Возвращает FText::GetEmpty()
```

<a id="sym-109417"></a>

## UObjectTreeGraphNode::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 87 · function

```
void UObjectTreeGraphNode::AllocateDefaultPins()
```

AST · строки 87–155

```
89 Объявляет — UObject* Object = WeakObject.Get();
90 Если (!ensure(Object))
92   Завершает вызов без значения
95 Объявляет — const FNodeContext NodeContext = GetNodeContext();
96 Объявляет — const FObjectTreeGraphConfig& OuterGraphConfig = NodeContext.GraphConfig;
97 Объявляет — const FObjectTreeGraphClassConfigs ObjectClassConfigs = NodeContext.ObjectClassConfigs;
99 Если (ObjectClassConfigs.HasSelfPin())
101   Объявляет — FEdGraphPinType SelfPinType;
102   Записывает в SelfPinType.PinCategory значение UObjectTreeGraphSchema::PC_Self
103   Объявляет — const FName& SelfPinName = ObjectClassConfigs.SelfPinName(OuterGraphConfig.DefaultSelfPinName);
104   Объявляет — UEdGraphPin* SelfPin = CreatePin(OuterGraphConfig.GetSelfPinDirection(NodeContext.ObjectClass), SelfPinType, SelfPinName);
105   Записывает в SelfPin->PinFriendlyName значение ObjectClassConfigs.SelfPinFriendlyName(OuterGraphConfig.DefaultSelfPinFriendlyName)
108 Цикл — for (TFieldIterator<FProperty> PropertyIt(NodeContext.ObjectClass); PropertyIt; ++PropertyIt)
110   Объявляет — const FName PropertyName = PropertyIt->GetFName();
112   Объявляет — const EEdGraphPinDirection PinDirection = OuterGraphConfig.GetPropertyPinDirection(NodeContext.ObjectClass, PropertyName);
114   Объявляет — FEdGraphPinType ChildPinType;
115   Записывает в ChildPinType.PinCategory значение UObjectTreeGraphSchema::PC_Property
117   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(*PropertyIt))
119     Если (!OuterGraphConfig.IsConnectable(ObjectProperty))
121       Переходит к следующей итерации — continue;
125     Записывает в ChildPinType.PinSubCategory значение UObjectTreeGraphSchema::PSC_ObjectProperty
126     Объявляет — UEdGraphPin* PropertyPin = CreatePin(PinDirection, ChildPinType, PropertyName);
128     Записывает в PropertyPin->PinFriendlyName значение FText::FromName(PropertyName)
129     Записывает в PropertyPin->PinToolTip значение ObjectProperty->PropertyClass->GetName()
131   Иначе
131     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(*PropertyIt))
133       Если (!OuterGraphConfig.IsConnectable(ArrayProperty))
135         Переходит к следующей итерации — continue;
139       Объявляет — FObjectProperty* InnerProperty = CastFieldChecked<FObjectProperty>(ArrayProperty->Inner);
141       Записывает в ChildPinType.PinSubCategory значение UObjectTreeGraphSchema::PSC_ArrayProperty
142       Записывает в ChildPinType.ContainerType значение EPinContainerType::Array
143       Объявляет — UEdGraphPin* ArrayPin = CreatePin(PinDirection, ChildPinType, PropertyName);
145       Записывает в ArrayPin->PinFriendlyName значение FText::FromName(PropertyName)
146       Записывает в ArrayPin->PinToolTip значение InnerProperty->PropertyClass->GetName()
147       Записывает в ArrayPin->bHidden значение true
150       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(Object));
151       Объявляет — const int32 ArrayNum = ArrayHelper.Num();
152       Вызывает CreateNewItemPins(ArrayPin, ArrayNum)
```

<a id="sym-109418"></a>

## UObjectTreeGraphNode::AutowireNewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 157 · function

```
void UObjectTreeGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 157–167

```
159 Объявляет — UEdGraphPin* SelfPin = GetSelfPin();
160 Если (FromPin && SelfPin)
162   Объявляет — const UObjectTreeGraphSchema* GraphSchema = CastChecked<UObjectTreeGraphSchema>(GetSchema());
163   Вызывает GraphSchema->TryCreateConnection(FromPin, SelfPin)
166 Вызывает Super::AutowireNewNode(FromPin)
```

<a id="sym-109419"></a>

## UObjectTreeGraphNode::PinConnectionListChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 169 · function

```
void UObjectTreeGraphNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 169–189

```
172 Если (Pin->bOrphanedPin && Pin->LinkedTo.IsEmpty())
174   Если (Pin->ParentPin)
176     Вызывает Pin->ParentPin->SubPins.Remove(Pin)
179   Вызывает RemovePin(Pin)
181   Объявляет — UEdGraph* OuterGraph = GetGraph();
182   Если (OuterGraph)
184     Вызывает OuterGraph->NotifyNodeChanged(this)
188 Вызывает Super::PinConnectionListChanged(Pin)
```

<a id="sym-109420"></a>

## UObjectTreeGraphNode::NodeConnectionListChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 191 · function

```
void UObjectTreeGraphNode::NodeConnectionListChanged()
```

Передаёт управление Super::NodeConnectionListChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает Super::NodeConnectionListChanged()
```

<a id="sym-109421"></a>

## UObjectTreeGraphNode::OnPinRemoved

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 196 · function

```
void UObjectTreeGraphNode::OnPinRemoved(UEdGraphPin * InRemovedPin)
```

AST · строки 196–206

```
198 Вызывает Super::OnPinRemoved(InRemovedPin)
200 Если (InRemovedPin && InRemovedPin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && InRemovedPin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayPropertyItem)
204   Вызывает RefreshArrayPropertyPinNames()
```

<a id="sym-109422"></a>

## UObjectTreeGraphNode::ReconstructNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 208 · function

```
void UObjectTreeGraphNode::ReconstructNode()
```

AST · строки 208–265

```
210 Вызывает Modify(false)
212 Вызывает ErrorMsg.Reset()
215 Объявляет — TMap<FName, UEdGraphPin*> OldPins;
216 Цикл — for (auto NodeIt = Pins.CreateIterator(); NodeIt; ++NodeIt)
218   Операция — UEdGraphPin* Pin(*NodeIt)
219   Вызывает OldPins.Add(Pin->PinName, Pin)
223 Вызывает Pins.Reset()
224 Вызывает AllocateDefaultPins()
227 Объявляет — TArray<UEdGraphPin*> ErrorPins;
228 Перебор — for (UEdGraphPin* NewPin : Pins)
230   Объявляет — UEdGraphPin* OldPin = nullptr;
231   Вызывает OldPins.RemoveAndCopyValue(NewPin->PinName, OldPin)
232   Если (OldPin)
234     Объявляет — const bool bOldMatchesNew = ( OldPin->Direction == NewPin->Direction && OldPin->PinType == NewPin->PinType);
237     Если (bOldMatchesNew)
239       Вызывает NewPin->MovePersistentDataFromOldPin(*OldPin)
241     Иначе
241       Если (OldPin->LinkedTo.Num() > 0)
243         Вызывает ErrorPins.Add(OldPin)
249 Перебор — for (TPair<FName, UEdGraphPin*> Pair : OldPins)
251   Если (Pair.Value->LinkedTo.Num() > 0)
253     Вызывает ErrorPins.Add(Pair.Value)
256 Перебор — for (UEdGraphPin* ErrorPin : ErrorPins)
258   Вызывает Pins.Add(ErrorPin)
259   Записывает в ErrorPin->bOrphanedPin значение true
262 Вызывает GetGraph()->NotifyNodeChanged(this)
264 Вызывает Super::ReconstructNode()
```

<a id="sym-109423"></a>

## UObjectTreeGraphNode::GetArrayProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 267 · function

```
void UObjectTreeGraphNode::GetArrayProperties(TArray<FArrayProperty * > & OutArrayProperties,EEdGraphPinDirection Direction) const
```

AST · строки 267–285

```
269 Объявляет — const FNodeContext NodeContext = GetNodeContext();
271 Перебор — for (UEdGraphPin* Pin : Pins)
273   Если (Pin->Direction == Direction && Pin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && Pin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayProperty && Pin->ParentPin == nullptr)
278     Объявляет — FProperty* Property = NodeContext.ObjectClass->FindPropertyByName(Pin->GetFName());
279     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
281       Вызывает OutArrayProperties.Add(ArrayProperty)
```

<a id="sym-109424"></a>

## UObjectTreeGraphNode::CreateNewItemPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 287 · function

```
void UObjectTreeGraphNode::CreateNewItemPins(FArrayProperty & InArrayProperty,int32 NumExtraPins)
```

AST · строки 287–297

```
289 Объявляет — UEdGraphPin** ParentArrayPinPtr = Pins.FindByPredicate([&InArrayProperty](UEdGraphPin* Item) { return Item->GetFName() == InArrayProperty.GetFName(); });
293 Если (ensure(ParentArrayPinPtr))
295   Вызывает CreateNewItemPins(*ParentArrayPinPtr, NumExtraPins)
```

<a id="sym-109425"></a>

## UObjectTreeGraphNode::CreateNewItemPins::__anon0d7454210102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 290 · function

```
UObjectTreeGraphNode::CreateNewItemPins::__anon0d7454210102(UEdGraphPin* Item)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [&InArrayProperty]
291 Возвращает Item->GetFName() == InArrayProperty.GetFName()
```

<a id="sym-109426"></a>

## UObjectTreeGraphNode::CreateNewItemPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 299 · function

```
void UObjectTreeGraphNode::CreateNewItemPins(UEdGraphPin * InParentArrayPin,int32 NumExtraPins)
```

AST · строки 299–353

```
301 Если (!ensure(InParentArrayPin && NumExtraPins >= 0))
303   Завершает вызов без значения
306 Если (NumExtraPins == 0)
308   Завершает вызов без значения
311 Объявляет — const FNodeContext NodeContext = GetNodeContext();
313 Объявляет — const FName PropertyName = InParentArrayPin->GetFName();
314 Объявляет — const int32 StartIndex = InParentArrayPin->SubPins.Num();
316 Объявляет — const int32 ParentPinIndex = Pins.Find(InParentArrayPin);
317 Вызывает ensure(ParentPinIndex >= 0)
319 Объявляет — FEdGraphPinType ChildPinType;
320 Записывает в ChildPinType.PinCategory значение UObjectTreeGraphSchema::PC_Property
321 Записывает в ChildPinType.PinSubCategory значение UObjectTreeGraphSchema::PSC_ArrayPropertyItem
323 Объявляет — const EEdGraphPinDirection PinDirection = NodeContext.GraphConfig.GetPropertyPinDirection(NodeContext.ObjectClass, PropertyName);
325 Вызывает InParentArrayPin->Modify()
327 Цикл — for (int32 Index = 0; Index < NumExtraPins; ++Index)
329   Объявляет — const int32 NewIndex = StartIndex + Index;
331   Объявляет — FName ChildPinName = PropertyName;
332   Вызывает ChildPinName.SetNumber(NewIndex)
333   Объявляет — UEdGraphPin* ChildPin = CreatePin(PinDirection, ChildPinType, ChildPinName);
334   Если (NewIndex == 0)
336     Записывает в ChildPin->PinFriendlyName значение FText::Format( LOCTEXT("ArrayPinFriendlyNameFmt", "{0} {1}"), FText::FromName(PropertyName), NewIndex)
339   Иначе
341     Записывает в ChildPin->PinFriendlyName значение FText::AsNumber(NewIndex)
344   Записывает в ChildPin->ParentPin значение InParentArrayPin
345   Вызывает InParentArrayPin->SubPins.Add(ChildPin)
349   Объявляет — const int32 ChildPinIndex = ParentPinIndex + InParentArrayPin->SubPins.Num();
350   Вызывает Pins.Pop(EAllowShrinking::No)
351   Вызывает Pins.Insert(ChildPin, ChildPinIndex)
```

<a id="sym-109427"></a>

## UObjectTreeGraphNode::InsertNewItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 355 · function

```
void UObjectTreeGraphNode::InsertNewItemPin(UEdGraphPin * InParentArrayPin,int32 Index)
```

AST · строки 355–405

```
357 Если (!ensure(InParentArrayPin))
359   Завершает вызов без значения
361 Если (!ensure(Index >= 0 && Index < InParentArrayPin->SubPins.Num()))
363   Завершает вызов без значения
366 Объявляет — const FNodeContext NodeContext = GetNodeContext();
368 Объявляет — const FName PropertyName = InParentArrayPin->GetFName();
369 Объявляет — const int32 ParentPinIndex = Pins.Find(InParentArrayPin);
370 Вызывает ensure(ParentPinIndex >= 0)
372 Объявляет — FEdGraphPinType ChildPinType;
373 Записывает в ChildPinType.PinCategory значение UObjectTreeGraphSchema::PC_Property
374 Записывает в ChildPinType.PinSubCategory значение UObjectTreeGraphSchema::PSC_ArrayPropertyItem
376 Объявляет — const EEdGraphPinDirection PinDirection = NodeContext.GraphConfig.GetPropertyPinDirection(NodeContext.ObjectClass, PropertyName);
378 Вызывает InParentArrayPin->Modify()
380 Объявляет — FName ChildPinName = PropertyName;
381 Вызывает ChildPinName.SetNumber(Index)
382 Объявляет — UEdGraphPin* ChildPin = CreatePin(PinDirection, ChildPinType, ChildPinName);
383 Если (Index == 0)
385   Записывает в ChildPin->PinFriendlyName значение FText::Format( LOCTEXT("ArrayPinFriendlyNameFmt", "{0} {1}"), FText::FromName(PropertyName), Index)
388 Иначе
390   Записывает в ChildPin->PinFriendlyName значение FText::AsNumber(Index)
393 Записывает в ChildPin->ParentPin значение InParentArrayPin
394 Вызывает InParentArrayPin->SubPins.Insert(ChildPin, Index)
398 Объявляет — const int32 ChildPinIndex = ParentPinIndex + Index + 1;
399 Вызывает Pins.Pop(EAllowShrinking::No)
400 Вызывает Pins.Insert(ChildPin, ChildPinIndex)
404 Вызывает RefreshArrayPropertyPinNames()
```

<a id="sym-109428"></a>

## UObjectTreeGraphNode::RemoveItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 407 · function

```
void UObjectTreeGraphNode::RemoveItemPin(UEdGraphPin * InItemPin)
```

AST · строки 407–427

```
409 Если (ensure(InItemPin && InItemPin->ParentPin && InItemPin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && InItemPin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayPropertyItem))
414   Вызывает InItemPin->ParentPin->Modify()
418   Объявляет — const int32 NumPinRemoved = Pins.Remove(InItemPin);
419   Вызывает ensure(NumPinRemoved == 1)
420   Объявляет — const int32 NumSubPinRemoved = InItemPin->ParentPin->SubPins.Remove(InItemPin);
421   Вызывает ensure(NumSubPinRemoved == 1)
423   Вызывает OnPinRemoved(InItemPin)
425   Вызывает InItemPin->MarkAsGarbage()
```

<a id="sym-109429"></a>

## UObjectTreeGraphNode::RefreshArrayPropertyPinNames

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 429 · function

```
void UObjectTreeGraphNode::RefreshArrayPropertyPinNames()
```

AST · строки 429–455

```
431 Перебор — for (UEdGraphPin* Pin : Pins)
433   Если (Pin && Pin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && Pin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayProperty)
437     Объявляет — const FName PropertyName = Pin->GetFName();
438     Цикл — for (int32 PinIndex = 0; PinIndex < Pin->SubPins.Num(); ++PinIndex)
440       Объявляет — UEdGraphPin* ChildPin = Pin->SubPins[PinIndex];
441       Вызывает ChildPin->PinName.SetNumber(PinIndex)
443       Если (PinIndex == 0)
445         Записывает в ChildPin->PinFriendlyName значение FText::Format( LOCTEXT("ArrayPinFriendlyNameFmt", "{0} {1}"), FText::FromName(PropertyName), PinIndex)
448       Иначе
450         Записывает в ChildPin->PinFriendlyName значение FText::AsNumber(PinIndex)
```

<a id="sym-109430"></a>

## UObjectTreeGraphNode::GetAllConnectableProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 457 · function

```
void UObjectTreeGraphNode::GetAllConnectableProperties(TArray<FProperty * > & OutProperties) const
```

AST · строки 457–479

```
459 Объявляет — UObject* Object = WeakObject.Get();
460 Если (!ensure(Object))
462   Завершает вызов без значения
465 Объявляет — UClass* ObjectClass = Object->GetClass();
466 Перебор — for (UEdGraphPin* Pin : Pins)
468   Если (Pin && Pin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && (Pin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ObjectProperty || Pin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayProperty))
472     Объявляет — FProperty* Property = ObjectClass->FindPropertyByName(Pin->GetFName());
473     Если (ensure(Property))
475       Вызывает OutProperties.Add(Property)
```

<a id="sym-109431"></a>

## UObjectTreeGraphNode::GetSelfPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 481 · function

```
UEdGraphPin * UObjectTreeGraphNode::GetSelfPin() const
```

AST · строки 481–490

```
483 Объявляет — UEdGraphPin* const* SelfPinPtr = Pins.FindByPredicate( [](UEdGraphPin* Item) { return Item->PinType.PinCategory == UObjectTreeGraphSchema::PC_Self; });
485 Если (SelfPinPtr)
487   Возвращает *SelfPinPtr
489 Возвращает nullptr
```

<a id="sym-109432"></a>

## UObjectTreeGraphNode::GetSelfPin::__anon0d7454210202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 484 · function

```
UObjectTreeGraphNode::GetSelfPin::__anon0d7454210202(UEdGraphPin* Item)
```

Лямбда AST · строки 484–484

```
484 Захват лямбды — []
484 Возвращает Item->PinType.PinCategory == UObjectTreeGraphSchema::PC_Self
```

<a id="sym-109433"></a>

## UObjectTreeGraphNode::OverrideSelfPinDirection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 492 · function

```
void UObjectTreeGraphNode::OverrideSelfPinDirection(EEdGraphPinDirection Direction)
```

AST · строки 492–504

```
494 Вызывает Modify()
496 Записывает в bOverrideSelfPinDirection значение true
497 Записывает в SelfPinDirectionOverride значение Direction
499 Если (UEdGraphPin* SelfPin = GetSelfPin())
501   Записывает в SelfPin->Direction значение Direction
502   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-109434"></a>

## UObjectTreeGraphNode::GetPinForProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 506 · function

```
UEdGraphPin * UObjectTreeGraphNode::GetPinForProperty(FObjectProperty * InProperty) const
```

AST · строки 506–520

```
508 Объявляет — UEdGraphPin* const* FoundItem = Pins.FindByPredicate( [InProperty](UEdGraphPin* Item) { return Item->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && Item->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ObjectProperty && Item->GetFName() == InProperty->GetFName(); });
515 Если (FoundItem)
517   Возвращает *FoundItem
519 Возвращает nullptr
```

<a id="sym-109435"></a>

## UObjectTreeGraphNode::GetPinForProperty::__anon0d7454210302

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 510 · function

```
UObjectTreeGraphNode::GetPinForProperty::__anon0d7454210302(UEdGraphPin* Item)
```

Лямбда AST · строки 510–514

```
509 Захват лямбды — [InProperty]
511 Возвращает Item->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && Item->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ObjectProperty && Item->GetFName() == InProperty->GetFName()
```

<a id="sym-109436"></a>

## UObjectTreeGraphNode::GetPinForProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 522 · function

```
UEdGraphPin * UObjectTreeGraphNode::GetPinForProperty(FArrayProperty * InProperty) const
```

AST · строки 522–536

```
524 Объявляет — UEdGraphPin* const* FoundItem = Pins.FindByPredicate( [InProperty](UEdGraphPin* Item) { return Item->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && Item->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayProperty && Item->GetFName() == InProperty->GetFName(); });
531 Если (FoundItem)
533   Возвращает *FoundItem
535 Возвращает nullptr
```

<a id="sym-109437"></a>

## UObjectTreeGraphNode::GetPinForProperty::__anon0d7454210402

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 526 · function

```
UObjectTreeGraphNode::GetPinForProperty::__anon0d7454210402(UEdGraphPin* Item)
```

Лямбда AST · строки 526–530

```
525 Захват лямбды — [InProperty]
527 Возвращает Item->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && Item->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayProperty && Item->GetFName() == InProperty->GetFName()
```

<a id="sym-109438"></a>

## UObjectTreeGraphNode::GetPinForProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 538 · function

```
UEdGraphPin * UObjectTreeGraphNode::GetPinForProperty(FArrayProperty * InProperty,int32 Index) const
```

AST · строки 538–546

```
540 Объявляет — UEdGraphPin* ArrayPin = GetPinForProperty(InProperty);
541 Если (ArrayPin && ensure(ArrayPin->SubPins.IsValidIndex(Index)))
543   Возвращает ArrayPin->SubPins[Index]
545 Возвращает nullptr
```

<a id="sym-109439"></a>

## UObjectTreeGraphNode::GetPropertyForPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 548 · function

```
FProperty * UObjectTreeGraphNode::GetPropertyForPin(const UEdGraphPin * InPin) const
```

AST · строки 548–578

```
550 Объявляет — UObject* Object = WeakObject.Get();
551 Если (!ensure(Object))
553   Возвращает nullptr
555 Если (InPin->PinType.PinCategory != UObjectTreeGraphSchema::PC_Property)
557   Возвращает nullptr
560 Объявляет — UClass* ObjectClass = Object->GetClass();
562 Если (InPin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ObjectProperty)
564   Возвращает ObjectClass->FindPropertyByName(InPin->GetFName())
566 Иначе
566   Если (InPin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayProperty)
568     Возвращает ObjectClass->FindPropertyByName(InPin->GetFName())
570   Иначе
570     Если (InPin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayPropertyItem)
572       Объявляет — UEdGraphPin* ParentArrayPin = InPin->ParentPin;
573       Вызывает check(ParentArrayPin)
574       Возвращает ObjectClass->FindPropertyByName(ParentArrayPin->GetFName())
577 Возвращает nullptr
```

<a id="sym-109440"></a>

## UObjectTreeGraphNode::GetConnectedObjectClassForPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 580 · function

```
UClass * UObjectTreeGraphNode::GetConnectedObjectClassForPin(const UEdGraphPin * InPin) const
```

AST · строки 580–615

```
582 Объявляет — UObject* Object = WeakObject.Get();
583 Если (!ensure(Object))
585   Возвращает nullptr
587 Если (InPin->PinType.PinCategory != UObjectTreeGraphSchema::PC_Property)
589   Возвращает nullptr
592 Объявляет — UClass* ObjectClass = Object->GetClass();
594 Если (InPin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ObjectProperty)
596   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(ObjectClass->FindPropertyByName(InPin->GetFName()));
597   Возвращает ObjectProperty->PropertyClass
599 Иначе
599   Если (InPin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayProperty)
601     Объявляет — FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(ObjectClass->FindPropertyByName(InPin->GetFName()));
602     Объявляет — FObjectProperty* InnerProperty = CastFieldChecked<FObjectProperty>(ArrayProperty->Inner);
603     Возвращает InnerProperty->PropertyClass
605   Иначе
605     Если (InPin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayPropertyItem)
607       Объявляет — UEdGraphPin* ParentArrayPin = InPin->ParentPin;
608       Вызывает check(ParentArrayPin)
609       Объявляет — FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(ObjectClass->FindPropertyByName(ParentArrayPin->GetFName()));
610       Объявляет — FObjectProperty* InnerProperty = CastFieldChecked<FObjectProperty>(ArrayProperty->Inner);
611       Возвращает InnerProperty->PropertyClass
614 Возвращает nullptr
```

<a id="sym-109441"></a>

## UObjectTreeGraphNode::GetIndexOfArrayPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 617 · function

```
int32 UObjectTreeGraphNode::GetIndexOfArrayPin(const UEdGraphPin * InPin) const
```

AST · строки 617–629

```
619 Если (!ensure(InPin && InPin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && InPin->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayPropertyItem))
623   Возвращает INDEX_NONE
626 Объявляет — UEdGraphPin* ParentArrayPin = InPin->ParentPin;
627 Вызывает check(ParentArrayPin)
628 Возвращает ParentArrayPin->SubPins.Find(const_cast<UEdGraphPin*>(InPin))
```

<a id="sym-109442"></a>

## UObjectTreeGraphNode::PostPlacedNewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 631 · function

```
void UObjectTreeGraphNode::PostPlacedNewNode()
```

AST · строки 631–641

```
633 Вызывает Super::PostPlacedNewNode()
635 Объявляет — IObjectTreeGraphObject* GraphObject = Cast<IObjectTreeGraphObject>(GetObject());
636 Если (GraphObject)
638   Объявляет — const FNodeContext NodeContext = GetNodeContext();
639   Вызывает GraphObject->GetGraphNodePosition(NodeContext.GraphConfig.GraphName, NodePosX, NodePosY)
```

<a id="sym-109443"></a>

## UObjectTreeGraphNode::GetNodeContextMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 643 · function

```
void UObjectTreeGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 643–703

```
645 Объявляет — FToolMenuInsert MenuPosition = FToolMenuInsert(NAME_None, EToolMenuInsertType::First);
647 Объявляет — const FGraphEditorCommandsImpl& GraphEditorCommands = FGraphEditorCommands::Get();
648 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
652 Объявляет — FToolMenuSection& NodeSection = Menu->AddSection( "ObjectTreeGraphNodeActions", LOCTEXT("NodeActionsMenuHeader", "Node Actions"), MenuPosition);
655 Вызывает NodeSection.AddMenuEntry(GraphEditorCommands.BreakNodeLinks)
660 Объявляет — FToolMenuSection& Section = Menu->AddSection( "ObjectTreeGraphNodeGenericActions", LOCTEXT("GenericActionsMenuHeader", "General"));
663 Вызывает Section.AddMenuEntry(GenericCommands.Delete)
664 Вызывает Section.AddMenuEntry(GenericCommands.Cut)
665 Вызывает Section.AddMenuEntry(GenericCommands.Copy)
666 Вызывает Section.AddMenuEntry(GenericCommands.Duplicate)
671 Объявляет — FToolMenuSection& Section = Menu->AddSection( "ObjectTreeGraphOrganizationActions", LOCTEXT("OrganizationActionsMenuHeader", "Organization"));
674 Вызывает Section.AddSubMenu( "Alignment", LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewToolMenuDelegate::CreateLambda([&GraphEditorCommands](UToolMenu* InMenu) { FToolMenuSection& SubMenuSection = InMenu->AddSection( "ObjectTreeGraphAlignmentActions", LOCTEXT("AlignmentHeader", "Alignment")); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesTop); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesMiddle); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesBottom); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesLeft); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesCenter); SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesRight); SubMenuSection.AddMenuEntry(GraphEditorCommands.StraightenConnections); }))
691 Вызывает Section.AddSubMenu( "Distribution", LOCTEXT("DistributionHeader", "Distribution"), FText(), FNewToolMenuDelegate::CreateLambda([&GraphEditorCommands](UToolMenu* InMenu) { FToolMenuSection& SubMenuSection = InMenu->AddSection( "ObjectTreeGraphDistributionActions", LOCTEXT("DistributionHeader", "Distribution")); SubMenuSection.AddMenuEntry(GraphEditorCommands.DistributeNodesHorizontally); SubMenuSection.AddMenuEntry(GraphEditorCommands.DistributeNodesVertically); }))
```

<a id="sym-109444"></a>

## UObjectTreeGraphNode::GetNodeContextMenuActions::__anon0d7454210502

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 679 · function

```
UObjectTreeGraphNode::GetNodeContextMenuActions::__anon0d7454210502(UToolMenu* InMenu)
```

Лямбда AST · строки 679–689

```
678 Захват лямбды — [&GraphEditorCommands]
680 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection( "ObjectTreeGraphAlignmentActions", LOCTEXT("AlignmentHeader", "Alignment"));
682 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesTop)
683 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesMiddle)
684 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesBottom)
685 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesLeft)
686 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesCenter)
687 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.AlignNodesRight)
688 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.StraightenConnections)
```

<a id="sym-109445"></a>

## UObjectTreeGraphNode::GetNodeContextMenuActions::__anon0d7454210602

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 696 · function

```
UObjectTreeGraphNode::GetNodeContextMenuActions::__anon0d7454210602(UToolMenu* InMenu)
```

Лямбда AST · строки 696–701

```
695 Захват лямбды — [&GraphEditorCommands]
697 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection( "ObjectTreeGraphDistributionActions", LOCTEXT("DistributionHeader", "Distribution"));
699 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.DistributeNodesHorizontally)
700 Вызывает SubMenuSection.AddMenuEntry(GraphEditorCommands.DistributeNodesVertically)
```

<a id="sym-109446"></a>

## UObjectTreeGraphNode::GetCanRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 705 · function

```
bool UObjectTreeGraphNode::GetCanRenameNode() const
```

AST · строки 705–711

```
707 Объявляет — UObject* Object = WeakObject.Get();
708 Объявляет — const FNodeContext NodeContext = GetNodeContext();
709 Объявляет — IObjectTreeGraphObject* GraphObject = Cast<IObjectTreeGraphObject>(Object);
710 Возвращает GraphObject && GraphObject->HasAnySupportFlags(NodeContext.GraphConfig.GraphName, EObjectTreeGraphObjectSupportFlags::CustomRename)
```

<a id="sym-109447"></a>

## UObjectTreeGraphNode::OnRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 713 · function

```
void UObjectTreeGraphNode::OnRenameNode(const FString & NewName)
```

AST · строки 713–725

```
715 Вызывает Super::OnRenameNode(NewName)
717 Объявляет — UObject* Object = WeakObject.Get();
718 Если (IObjectTreeGraphObject* GraphObject = Cast<IObjectTreeGraphObject>(Object))
720   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameNode", "Rename Node"));
722   Объявляет — const FNodeContext NodeContext = GetNodeContext();
723   Вызывает GraphObject->OnRenameGraphNode(NodeContext.GraphConfig.GraphName, NewName)
```

<a id="sym-109448"></a>

## UObjectTreeGraphNode::CanDuplicateNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 727 · function

```
bool UObjectTreeGraphNode::CanDuplicateNode() const
```

AST · строки 727–736

```
729 Объявляет — const FObjectTreeGraphClassConfigs ObjectClassConfigs = GetObjectClassConfigs();
730 Если (!ObjectClassConfigs.CanCreateNew())
732   Возвращает false
735 Возвращает Super::CanUserDeleteNode()
```

<a id="sym-109449"></a>

## UObjectTreeGraphNode::CanUserDeleteNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 738 · function

```
bool UObjectTreeGraphNode::CanUserDeleteNode() const
```

AST · строки 738–747

```
740 Объявляет — const FObjectTreeGraphClassConfigs ObjectClassConfigs = GetObjectClassConfigs();
741 Если (!ObjectClassConfigs.CanDelete())
743   Возвращает false
746 Возвращает Super::CanUserDeleteNode()
```

<a id="sym-109450"></a>

## UObjectTreeGraphNode::SupportsCommentBubble

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 749 · function

```
bool UObjectTreeGraphNode::SupportsCommentBubble() const
```

AST · строки 749–755

```
751 Объявляет — UObject* Object = WeakObject.Get();
752 Объявляет — const FNodeContext NodeContext = GetNodeContext();
753 Объявляет — IObjectTreeGraphObject* GraphObject = Cast<IObjectTreeGraphObject>(Object);
754 Возвращает GraphObject && GraphObject->HasAnySupportFlags(NodeContext.GraphConfig.GraphName, EObjectTreeGraphObjectSupportFlags::CommentText)
```

<a id="sym-109451"></a>

## UObjectTreeGraphNode::OnUpdateCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 757 · function

```
void UObjectTreeGraphNode::OnUpdateCommentText(const FString & NewComment)
```

AST · строки 757–770

```
759 Вызывает Super::OnUpdateCommentText(NewComment)
761 Объявляет — UObject* Object = WeakObject.Get();
762 Объявляет — IObjectTreeGraphObject* GraphObject = Cast<IObjectTreeGraphObject>(Object);
763 Если (GraphObject)
765   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateNodeComment", "Update Node Comment"));
767   Объявляет — const FNodeContext NodeContext = GetNodeContext();
768   Вызывает GraphObject->OnUpdateGraphNodeCommentText(NodeContext.GraphConfig.GraphName, NewComment)
```

<a id="sym-109452"></a>

## UObjectTreeGraphNode::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 772 · function

```
void UObjectTreeGraphNode::OnGraphNodeMoved(bool bMarkDirty)
```

AST · строки 772–781

```
774 Объявляет — UObject* Object = WeakObject.Get();
775 Объявляет — IObjectTreeGraphObject* GraphObject = Cast<IObjectTreeGraphObject>(Object);
776 Если (GraphObject)
778   Объявляет — const FNodeContext NodeContext = GetNodeContext();
779   Вызывает GraphObject->OnGraphNodeMoved(NodeContext.GraphConfig.GraphName, NodePosX, NodePosY, bMarkDirty)
```

<a id="sym-109453"></a>

## UObjectTreeGraphNode::GetNodeContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 783 · function

```
UObjectTreeGraphNode::FNodeContext UObjectTreeGraphNode::GetNodeContext() const
```

AST · строки 783–800

```
785 Объявляет — UObjectTreeGraph* OuterGraph = CastChecked<UObjectTreeGraph>(GetGraph());
786 Объявляет — const FObjectTreeGraphConfig& OuterGraphConfig = OuterGraph->GetConfig();
788 Если (UObject* Object = WeakObject.Get())
790   Объявляет — UClass* ObjectClass = Object->GetClass();
791   Объявляет — const FObjectTreeGraphClassConfigs ObjectClassConfigs = OuterGraphConfig.GetObjectClassConfigs(ObjectClass);
793   Возвращает FNodeContext{ ObjectClass, OuterGraph, OuterGraphConfig, ObjectClassConfigs }
795 Иначе
797   Объявляет — const FObjectTreeGraphClassConfigs ObjectClassConfigs = OuterGraphConfig.GetObjectClassConfigs(nullptr);
798   Возвращает FNodeContext{ nullptr, OuterGraph, OuterGraphConfig, ObjectClassConfigs }
```

<a id="sym-109454"></a>

## UObjectTreeGraphNode::GetObjectClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphNode.cpp, строка 802 · function

```
const FObjectTreeGraphClassConfigs UObjectTreeGraphNode::GetObjectClassConfigs() const
```

AST · строки 802–805

```
804 Возвращает GetNodeContext().ObjectClassConfigs
```

<a id="sym-109455"></a>

## UE::ObjectTreeGraph::FPackageReferenceCollector::FPackageReferenceCollector

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 39 · function

```
UE::ObjectTreeGraph::FPackageReferenceCollector::FPackageReferenceCollector(UObject * InRootObject,TArray<UObject * > & InOutReferencedObjects)
```

AST · строки 39–51

```
40 Инициализирует — : FArchiveUObject() , RootObject(InRootObject) , PackageScope(InRootObject->GetOutermost()) , ReferencedObjects(InOutReferencedObjects)
45 Вызывает SetIsPersistent(true)
46 Вызывает SetIsSaving(true)
47 Вызывает SetFilterEditorOnly(false)
49 Записывает в ArIsObjectReferenceCollector значение true
50 Записывает в ArShouldSkipBulkData значение true
```

<a id="sym-109456"></a>

## UE::ObjectTreeGraph::FPackageReferenceCollector::StopAtObjectClasses

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 53 · function

```
void UE::ObjectTreeGraph::FPackageReferenceCollector::StopAtObjectClasses(TArray<UClass * > InStopAtClasses)
```

AST · строки 53–56

```
55 Записывает в StopAtClasses значение TSet<UClass*>(InStopAtClasses)
```

<a id="sym-109457"></a>

## UE::ObjectTreeGraph::FPackageReferenceCollector::CollectReferences

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 58 · function

```
void UE::ObjectTreeGraph::FPackageReferenceCollector::CollectReferences()
```

AST · строки 58–70

```
60 Вызывает ObjectsToVisit.Reset()
61 Вызывает VisitedObjects.Reset()
63 Вызывает ObjectsToVisit.Add(RootObject)
64 Цикл с условием — while (ObjectsToVisit.Num() > 0)
66   Объявляет — UObject* CurObj = ObjectsToVisit.Pop(EAllowShrinking::No);
67   Вызывает VisitedObjects.Add(CurObj)
68   Вызывает CurObj->Serialize(*this)
```

<a id="sym-109458"></a>

## UE::ObjectTreeGraph::FPackageReferenceCollector::ShouldStopAt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 74 · function

```
bool UE::ObjectTreeGraph::FPackageReferenceCollector::ShouldStopAt(UObject * Obj)
```

AST · строки 74–85

```
76 Объявляет — UClass* ObjClass = Obj->GetClass();
77 Перебор — for (UClass* StopAtClass : StopAtClasses)
79   Если (ObjClass->IsChildOf(StopAtClass))
81     Возвращает true
84 Возвращает false
```

<a id="sym-109459"></a>

## UE::ObjectTreeGraph::FPackageReferenceCollector::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 87 · function

```
FArchive & UE::ObjectTreeGraph::FPackageReferenceCollector::operator <<(UObject * & ObjRef)
```

Границы Ctags · строки 87–98

```
89 Если (ObjRef != nullptr && ObjRef->IsIn(PackageScope) && !ShouldStopAt(ObjRef))
91   Если (!VisitedObjects.Contains(ObjRef))
93     Вызывает ReferencedObjects.Add(ObjRef)
94     Вызывает ObjectsToVisit.Add(ObjRef)
97 Возвращает *this
```

<a id="sym-109460"></a>

## UE::ObjectTreeGraph::FObjectTextFactory::FObjectTextFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 115 · function

```
UE::ObjectTreeGraph::FObjectTextFactory::FObjectTextFactory()
```

AST · строки 115–118

```
116 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
117 Пустое тело функции.
```

<a id="sym-109461"></a>

## UE::ObjectTreeGraph::FObjectTextFactory::CanCreateClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 121 · function

```
bool UE::ObjectTreeGraph::FObjectTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–124

```
123 Возвращает true
```

<a id="sym-109462"></a>

## UE::ObjectTreeGraph::FObjectTextFactory::ProcessConstructedObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 126 · function

```
void UE::ObjectTreeGraph::FObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 126–130

```
128 Вызывает check(NewObject)
129 Вызывает CreatedObjects.Add(NewObject)
```

<a id="sym-109463"></a>

## UObjectTreeGraphSchema::UObjectTreeGraphSchema

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 137 · function

```
UObjectTreeGraphSchema::UObjectTreeGraphSchema(const FObjectInitializer & ObjInit)
```

AST · строки 137–140

```
138 Инициализирует — : Super(ObjInit)
139 Пустое тело функции.
```

<a id="sym-109464"></a>

## UObjectTreeGraphSchema::RebuildGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 142 · function

```
void UObjectTreeGraphSchema::RebuildGraph(UObjectTreeGraph * InGraph) const
```

AST · строки 142–147

```
144 Вызывает RemoveAllNodes(InGraph)
145 Вызывает CreateAllNodes(InGraph)
146 Вызывает InGraph->NotifyGraphChanged()
```

<a id="sym-109465"></a>

## UObjectTreeGraphSchema::RemoveAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 149 · function

```
void UObjectTreeGraphSchema::RemoveAllNodes(UObjectTreeGraph * InGraph) const
```

AST · строки 149–156

```
151 Объявляет — TArray<UEdGraphNode*> NodesToRemove(InGraph->Nodes);
152 Перебор — for (UEdGraphNode* NodeToRemove : NodesToRemove)
154   Вызывает InGraph->RemoveNode(NodeToRemove)
```

<a id="sym-109466"></a>

## UObjectTreeGraphSchema::CollectAllObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 158 · function

```
void UObjectTreeGraphSchema::CollectAllObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects) const
```

AST · строки 158–169

```
164 Объявляет — const bool bHasRootInterface = CollectAllConnectableObjectsFromRootInterface(InGraph, OutAllObjects, true);
165 Если (!bHasRootInterface)
167   Вызывает CollectAllReferencedObjects(InGraph, OutAllObjects)
```

<a id="sym-109467"></a>

## UObjectTreeGraphSchema::CollectAllReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 171 · function

```
void UObjectTreeGraphSchema::CollectAllReferencedObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects)
```

AST · строки 171–189

```
173 Объявляет — using namespace UE::ObjectTreeGraph;
175 Объявляет — UObject* RootObject = InGraph->GetRootObject();
176 Если (!RootObject)
178   Завершает вызов без значения
182 Вызывает OutAllObjects.Add(RootObject)
185 Объявляет — TArray<UObject*> ReferencedObjects;
186 Объявляет — FPackageReferenceCollector Collector(RootObject, ReferencedObjects);
187 Вызывает Collector.CollectReferences()
188 Вызывает OutAllObjects.Append(ReferencedObjects)
```

<a id="sym-109468"></a>

## UObjectTreeGraphSchema::CollectAllConnectableObjectsFromRootInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 191 · function

```
bool UObjectTreeGraphSchema::CollectAllConnectableObjectsFromRootInterface(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects,bool bAllowNoRootInterface)
```

AST · строки 191–214

```
193 Объявляет — UObject* RootObject = InGraph->GetRootObject();
194 Если (!RootObject)
196   Возвращает true
200 Вызывает OutAllObjects.Add(RootObject)
203 Объявляет — IObjectTreeGraphRootObject* RootObjectInterface = Cast<IObjectTreeGraphRootObject>(RootObject);
204 Вызывает ensureMsgf(RootObjectInterface || bAllowNoRootInterface, TEXT("Root object '%s' was expected to implement IObjectTreeGraphRootObject, but doesn't."), *GetNameSafe(RootObject))
207 Если (RootObjectInterface)
209   Объявляет — const FObjectTreeGraphConfig& GraphConfig = InGraph->GetConfig();
210   Вызывает RootObjectInterface->GetConnectableObjects(GraphConfig.GraphName, OutAllObjects)
211   Возвращает true
213 Возвращает false
```

<a id="sym-109469"></a>

## UObjectTreeGraphSchema::CreateAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 216 · function

```
void UObjectTreeGraphSchema::CreateAllNodes(UObjectTreeGraph * InGraph) const
```

AST · строки 216–256

```
219 Объявляет — TSet<UObject*> AllObjects;
220 Вызывает CollectAllObjects(InGraph, AllObjects)
223 Объявляет — FCreatedNodes CreatedNodes;
224 Перебор — for (UObject* Object : AllObjects)
226   Если (UEdGraphNode* GraphNode = CreateObjectNode(InGraph, Object))
228     Вызывает CreatedNodes.CreatedNodes.Add(Object, GraphNode)
233 Записывает в InGraph->RootObjectNode значение nullptr
234 Если (!AllObjects.IsEmpty())
236   Объявляет — UObject* RootObject = InGraph->GetRootObject();
237   Объявляет — UEdGraphNode* CreatedRootObjectNode = CreatedNodes.CreatedNodes.FindRef(RootObject);
238   Если (ensureMsgf(CreatedRootObjectNode, TEXT("Can't find root object '%s' in the list of created graph nodes!"), *GetNameSafe(RootObject)))
242     Записывает в InGraph->RootObjectNode значение CastChecked<UObjectTreeGraphNode>(CreatedRootObjectNode)
247 Перебор — for (TPair<UObject*, UEdGraphNode*> Pair : CreatedNodes.CreatedNodes)
249   Если (UObjectTreeGraphNode* Node = Cast<UObjectTreeGraphNode>(Pair.Value))
251     Вызывает CreateConnections(Node, CreatedNodes)
255 Вызывает OnCreateAllNodes(InGraph, CreatedNodes)
```

<a id="sym-109470"></a>

## UObjectTreeGraphSchema::CreateConnections

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 258 · function

```
void UObjectTreeGraphSchema::CreateConnections(UObjectTreeGraphNode * InGraphNode,const FCreatedNodes & InCreatedNodes) const
```

AST · строки 258–331

```
260 Объявляет — UObject* Object = InGraphNode->GetObject();
261 Объявляет — UClass* ObjectClass = Object->GetClass();
263 Объявляет — TArray<FProperty*> ConnectableProperties;
264 Вызывает InGraphNode->GetAllConnectableProperties(ConnectableProperties)
266 Перебор — for (FProperty* ConnectableProperty : ConnectableProperties)
268   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ConnectableProperty))
272     Объявляет — UEdGraphPin* Pin = InGraphNode->GetPinForProperty(ObjectProperty);
273     Если (!ensure(Pin))
275       Переходит к следующей итерации — continue;
278     Объявляет — TObjectPtr<UObject> OutConnectedObject;
279     Вызывает ObjectProperty->GetValue_InContainer(Object, &OutConnectedObject)
280     Если (!OutConnectedObject)
282       Переходит к следующей итерации — continue;
285     Объявляет — UObjectTreeGraphNode* ConnectedNode = Cast<UObjectTreeGraphNode>(InCreatedNodes.CreatedNodes.FindRef(OutConnectedObject));
286     Если (ensure(ConnectedNode))
288       Если (Pin->Direction == EGPD_Input)
290         Вызывает ConnectedNode->OverrideSelfPinDirection(EGPD_Output)
292       Объявляет — UEdGraphPin* ConnectedPin = ConnectedNode->GetSelfPin();
293       Вызывает Pin->MakeLinkTo(ConnectedPin)
296   Иначе
296     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ConnectableProperty))
300       Объявляет — FObjectProperty* InnerProperty = CastFieldChecked<FObjectProperty>(ArrayProperty->Inner);
301       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(Object));
303       Объявляет — const int32 ArrayNum = ArrayHelper.Num();
304       Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
306         Объявляет — UEdGraphPin* Pin = InGraphNode->GetPinForProperty(ArrayProperty, Index);
307         Если (!ensure(Pin))
309           Переходит к следующей итерации — continue;
312         Объявляет — UObject* ConnectedObject = InnerProperty->GetObjectPropertyValue(ArrayHelper.GetRawPtr(Index));
313         Если (!ConnectedObject)
315           Переходит к следующей итерации — continue;
318         Объявляет — UObjectTreeGraphNode* ConnectedNode = Cast<UObjectTreeGraphNode>(InCreatedNodes.CreatedNodes.FindRef(ConnectedObject));
319         Если (ensure(ConnectedNode))
321           Если (Pin->Direction == EGPD_Input)
323             Вызывает ConnectedNode->OverrideSelfPinDirection(EGPD_Output)
325           Объявляет — UEdGraphPin* ConnectedPin = ConnectedNode->GetSelfPin();
326           Вызывает Pin->MakeLinkTo(ConnectedPin)
```

<a id="sym-109471"></a>

## UObjectTreeGraphSchema::OnCreateAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 333 · function

```
void UObjectTreeGraphSchema::OnCreateAllNodes(UObjectTreeGraph * InGraph,const FCreatedNodes & InCreatedNodes) const
```

AST · строки 333–335

```
334 Пустое тело функции.
```

<a id="sym-109472"></a>

## UObjectTreeGraphSchema::CreateObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 337 · function

```
UEdGraphNode * UObjectTreeGraphSchema::CreateObjectNode(UObjectTreeGraph * InGraph,UObject * InObject) const
```

AST · строки 337–354

```
339 Если (!InObject)
341   Возвращает nullptr
344 Если (UObjectTreeGraphComment* Comment = Cast<UObjectTreeGraphComment>(InObject))
346   Возвращает CreateCommentNode(InGraph, Comment)
348 Иначе
348   Если (InGraph->GetConfig().IsConnectable(InObject->GetClass()))
350     Возвращает OnCreateObjectNode(InGraph, InObject)
353 Возвращает nullptr
```

<a id="sym-109473"></a>

## UObjectTreeGraphSchema::CreateCommentNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 356 · function

```
UEdGraphNode * UObjectTreeGraphSchema::CreateCommentNode(UObjectTreeGraph * InGraph,UObjectTreeGraphComment * InComment) const
```

AST · строки 356–365

```
358 Вызывает InGraph->Modify()
360 Объявляет — FGraphNodeCreator<UObjectTreeGraphCommentNode> GraphNodeCreator(*InGraph);
361 Объявляет — UObjectTreeGraphCommentNode* NewNode = GraphNodeCreator.CreateNode(false);
362 Вызывает NewNode->Initialize(InComment)
363 Вызывает GraphNodeCreator.Finalize()
364 Возвращает NewNode
```

<a id="sym-109474"></a>

## UObjectTreeGraphSchema::OnCreateObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 367 · function

```
UEdGraphNode * UObjectTreeGraphSchema::OnCreateObjectNode(UObjectTreeGraph * InGraph,UObject * InObject) const
```

AST · строки 367–385

```
369 Объявляет — const FObjectTreeGraphConfig& Config = InGraph->GetConfig();
370 Объявляет — const FObjectTreeGraphClassConfigs ClassConfigs = Config.GetObjectClassConfigs(InObject->GetClass());
372 Объявляет — TSubclassOf<UObjectTreeGraphNode> GraphNodeClass = ClassConfigs.GraphNodeClass();
373 Если (!GraphNodeClass.Get())
375   Записывает в GraphNodeClass значение Config.DefaultGraphNodeClass
378 Вызывает InGraph->Modify()
380 Объявляет — FGraphNodeCreator<UObjectTreeGraphNode> GraphNodeCreator(*InGraph);
381 Объявляет — UObjectTreeGraphNode* NewNode = GraphNodeCreator.CreateNode(false, GraphNodeClass);
382 Вызывает NewNode->Initialize(InObject)
383 Вызывает GraphNodeCreator.Finalize()
384 Возвращает NewNode
```

<a id="sym-109475"></a>

## UObjectTreeGraphSchema::AddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 387 · function

```
void UObjectTreeGraphSchema::AddConnectableObject(UObjectTreeGraph * InGraph,UObject * InNewObject) const
```

AST · строки 387–408

```
389 Если (!ensure(InNewObject))
391   Завершает вызов без значения
393 Если (!ensure(!InNewObject->IsA<UEdGraphNode>()))
395   Завершает вызов без значения
398 Объявляет — UObjectTreeGraphNode* RootObjectNode = InGraph->GetRootObjectNode();
399 Объявляет — IObjectTreeGraphRootObject* RootObjectInterface = Cast<IObjectTreeGraphRootObject>(RootObjectNode->GetObject());
400 Если (RootObjectInterface)
402   Объявляет — const FObjectTreeGraphConfig& GraphConfig = InGraph->GetConfig();
403   Объявляет — const FName GraphName = GraphConfig.GraphName;
404   Вызывает RootObjectInterface->AddConnectableObject(GraphName, InNewObject)
407 Вызывает OnAddConnectableObject(InGraph, InNewObject)
```

<a id="sym-109476"></a>

## UObjectTreeGraphSchema::OnAddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 410 · function

```
void UObjectTreeGraphSchema::OnAddConnectableObject(UObjectTreeGraph * InGraph,UObject * InNewObject) const
```

AST · строки 410–412

```
411 Пустое тело функции.
```

<a id="sym-109477"></a>

## UObjectTreeGraphSchema::RemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 414 · function

```
void UObjectTreeGraphSchema::RemoveConnectableObject(UObjectTreeGraph * InGraph,UObject * InRemovedObject) const
```

AST · строки 414–434

```
416 Если (!ensure(InRemovedObject))
418   Завершает вызов без значения
420 Если (!ensure(!InRemovedObject->IsA<UEdGraphNode>()))
422   Завершает вызов без значения
425 Объявляет — IObjectTreeGraphRootObject* RootObjectInterface = Cast<IObjectTreeGraphRootObject>(InGraph->GetRootObject());
426 Если (RootObjectInterface)
428   Объявляет — const FObjectTreeGraphConfig& GraphConfig = InGraph->GetConfig();
429   Объявляет — const FName GraphName = GraphConfig.GraphName;
430   Вызывает RootObjectInterface->RemoveConnectableObject(GraphName, InRemovedObject)
433 Вызывает OnRemoveConnectableObject(InGraph, InRemovedObject)
```

<a id="sym-109478"></a>

## UObjectTreeGraphSchema::OnRemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 436 · function

```
void UObjectTreeGraphSchema::OnRemoveConnectableObject(UObjectTreeGraph * InGraph,UObject * InRemovedObject) const
```

AST · строки 436–438

```
437 Пустое тело функции.
```

<a id="sym-109479"></a>

## UObjectTreeGraphSchema::GetGraphContextActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 440 · function

```
void UObjectTreeGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 440–573

```
442 Объявляет — const UObjectTreeGraph* Graph = CastChecked<UObjectTreeGraph>(ContextMenuBuilder.CurrentGraph);
443 Объявляет — const FObjectTreeGraphConfig& GraphConfig = Graph->GetConfig();
447 Объявляет — UClass* DraggedPinClass = nullptr;
448 Объявляет — bool bShouldShowNewObjectActions = true;
449 Если (const UEdGraphPin* DraggedPin = ContextMenuBuilder.FromPin)
451   Объявляет — UObjectTreeGraphNode* OwningNode = Cast<UObjectTreeGraphNode>(DraggedPin->GetOwningNode());
452   Если (OwningNode)
454     Если (DraggedPin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property)
456       Записывает в DraggedPinClass значение OwningNode->GetConnectedObjectClassForPin(DraggedPin)
458     Иначе
458       Если (DraggedPin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Self)
465         Записывает в bShouldShowNewObjectActions значение false
467       Иначе
470         Записывает в bShouldShowNewObjectActions значение false
473   Иначе
476     Записывает в bShouldShowNewObjectActions значение false
479 Если (!bShouldShowNewObjectActions)
482   Завершает вызов без значения
486 Объявляет — TArray<UClass*> PossibleObjectClasses;
487 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
489   Если (ClassIt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
491     Переходит к следующей итерации — continue;
493   Если (ClassIt->HasAnyClassFlags(CLASS_Hidden | CLASS_NotPlaceable))
495     Переходит к следующей итерации — continue;
498   Если (!GraphConfig.IsConnectable(*ClassIt))
500     Переходит к следующей итерации — continue;
503   Объявляет — const FObjectTreeGraphClassConfigs ClassConfigs = GraphConfig.GetObjectClassConfigs(*ClassIt);
504   Если (!ClassConfigs.CanCreateNew())
506     Переходит к следующей итерации — continue;
509   Если (DraggedPinClass && !ClassIt->IsChildOf(DraggedPinClass))
511     Переходит к следующей итерации — continue;
514   Вызывает PossibleObjectClasses.Add(*ClassIt)
517 Вызывает FilterGraphContextPlaceableClasses(PossibleObjectClasses)
519 Объявляет — const FText MiscellaneousCategoryText = LOCTEXT("MiscellaneousCategory", "Miscellaneous");
521 Перебор — for (UClass* PossibleObjectClass : PossibleObjectClasses)
523   Если (!PossibleObjectClass)
525     Переходит к следующей итерации — continue;
528   Объявляет — const FText DisplayName = GraphConfig.GetDisplayNameText(PossibleObjectClass);
530   Объявляет — TArray<FString> CategoryNames;
531   Объявляет — const FName CreateCategoryMetaData = GraphConfig.GetObjectClassConfigs(PossibleObjectClass).CreateCategoryMetaData();
532   Цикл — for (UClass* CurClass = PossibleObjectClass; CurClass; CurClass = CurClass->GetSuperClass())
534     Объявляет — const FString* CategoryNamesMetaData = CurClass->FindMetaData(CreateCategoryMetaData);
535     Если (CategoryNamesMetaData)
537       Вызывает CategoryNamesMetaData->ParseIntoArray(CategoryNames, TEXT(","), true)
538       Выходит из ближайшего цикла или switch — break;
541   Если (CategoryNames.IsEmpty())
543     Вызывает CategoryNames.Add(FString())
546   Объявляет — FFormatNamedArguments Arguments;
547   Вызывает Arguments.Add(TEXT("Name"), DisplayName)
548   Объявляет — const FText ToolTipText = FText::Format(LOCTEXT("NewNodeToolTip", "Adds a {Name} node here"), Arguments);
550   Вызывает checkSlow(PossibleObjectClass)
551   Перебор — for (const FString& CategoryName : CategoryNames)
553     Объявляет — FText CategoryText = MiscellaneousCategoryText;
554     Объявляет — int32 Grouping = -1;
555     Если (!CategoryName.IsEmpty())
557       Записывает в CategoryText значение FText::FromString(CategoryName)
558       Записывает в Grouping значение CategoryName == TEXT("Common") ? 1 : 0
561     Объявляет — FText KeywordsText(FText::FromString(PossibleObjectClass->GetMetaData(TEXT("Keywords"))));
563     Объявляет — TSharedRef<FObjectTreeGraphSchemaAction_NewNode> Action = MakeShared<FObjectTreeGraphSchemaAction_NewNode>( CategoryText, DisplayName, ToolTipText, Grouping, KeywordsText);
565     Записывает в Action->ObjectClass значение PossibleObjectClass
566     Вызывает ContextMenuBuilder.AddAction(StaticCastSharedPtr<FEdGraphSchemaAction>(Action.ToSharedPtr()))
570 Вызывает GetCommentAction(ContextMenuBuilder)
```

<a id="sym-109480"></a>

## UObjectTreeGraphSchema::FilterGraphContextPlaceableClasses

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 575 · function

```
void UObjectTreeGraphSchema::FilterGraphContextPlaceableClasses(TArray<UClass * > & InOutClasses) const
```

AST · строки 575–577

```
576 Пустое тело функции.
```

<a id="sym-109481"></a>

## UObjectTreeGraphSchema::GetContextMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 579 · function

```
void UObjectTreeGraphSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 579–607

```
581 Объявляет — using namespace UE::Cameras;
583 Вызывает Super::GetContextMenuActions(Menu, Context)
585 Объявляет — const UEdGraph* CurrentGraph = Context->Graph;
586 Объявляет — const UEdGraphNode* CurrentNode = Context->Node;
587 Объявляет — const UEdGraphPin* CurrentPin = Context->Pin;
589 Объявляет — const FObjectTreeGraphEditorCommands& Commands = FObjectTreeGraphEditorCommands::Get();
591 Если (CurrentPin)
593   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("ObjectTreeGraphSchemaPinActions");
594   Вызывает Section.InitSection( "ObjectTreeGraphSchemaPinActions", LOCTEXT("ObjectPinActionsMenuHeader", "Object Pin Actions"), FToolMenuInsert())
599   Если (CurrentPin->PinType.PinCategory == PC_Property && CurrentPin->PinType.PinSubCategory == PSC_ArrayPropertyItem)
602     Вызывает Section.AddMenuEntry(Commands.InsertArrayItemPinBefore)
603     Вызывает Section.AddMenuEntry(Commands.InsertArrayItemPinAfter)
604     Вызывает Section.AddMenuEntry(Commands.RemoveArrayItemPin)
```

<a id="sym-109482"></a>

## UObjectTreeGraphSchema::GetCreateCommentAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 609 · function

```
TSharedPtr<FEdGraphSchemaAction> UObjectTreeGraphSchema::GetCreateCommentAction() const
```

AST · строки 609–612

```
611 Возвращает MakeShared<FObjectTreeGraphSchemaAction_NewComment>()
```

<a id="sym-109483"></a>

## UObjectTreeGraphSchema::GetCommentAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 614 · function

```
void UObjectTreeGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

AST · строки 614–623

```
616 Если (!ActionMenuBuilder.FromPin)
618   Объявляет — const FText MenuDesc= LOCTEXT("CommentActionDescription", "Add Comment...");
619   Объявляет — const FText MenuToolTip = LOCTEXT("CommentToolTip", "Creates a comment.");
620   Объявляет — TSharedPtr<FObjectTreeGraphSchemaAction_NewComment> NewAction(MakeShared<FObjectTreeGraphSchemaAction_NewComment>(FText::GetEmpty(), MenuDesc, MenuToolTip));
621   Вызывает ActionMenuBuilder.AddAction(NewAction)
```

<a id="sym-109484"></a>

## UObjectTreeGraphSchema::GetParentContextMenuName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 625 · function

```
FName UObjectTreeGraphSchema::GetParentContextMenuName() const
```

Возвращает результат Super::GetParentContextMenuName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–629

```
628 Возвращает Super::GetParentContextMenuName()
```

<a id="sym-109485"></a>

## UObjectTreeGraphSchema::GetPinTypeColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 631 · function

```
FLinearColor UObjectTreeGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 631–634

```
633 Возвращает FLinearColor::White
```

<a id="sym-109486"></a>

## UObjectTreeGraphSchema::CreateConnectionDrawingPolicy

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 636 · function

```
FConnectionDrawingPolicy * UObjectTreeGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,UEdGraph * InGraph) const
```

AST · строки 636–639

```
638 Возвращает new FObjectTreeConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
```

<a id="sym-109487"></a>

## UObjectTreeGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 641 · function

```
bool UObjectTreeGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 641–644

```
643 Возвращает false
```

<a id="sym-109488"></a>

## UObjectTreeGraphSchema::CanCreateNewNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 646 · function

```
FPinConnectionResponse UObjectTreeGraphSchema::CanCreateNewNodes(UEdGraphPin * InSourcePin) const
```

Возвращает результат Super::CanCreateNewNodes с аргументами InSourcePin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает Super::CanCreateNewNodes(InSourcePin)
```

<a id="sym-109489"></a>

## UObjectTreeGraphSchema::CanCreateConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 651 · function

```
const FPinConnectionResponse UObjectTreeGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

AST · строки 651–726

```
653 Объявляет — UObjectTreeGraphNode* NodeA = Cast<UObjectTreeGraphNode>(A->GetOwningNode());
654 Объявляет — UObjectTreeGraphNode* NodeB = Cast<UObjectTreeGraphNode>(B->GetOwningNode());
655 Если (!NodeA || !NodeB)
657   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Unsupported node types"))
660 Если (A->bOrphanedPin || B->bOrphanedPin)
662   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Can't connect an orphaned pin"))
665 Если (A->Direction == B->Direction)
667   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Incompatible pins"))
672 Если (A->PinType.PinCategory == PC_Self)
674   Вызывает Swap(A, B)
675   Вызывает Swap(NodeA, NodeB)
678 Объявляет — const bool bIsPropertyToSelf = (A->PinType.PinCategory == PC_Property && B->PinType.PinCategory == PC_Self);
679 Если (!bIsPropertyToSelf)
681   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Connection must be between a property pin and a self pin"))
684 Объявляет — UObject* ObjectA = NodeA->GetObject();
685 Объявляет — UObject* ObjectB = NodeB->GetObject();
686 Объявляет — UClass* ObjectClassB = ObjectB->GetClass();
688 Объявляет — FProperty* PropertyA = NodeA->GetPropertyForPin(A);
689 Если (!PropertyA)
691   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Unsupported source pin"))
694 Если (!ObjectA->CanEditChange(PropertyA))
696   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Property cannot be changed"))
699 Если (FObjectProperty* ObjectPropertyA = CastField<FObjectProperty>(PropertyA))
701   Если (ObjectClassB->IsChildOf(ObjectPropertyA->PropertyClass))
703     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_AB, TEXT("Compatible pin types"))
705   Иначе
707     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Incompatible pin types"))
710 Иначе
710   Если (FArrayProperty* ArrayPropertyA = CastField<FArrayProperty>(PropertyA))
712     Объявляет — FObjectProperty* InnerPropertyA = CastFieldChecked<FObjectProperty>(ArrayPropertyA->Inner);
713     Если (ObjectClassB->IsChildOf(InnerPropertyA->PropertyClass))
715       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_AB, TEXT("Compatible array pin types"))
717     Иначе
719       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Incompatible array pin types"))
722   Иначе
724     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Unsupported source pin type"))
```

<a id="sym-109490"></a>

## UObjectTreeGraphSchema::TryCreateConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 728 · function

```
bool UObjectTreeGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

AST · строки 728–753

```
730 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateConnection", "Create Connection"));
732 Объявляет — const bool bModified = Super::TryCreateConnection(A, B);
734 Если (!bModified)
736   Вызывает Transaction.Cancel()
737   Возвращает false
740 Если (OnTryCreateCustomConnection(A, B))
742   Возвращает true
745 Объявляет — UObjectTreeGraphNode* NodeA = Cast<UObjectTreeGraphNode>(A->GetOwningNode());
746 Объявляет — UObjectTreeGraphNode* NodeB = Cast<UObjectTreeGraphNode>(B->GetOwningNode());
747 Если (NodeA && NodeA->GetObject() && NodeB && NodeB->GetObject())
749   Вызывает ApplyConnection(A, B)
752 Возвращает true
```

<a id="sym-109491"></a>

## UObjectTreeGraphSchema::OnTryCreateCustomConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 755 · function

```
bool UObjectTreeGraphSchema::OnTryCreateCustomConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 755–758

```
757 Возвращает false
```

<a id="sym-109492"></a>

## UObjectTreeGraphSchema::BreakNodeLinks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 760 · function

```
void UObjectTreeGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

AST · строки 760–797

```
762 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakNodeLinks", "Break Node Links"));
764 Объявляет — TArray<UEdGraphPin*> CachedPins = TargetNode.Pins;
766 Ветка препроцессора — #if WITH_EDITOR
767   Объявляет — TSet<UEdGraphNode*> NodeList;
768   Вызывает NodeList.Add(&TargetNode)
771 Перебор — for (UEdGraphPin* TargetPin : CachedPins)
773   Если (TargetPin && TargetPin->SubPins.Num() == 0)
775     Ветка препроцессора — #if WITH_EDITOR
776       Перебор — for (UEdGraphPin* OtherPin : TargetPin->LinkedTo)
778         Объявляет — UEdGraphNode* OtherNode = OtherPin ? OtherPin->GetOwningNode() : nullptr;
779         Если (OtherNode)
781           Вызывает OtherNode->PinConnectionListChanged(OtherPin)
782           Вызывает NodeList.Add(OtherNode)
787     Вызывает BreakPinLinks(*TargetPin, false)
791 Ветка препроцессора — #if WITH_EDITOR
792   Перебор — for (UEdGraphNode* Node : NodeList)
794     Вызывает Node->NodeConnectionListChanged()
```

<a id="sym-109493"></a>

## UObjectTreeGraphSchema::BreakPinLinks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 799 · function

```
void UObjectTreeGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

AST · строки 799–813

```
801 Объявляет — FScopedTransaction Transaction(LOCTEXT("BreakPinLinks", "Break Pin Links"));
803 Если (!OnBreakCustomPinLinks(TargetPin))
805   Объявляет — UObjectTreeGraphNode* TargetNode = Cast<UObjectTreeGraphNode>(TargetPin.GetOwningNode());
806   Если (TargetNode && TargetNode->GetObject())
808     Вызывает ApplyDisconnection(&TargetPin)
812 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotification)
```

<a id="sym-109494"></a>

## UObjectTreeGraphSchema::OnBreakCustomPinLinks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 815 · function

```
bool UObjectTreeGraphSchema::OnBreakCustomPinLinks(UEdGraphPin & TargetPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 815–818

```
817 Возвращает false
```

<a id="sym-109495"></a>

## UObjectTreeGraphSchema::BreakSinglePinLink

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 820 · function

```
void UObjectTreeGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 820–835

```
822 Объявляет — FScopedTransaction Transaction(LOCTEXT("BreakSinglePinLink", "Break Pin Link"));
824 Если (!OnBreakSingleCustomPinLink(SourcePin, TargetPin))
826   Объявляет — UObjectTreeGraphNode* SourceNode = Cast<UObjectTreeGraphNode>(SourcePin->GetOwningNode());
827   Объявляет — UObjectTreeGraphNode* TargetNode = Cast<UObjectTreeGraphNode>(TargetPin->GetOwningNode());
828   Если (SourceNode && SourceNode->GetObject() && TargetNode && TargetNode->GetObject())
830     Вызывает ApplyDisconnection(SourcePin, TargetPin)
834 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
```

<a id="sym-109496"></a>

## UObjectTreeGraphSchema::OnBreakSingleCustomPinLink

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 837 · function

```
bool UObjectTreeGraphSchema::OnBreakSingleCustomPinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 837–840

```
839 Возвращает false
```

<a id="sym-109497"></a>

## UObjectTreeGraphSchema::ApplyConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 842 · function

```
void UObjectTreeGraphSchema::ApplyConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

AST · строки 842–925

```
851 Ветка препроцессора — #if WITH_EDITOR
852   Вызывает ensureMsgf(GUndo || !GEditor, TEXT("Setting property values on objects should be called inside a transaction"))
855 Вызывает check(A && B)
858 Если (OnApplyConnection(A, B))
860   Завершает вызов без значения
865 Объявляет — UEdGraphPin* PropertyPin = nullptr;
866 Объявляет — UEdGraphPin* ValuePin = nullptr;
868 Если (A->PinType.PinCategory == PC_Self && B->PinType.PinCategory == PC_Property)
870   Записывает в PropertyPin значение B
871   Записывает в ValuePin значение A
873 Иначе
873   Если (A->PinType.PinCategory == PC_Property && B->PinType.PinCategory == PC_Self)
875     Записывает в PropertyPin значение A
876     Записывает в ValuePin значение B
879 Если (!ensureMsgf(PropertyPin && ValuePin, TEXT("Invalid pins passed for setting property values.")))
881   Завершает вызов без значения
884 Объявляет — UObjectTreeGraphNode* PropertyNode = CastChecked<UObjectTreeGraphNode>(PropertyPin->GetOwningNode());
885 Объявляет — UObjectTreeGraphNode* ValueNode = CastChecked<UObjectTreeGraphNode>(ValuePin->GetOwningNode());
887 Объявляет — UObject* PropertyObject = PropertyNode->GetObject();
888 Объявляет — UObject* ValueObject = ValueNode->GetObject();
889 Вызывает check(PropertyObject && ValueObject)
893 Объявляет — FProperty* Property = PropertyNode->GetPropertyForPin(PropertyPin);
895 Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
897   Вызывает PropertyObject->PreEditChange(Property)
899   Вызывает PropertyObject->Modify()
901   Вызывает ObjectProperty->SetValue_InContainer(PropertyObject, TObjectPtr<UObject>(ValueObject))
903   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
904   Вызывает PropertyObject->PostEditChangeProperty(PropertyChangedEvent)
906 Иначе
906   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
908     Вызывает PropertyObject->PreEditChange(Property)
910     Вызывает PropertyObject->Modify()
912     Объявляет — const int32 Index = PropertyNode->GetIndexOfArrayPin(PropertyPin);
913     Вызывает ensure(Index != INDEX_NONE)
915     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(PropertyObject));
916     Вызывает ensure(Index < ArrayHelper.Num())
918     Объявляет — FObjectProperty* InnerProperty = CastFieldChecked<FObjectProperty>(ArrayProperty->Inner);
919     Вызывает InnerProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(Index), ValueObject)
921     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property);
922     Записывает в PropertyChangedEvent.ChangeType значение EPropertyChangeType::ValueSet
923     Вызывает PropertyObject->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-109498"></a>

## UObjectTreeGraphSchema::OnApplyConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 927 · function

```
bool UObjectTreeGraphSchema::OnApplyConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 927–930

```
929 Возвращает false
```

<a id="sym-109499"></a>

## UObjectTreeGraphSchema::ApplyDisconnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 932 · function

```
void UObjectTreeGraphSchema::ApplyDisconnection(UEdGraphPin * TargetPin) const
```

AST · строки 932–1008

```
942 Ветка препроцессора — #if WITH_EDITOR
943   Вызывает ensureMsgf(GUndo || !GEditor, TEXT("Resetting property values on objects should be called inside a transaction"))
946 Вызывает check(TargetPin)
949 Если (TargetPin->LinkedTo.IsEmpty())
951   Завершает вызов без значения
955 Если (OnApplyDisconnection(TargetPin))
957   Завершает вызов без значения
962 Если (TargetPin->PinType.PinCategory == PC_Self)
964   Записывает в TargetPin значение TargetPin->LinkedTo[0]
966 Если (!ensure(TargetPin->PinType.PinCategory == PC_Property))
968   Завершает вызов без значения
971 Объявляет — UObjectTreeGraphNode* PropertyNode = Cast<UObjectTreeGraphNode>(TargetPin->GetOwningNode());
972 Вызывает check(PropertyNode)
974 Объявляет — UObject* PropertyObject = PropertyNode->GetObject();
975 Вызывает check(PropertyObject)
979 Объявляет — FProperty* Property = PropertyNode->GetPropertyForPin(TargetPin);
981 Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
983   Вызывает PropertyObject->PreEditChange(Property)
985   Вызывает PropertyObject->Modify()
987   Вызывает ObjectProperty->ClearValue_InContainer(PropertyObject)
989   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
990   Вызывает PropertyObject->PostEditChangeProperty(PropertyChangedEvent)
992 Иначе
992   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
994     Вызывает PropertyObject->PreEditChange(Property)
996     Вызывает PropertyObject->Modify()
998     Объявляет — const int32 Index = PropertyNode->GetIndexOfArrayPin(TargetPin);
999     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(PropertyObject));
1000     Вызывает ensure(Index >= 0 && Index < ArrayHelper.Num())
1002     Объявляет — FObjectProperty* InnerProperty = CastFieldChecked<FObjectProperty>(ArrayProperty->Inner);
1003     Вызывает InnerProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(Index), nullptr)
1005     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
1006     Вызывает PropertyObject->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-109500"></a>

## UObjectTreeGraphSchema::OnApplyDisconnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1010 · function

```
bool UObjectTreeGraphSchema::OnApplyDisconnection(UEdGraphPin * TargetPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1010–1013

```
1012 Возвращает false
```

<a id="sym-109501"></a>

## UObjectTreeGraphSchema::ApplyDisconnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1015 · function

```
void UObjectTreeGraphSchema::ApplyDisconnection(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 1015–1042

```
1022 Вызывает check(SourcePin && TargetPin)
1025 Если (OnApplyDisconnection(SourcePin, TargetPin))
1027   Завершает вызов без значения
1030 Если (SourcePin->PinType.PinCategory == PC_Self && TargetPin->PinType.PinCategory == PC_Property)
1032   Возвращает ApplyDisconnection(TargetPin)
1034 Иначе
1034   Если (SourcePin->PinType.PinCategory == PC_Property && TargetPin->PinType.PinCategory == PC_Self)
1036     Возвращает ApplyDisconnection(SourcePin)
1038   Иначе
1040     Вызывает checkf(false, TEXT("Invalid pins passed for setting property values."))
```

<a id="sym-109502"></a>

## UObjectTreeGraphSchema::OnApplyDisconnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1044 · function

```
bool UObjectTreeGraphSchema::OnApplyDisconnection(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1044–1047

```
1046 Возвращает false
```

<a id="sym-109503"></a>

## UObjectTreeGraphSchema::InsertArrayItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1049 · function

```
void UObjectTreeGraphSchema::InsertArrayItemPin(UEdGraphPin * ArrayPin,int32 Index) const
```

AST · строки 1049–1099

```
1051 Если (!ensure(ArrayPin))
1053   Завершает вызов без значения
1056 Объявляет — UObjectTreeGraphNode* ObjectNode = Cast<UObjectTreeGraphNode>(ArrayPin->GetOwningNode());
1057 Если (!ensure(ObjectNode && ObjectNode->GetObject()))
1059   Завершает вызов без значения
1062 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ObjectNode->GetPropertyForPin(ArrayPin));
1063 Если (!ensure(ArrayProperty))
1065   Завершает вызов без значения
1068 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("InsertArrayItem", "Add {0} Pin"), FText::FromName(ArrayProperty->GetFName())));
1071 Объявляет — UObject* Object = ObjectNode->GetObject();
1073 Вызывает Object->PreEditChange(ArrayProperty)
1075 Вызывает Object->Modify()
1077 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(Object));
1078 Объявляет — FObjectProperty* InnerProperty = CastFieldChecked<FObjectProperty>(ArrayProperty->Inner);
1080 Объявляет — const bool bIsActualInsert = (Index >= 0 && Index <= ArrayHelper.Num());
1081 Если (bIsActualInsert)
1083   Вызывает ArrayHelper.InsertValues(Index, 1)
1084   Вызывает InnerProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(Index), nullptr)
1085   Вызывает ObjectNode->InsertNewItemPin(ArrayPin, Index)
1087 Иначе
1089   Объявляет — const int32 NewIndex = ArrayHelper.AddValues(1);
1090   Вызывает InnerProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(NewIndex), nullptr)
1091   Вызывает ObjectNode->CreateNewItemPins(ArrayPin, 1)
1094 Объявляет — FPropertyChangedEvent PropertyChangedEvent(ArrayProperty, EPropertyChangeType::ArrayAdd);
1095 Вызывает Object->PostEditChangeProperty(PropertyChangedEvent)
1097 Объявляет — UEdGraph* Graph = ObjectNode->GetGraph();
1098 Вызывает Graph->NotifyNodeChanged(ObjectNode)
```

<a id="sym-109504"></a>

## UObjectTreeGraphSchema::InsertArrayItemPinBefore

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1101 · function

```
void UObjectTreeGraphSchema::InsertArrayItemPinBefore(UEdGraphPin * ArrayItemPin) const
```

AST · строки 1101–1119

```
1103 Если (!ensure(ArrayItemPin))
1105   Завершает вызов без значения
1108 Объявляет — UEdGraphPin* ArrayPin = ArrayItemPin->ParentPin;
1109 Если (!ensure(ArrayPin))
1111   Завершает вызов без значения
1114 Объявляет — const int32 Index = ArrayPin->SubPins.Find(ArrayItemPin);
1115 Если (ensure(Index >= 0))
1117   Вызывает InsertArrayItemPin(ArrayPin, Index)
```

<a id="sym-109505"></a>

## UObjectTreeGraphSchema::InsertArrayItemPinAfter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1121 · function

```
void UObjectTreeGraphSchema::InsertArrayItemPinAfter(UEdGraphPin * ArrayItemPin) const
```

AST · строки 1121–1139

```
1123 Если (!ensure(ArrayItemPin))
1125   Завершает вызов без значения
1128 Объявляет — UEdGraphPin* ArrayPin = ArrayItemPin->ParentPin;
1129 Если (!ensure(ArrayPin))
1131   Завершает вызов без значения
1134 Объявляет — const int32 Index = ArrayPin->SubPins.Find(ArrayItemPin);
1135 Если (ensure(Index >= 0))
1137   Вызывает InsertArrayItemPin(ArrayPin, Index + 1)
```

<a id="sym-109506"></a>

## UObjectTreeGraphSchema::RemoveArrayItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1141 · function

```
void UObjectTreeGraphSchema::RemoveArrayItemPin(UEdGraphPin * ArrayItemPin) const
```

AST · строки 1141–1202

```
1143 Если (!ensure(ArrayItemPin))
1145   Завершает вызов без значения
1148 Если (!ensure(ArrayItemPin->PinType.PinCategory == PC_Property && ArrayItemPin->PinType.PinSubCategory == PSC_ArrayPropertyItem))
1151   Завершает вызов без значения
1154 Объявляет — UEdGraphPin* ArrayPin = ArrayItemPin->ParentPin;
1155 Если (!ensure(ArrayPin))
1157   Завершает вызов без значения
1160 Если (!ensure(ArrayPin->PinType.PinCategory == PC_Property && ArrayPin->PinType.PinSubCategory == PSC_ArrayProperty))
1163   Завершает вызов без значения
1166 Объявляет — const int32 Index = ArrayItemPin->ParentPin->SubPins.Find(ArrayItemPin);
1167 Если (!ensure(Index >= 0))
1169   Завершает вызов без значения
1172 Объявляет — UObjectTreeGraphNode* ObjectNode = Cast<UObjectTreeGraphNode>(ArrayPin->GetOwningNode());
1173 Если (!ensure(ObjectNode && ObjectNode->GetObject()))
1175   Завершает вызов без значения
1178 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ObjectNode->GetPropertyForPin(ArrayPin));
1179 Если (!ensure(ArrayProperty))
1181   Завершает вызов без значения
1184 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("RemoveArrayItem", "Remove {0} Pin"), FText::FromName(ArrayProperty->GetFName())));
1187 Объявляет — UObject* Object = ObjectNode->GetObject();
1189 Вызывает Object->PreEditChange(ArrayProperty)
1191 Вызывает Object->Modify()
1193 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(Object));
1194 Вызывает ArrayHelper.RemoveValues(Index, 1)
1195 Вызывает ObjectNode->RemoveItemPin(ArrayItemPin)
1197 Объявляет — FPropertyChangedEvent PropertyChangedEvent(ArrayProperty, EPropertyChangeType::ArrayRemove);
1198 Вызывает Object->PostEditChangeProperty(PropertyChangedEvent)
1200 Объявляет — UEdGraph* Graph = ObjectNode->GetGraph();
1201 Вызывает Graph->NotifyNodeChanged(ObjectNode)
```

<a id="sym-109507"></a>

## UObjectTreeGraphSchema::SupportsDropPinOnNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1204 · function

```
bool UObjectTreeGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

Возвращает результат Super::SupportsDropPinOnNode с аргументами InTargetNode, InSourcePinType, InSourcePinDirection, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1204–1207

```
1206 Возвращает Super::SupportsDropPinOnNode(InTargetNode, InSourcePinType, InSourcePinDirection, OutErrorMessage)
```

<a id="sym-109508"></a>

## UObjectTreeGraphSchema::SafeDeleteNodeFromGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1209 · function

```
bool UObjectTreeGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * Node) const
```

AST · строки 1209–1222

```
1211 Если (!Graph || !Node)
1213   Возвращает false
1216 Вызывает BreakNodeLinks(*Node)
1218 Объявляет — UObjectTreeGraph* ObjectTreeGraph = CastChecked<UObjectTreeGraph>(Graph);
1219 Вызывает OnDeleteNodeFromGraph(ObjectTreeGraph, Node)
1221 Возвращает true
```

<a id="sym-109509"></a>

## UObjectTreeGraphSchema::OnDeleteNodeFromGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1224 · function

```
void UObjectTreeGraphSchema::OnDeleteNodeFromGraph(UObjectTreeGraph * Graph,UEdGraphNode * Node) const
```

AST · строки 1224–1234

```
1226 Если (UObjectTreeGraphNode* ObjectNode = Cast<UObjectTreeGraphNode>(Node))
1228   Вызывает RemoveConnectableObject(Graph, ObjectNode->GetObject())
1230 Иначе
1230   Если (UObjectTreeGraphCommentNode* CommentNode = Cast<UObjectTreeGraphCommentNode>(Node))
1232     Вызывает RemoveConnectableObject(Graph, CommentNode->GetObject())
```

<a id="sym-109510"></a>

## UObjectTreeGraphSchema::GetGraphDisplayInformation

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1236 · function

```
void UObjectTreeGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & OutDisplayInfo) const
```

AST · строки 1236–1256

```
1238 Объявляет — const UObjectTreeGraph* ObjectTreeGraph = CastChecked<const UObjectTreeGraph>(&Graph);
1239 Объявляет — const FObjectTreeGraphConfig& GraphConfig = ObjectTreeGraph->GetConfig();
1241 Записывает в OutDisplayInfo значение GraphConfig.GraphDisplayInfo
1243 Если (OutDisplayInfo.PlainName.IsEmpty())
1245   Записывает в OutDisplayInfo.PlainName значение FText::FromString(Graph.GetName())
1247 Если (OutDisplayInfo.DisplayName.IsEmpty())
1249   Записывает в OutDisplayInfo.DisplayName значение OutDisplayInfo.PlainName
1252 Если (GraphConfig.OnGetGraphDisplayInfo.IsBound())
1254   Вызывает GraphConfig.OnGetGraphDisplayInfo.Execute(ObjectTreeGraph, OutDisplayInfo)
```

<a id="sym-109511"></a>

## UObjectTreeGraphSchema::ExportNodesToText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1258 · function

```
FString UObjectTreeGraphSchema::ExportNodesToText(const FGraphPanelSelectionSet & Nodes,bool bOnlyCanDuplicateNodes,bool bOnlyCanDeleteNodes) const
```

AST · строки 1258–1331

```
1261 Объявляет — TSet<UObject*> ObjectsToExport;
1262 Объявляет — TSet<UObject*> OtherNodesToExport;
1264 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(Nodes); NodeIt; ++NodeIt)
1266   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt);
1267   Если (Node && (!bOnlyCanDuplicateNodes || Node->CanDuplicateNode()) && (!bOnlyCanDeleteNodes || Node->CanUserDeleteNode()))
1271     Вызывает Node->PrepareForCopying()
1273     Если (UObjectTreeGraphNode* ObjectTreeNode = Cast<UObjectTreeGraphNode>(Node))
1275       Вызывает ObjectsToExport.Add(ObjectTreeNode->GetObject())
1277     Иначе
1277       Если (UObjectTreeGraphCommentNode* CommentNode = Cast<UObjectTreeGraphCommentNode>(Node))
1279         Вызывает ObjectsToExport.Add(CommentNode->GetObject())
1281       Иначе
1283         Вызывает OtherNodesToExport.Add(Node)
1288 Если (ObjectsToExport.IsEmpty() && OtherNodesToExport.IsEmpty())
1290   Возвращает FString()
1294 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
1296 Объявляет — FStringOutputDevice Archive;
1297 Объявляет — const FExportObjectInnerContext Context;
1299 Объявляет — UObject* LastOuter = nullptr;
1300 Перебор — for (UObject* ObjectToExport : ObjectsToExport)
1303   Объявляет — UObject* ThisOuter = ObjectToExport->GetOuter();
1304   Если (LastOuter != nullptr && ThisOuter != LastOuter)
1306     Вызывает UE_LOGF(LogCameraSystemEditor, Warning, "Cannot copy objects from different outers. Only copying from %ls", *LastOuter->GetName())
1308     Переходит к следующей итерации — continue;
1310   Записывает в LastOuter значение ThisOuter
1312   Вызывает UExporter::ExportToOutputDevice( &Context, ObjectToExport, nullptr, // no exporter Archive, TEXT("copy"), // file type 0, // indent PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, // port flags false, // selected only ThisOuter // export root scope )
1325 Если (!OtherNodesToExport.IsEmpty())
1327   Вызывает CopyNonObjectNodes(OtherNodesToExport.Array(), Archive)
1330 Возвращает Archive
```

<a id="sym-109512"></a>

## UObjectTreeGraphSchema::CopyNonObjectNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1333 · function

```
void UObjectTreeGraphSchema::CopyNonObjectNodes(TArrayView<UObject * > InObjects,FStringOutputDevice & OutDevice) const
```

AST · строки 1333–1335

```
1334 Пустое тело функции.
```

<a id="sym-109513"></a>

## UObjectTreeGraphSchema::ImportNodesFromText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1337 · function

```
void UObjectTreeGraphSchema::ImportNodesFromText(UObjectTreeGraph * InGraph,const FString & TextToImport,TArray<UEdGraphNode * > & OutPastedNodes) const
```

AST · строки 1337–1441

```
1339 Объявляет — using namespace UE::ObjectTreeGraph;
1341 Объявляет — TArray<UObject*> ImportedObjects;
1343 Вызывает InGraph->Modify()
1346 Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/GameplayCamerasEditor/Transient"), RF_Transient);
1347 Вызывает TempPackage->AddToRoot()
1349 Объявляет — FObjectTextFactory Factory;
1350 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
1351 Записывает в ImportedObjects значение Factory.CreatedObjects
1353 Вызывает TempPackage->RemoveFromRoot()
1356 Объявляет — TSet<UObject*> ImportedObjectSet(ImportedObjects);
1357 Объявляет — const FObjectTreeGraphConfig& GraphConfig = InGraph->GetConfig();
1358 Перебор — for (UObject* Object : ImportedObjects)
1360   Объявляет — UClass* ObjectClass = Object->GetClass();
1361   Цикл — for (TFieldIterator<FProperty> PropertyIt(ObjectClass); PropertyIt; ++PropertyIt)
1363     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(*PropertyIt))
1365       Если (!GraphConfig.IsConnectable(ObjectProperty))
1367         Переходит к следующей итерации — continue;
1370       Объявляет — TObjectPtr<UObject> OutConnectedObject;
1371       Вызывает ObjectProperty->GetValue_InContainer(Object, &OutConnectedObject)
1372       Если (OutConnectedObject && !ImportedObjectSet.Contains(OutConnectedObject))
1374         Вызывает ObjectProperty->SetValue_InContainer(Object, nullptr)
1377     Иначе
1377       Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(*PropertyIt))
1379         Если (!GraphConfig.IsConnectable(ArrayProperty))
1381           Переходит к следующей итерации — continue;
1384         Объявляет — FObjectProperty* InnerProperty = CastFieldChecked<FObjectProperty>(ArrayProperty->Inner);
1385         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(Object));
1387         Объявляет — const int32 ArrayNum = ArrayHelper.Num();
1388         Цикл — for (int32 Index = ArrayNum - 1; Index >= 0; --Index)
1390           Объявляет — UObject* OutConnectedObject = InnerProperty->GetObjectPropertyValue(ArrayHelper.GetRawPtr(Index));
1391           Если (OutConnectedObject && !ImportedObjectSet.Contains(OutConnectedObject))
1393             Вызывает ArrayHelper.RemoveValues(Index)
1402 Объявляет — UObject* GraphRootObject = InGraph->GetRootObject();
1403 Если (ensure(GraphRootObject))
1405   Перебор — for (UObject* Object : ImportedObjects)
1407     Вызывает Object->ClearFlags(RF_Transient)
1408     Вызывает Object->Rename(nullptr, GraphRootObject)
1413 Объявляет — FCreatedNodes CreatedNodes;
1414 Перебор — for (UObject* Object : ImportedObjects)
1416   Если (UEdGraphNode* GraphNode = CreateObjectNode(InGraph, Object))
1418     Вызывает CreatedNodes.CreatedNodes.Add(Object, GraphNode)
1420     Вызывает AddConnectableObject(InGraph, Object)
1425 Перебор — for (TPair<UObject*, UEdGraphNode*> Pair : CreatedNodes.CreatedNodes)
1427   Если (UObjectTreeGraphNode* Node = Cast<UObjectTreeGraphNode>(Pair.Value))
1429     Вызывает CreateConnections(Node, CreatedNodes)
1433 Вызывает OnCreateAllNodes(InGraph, CreatedNodes)
1435 Перебор — for (const TTuple<UObject*, UEdGraphNode*>& Pair : CreatedNodes.CreatedNodes)
1437   Вызывает OutPastedNodes.Add(Pair.Value)
1440 Вызывает InGraph->NotifyGraphChanged()
```

<a id="sym-109514"></a>

## UObjectTreeGraphSchema::CanImportNodesFromText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1443 · function

```
bool UObjectTreeGraphSchema::CanImportNodesFromText(UObjectTreeGraph * InGraph,const FString & TextToImport) const
```

AST · строки 1443–1449

```
1445 Объявляет — using namespace UE::ObjectTreeGraph;
1447 Объявляет — FObjectTextFactory Factory;
1448 Возвращает Factory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-109515"></a>

## UObjectTreeGraphSchema::GetObjectClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1451 · function

```
const FObjectTreeGraphClassConfigs UObjectTreeGraphSchema::GetObjectClassConfigs(const UObjectTreeGraphNode * InNode) const
```

AST · строки 1451–1455

```
1453 Объявляет — const UObjectTreeGraph* Graph = CastChecked<UObjectTreeGraph>(InNode->GetGraph());
1454 Возвращает GetObjectClassConfigs(Graph, InNode->GetObject()->GetClass())
```

<a id="sym-109516"></a>

## UObjectTreeGraphSchema::GetObjectClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1457 · function

```
const FObjectTreeGraphClassConfigs UObjectTreeGraphSchema::GetObjectClassConfigs(const UObjectTreeGraph * InGraph,UClass * InObjectClass) const
```

AST · строки 1457–1460

```
1459 Возвращает InGraph->GetConfig().GetObjectClassConfigs(InObjectClass)
```

<a id="sym-109517"></a>

## FObjectTreeGraphSchemaAction_NewNode::FObjectTreeGraphSchemaAction_NewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1462 · function

```
FObjectTreeGraphSchemaAction_NewNode::FObjectTreeGraphSchemaAction_NewNode()
```

AST · строки 1462–1464

```
1463 Пустое тело функции.
```

<a id="sym-109518"></a>

## FObjectTreeGraphSchemaAction_NewNode::FObjectTreeGraphSchemaAction_NewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1466 · function

```
FObjectTreeGraphSchemaAction_NewNode::FObjectTreeGraphSchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords)
```

AST · строки 1466–1469

```
1467 Инициализирует — : FEdGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InGrouping, InKeywords)
1468 Пустое тело функции.
```

<a id="sym-109519"></a>

## FObjectTreeGraphSchemaAction_NewNode::PerformAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1472 · function

```
UEdGraphNode * FObjectTreeGraphSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 1472–1532

```
1477 Объявляет — UObjectTreeGraph* ObjectTreeGraph = Cast<UObjectTreeGraph>(ParentGraph);
1478 Если (!ensure(ObjectTreeGraph))
1480   Возвращает nullptr
1483 Если (!ensure(ObjectClass))
1485   Возвращает nullptr
1488 Если (!ObjectOuter)
1490   Если (ensure(ObjectTreeGraph))
1492     Записывает в ObjectOuter значение ObjectTreeGraph->GetRootObject()
1496 Если (!ensure(ObjectOuter))
1498   Возвращает nullptr
1501 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("CreateNewNodeAction", "Create {0} Node"), ObjectClass->GetDisplayNameText()));
1503 Объявляет — const UObjectTreeGraphSchema* Schema = CastChecked<UObjectTreeGraphSchema>(ParentGraph->GetSchema());
1505 Объявляет — UObject* NewObject = CreateObject();
1507 Если (NewObject)
1509   Объявляет — const FObjectTreeGraphConfig& GraphConfig = ObjectTreeGraph->GetConfig();
1510   Объявляет — const FObjectTreeGraphClassConfigs ObjectClassConfigs = GraphConfig.GetObjectClassConfigs(ObjectClass);
1511   Вызывает ObjectClassConfigs.OnSetupNewObject().ExecuteIfBound(NewObject)
1513   Вызывает ObjectTreeGraph->Modify()
1515   Объявляет — UEdGraphNode* NewGraphNode = Schema->CreateObjectNode(ObjectTreeGraph, NewObject);
1517   Вызывает Schema->AddConnectableObject(ObjectTreeGraph, NewObject)
1519   Записывает в NewGraphNode->NodePosX значение Location.X
1520   Записывает в NewGraphNode->NodePosY значение Location.Y
1521   Если (UObjectTreeGraphNode* NewObjectGraphNode = Cast<UObjectTreeGraphNode>(NewGraphNode))
1523     Вызывает NewObjectGraphNode->OnGraphNodeMoved(false)
1526   Вызывает AutoSetupNewNode(NewGraphNode, FromPin)
1528   Возвращает NewGraphNode
1531 Возвращает nullptr
```

<a id="sym-109520"></a>

## FObjectTreeGraphSchemaAction_NewNode::CreateObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1534 · function

```
UObject * FObjectTreeGraphSchemaAction_NewNode::CreateObject()
```

AST · строки 1534–1537

```
1536 Возвращает NewObject<UObject>(ObjectOuter, ObjectClass, NAME_None, RF_Transactional)
```

<a id="sym-109521"></a>

## FObjectTreeGraphSchemaAction_NewNode::AutoSetupNewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1539 · function

```
void FObjectTreeGraphSchemaAction_NewNode::AutoSetupNewNode(UEdGraphNode * NewNode,UEdGraphPin * FromPin)
```

Передаёт управление NewNode->AutowireNewNode с аргументами FromPin. Сам вызов записан как отдельная инструкция.

AST · строки 1539–1542

```
1541 Вызывает NewNode->AutowireNewNode(FromPin)
```

<a id="sym-109522"></a>

## FObjectTreeGraphSchemaAction_NewComment::FObjectTreeGraphSchemaAction_NewComment

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1544 · function

```
FObjectTreeGraphSchemaAction_NewComment::FObjectTreeGraphSchemaAction_NewComment()
```

AST · строки 1544–1546

```
1545 Пустое тело функции.
```

<a id="sym-109523"></a>

## FObjectTreeGraphSchemaAction_NewComment::FObjectTreeGraphSchemaAction_NewComment

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1548 · function

```
FObjectTreeGraphSchemaAction_NewComment::FObjectTreeGraphSchemaAction_NewComment(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords)
```

AST · строки 1548–1551

```
1549 Инициализирует — : FEdGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InGrouping, InKeywords)
1550 Пустое тело функции.
```

<a id="sym-109524"></a>

## FObjectTreeGraphSchemaAction_NewComment::PerformAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSchema.cpp, строка 1554 · function

```
UEdGraphNode * FObjectTreeGraphSchemaAction_NewComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 1554–1613

```
1559 Объявляет — UObjectTreeGraph* ObjectTreeGraph = Cast<UObjectTreeGraph>(ParentGraph);
1560 Если (!ensure(ObjectTreeGraph))
1562   Возвращает nullptr
1565 Объявляет — UObject* ObjectOuter = ObjectTreeGraph->GetRootObject();
1566 Если (!ensure(ObjectOuter))
1568   Возвращает nullptr
1571 Объявляет — FSlateRect Bounds;
1572 Объявляет — bool bUseBounds = false;
1573 Если (TSharedPtr<SObjectTreeGraphEditor> GraphEditor = SObjectTreeGraphEditor::FindGraphEditor(ObjectTreeGraph))
1575   Записывает в bUseBounds значение GraphEditor->GetGraphEditor()->GetBoundsForSelectedNodes(Bounds, 50.f)
1578 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateNewCommentAction", "Create Comment"));
1580 Объявляет — const UObjectTreeGraphSchema* Schema = CastChecked<UObjectTreeGraphSchema>(ParentGraph->GetSchema());
1582 Объявляет — UObjectTreeGraphComment* NewComment = NewObject<UObjectTreeGraphComment>(ObjectOuter, NAME_None, RF_Transactional);
1584 Объявляет — UEdGraphNode* NewGraphNode = Schema->CreateObjectNode(ObjectTreeGraph, NewComment);
1586 Вызывает Schema->AddConnectableObject(ObjectTreeGraph, NewComment)
1588 Если (bUseBounds)
1590   Записывает в NewGraphNode->NodePosX значение Bounds.Left
1591   Записывает в NewGraphNode->NodePosY значение Bounds.Top
1593   Объявляет — FVector2D BoundsSize = Bounds.GetSize();
1594   Записывает в NewGraphNode->NodeWidth значение BoundsSize.X
1595   Записывает в NewGraphNode->NodeHeight значение BoundsSize.Y
1597 Иначе
1599   Записывает в NewGraphNode->NodePosX значение Location.X
1600   Записывает в NewGraphNode->NodePosY значение Location.Y
1602   Записывает в NewGraphNode->NodeWidth значение 400
1603   Записывает в NewGraphNode->NodeHeight значение 400
1605 Если (UObjectTreeGraphCommentNode* NewCommentNode = Cast<UObjectTreeGraphCommentNode>(NewGraphNode))
1607   Вызывает NewCommentNode->OnGraphNodeMoved(false)
1610 Вызывает NewGraphNode->AutowireNewNode(FromPin)
1612 Возвращает NewGraphNode
```

<a id="sym-109525"></a>

## FObjectTreeGraphSearch::FObjectTreeGraphSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSearch.cpp, строка 12 · function

```
FObjectTreeGraphSearch::FObjectTreeGraphSearch()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-109526"></a>

## FObjectTreeGraphSearch::AddGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSearch.cpp, строка 16 · function

```
void FObjectTreeGraphSearch::AddGraph(UEdGraph * InGraph)
```

Передаёт управление SearchGraphs.Add с аргументами InGraph. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает SearchGraphs.Add(InGraph)
```

<a id="sym-109527"></a>

## FObjectTreeGraphSearch::SetGraphs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSearch.cpp, строка 21 · function

```
void FObjectTreeGraphSearch::SetGraphs(TConstArrayView<UEdGraph * > InGraphs)
```

Выполняет присваивание SearchGraphs из InGraphs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в SearchGraphs значение InGraphs
```

<a id="sym-109528"></a>

## FObjectTreeGraphSearch::Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSearch.cpp, строка 26 · function

```
void FObjectTreeGraphSearch::Search(TArrayView<FString> InTokens,TArray<FObjectTreeGraphSearchResult> & OutResults) const
```

AST · строки 26–38

```
28 Перебор — for (UEdGraph* Graph : SearchGraphs)
30   Объявляет — FSearchState State;
31   Записывает в State.Graph значение Graph
32   Записывает в State.Tokens значение InTokens
34   Вызывает SearchGraph(Graph, State)
36   Вызывает OutResults.Append(State.Results)
```

<a id="sym-109529"></a>

## FObjectTreeGraphSearch::SearchGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSearch.cpp, строка 40 · function

```
void FObjectTreeGraphSearch::SearchGraph(UEdGraph * Graph,FSearchState & State) const
```

AST · строки 40–51

```
42 Если (!Graph)
44   Завершает вызов без значения
47 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
49   Вызывает SearchNode(Node, State)
```

<a id="sym-109530"></a>

## FObjectTreeGraphSearch::SearchNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSearch.cpp, строка 53 · function

```
void FObjectTreeGraphSearch::SearchNode(UEdGraphNode * Node,FSearchState & State) const
```

AST · строки 53–79

```
55 Если (!Node)
57   Завершает вызов без значения
60 Объявляет — const FText NodeTitle = Node->GetNodeTitle(ENodeTitleType::FullTitle);
61 Если (MatchString(NodeTitle.ToString(), State))
63   Вызывает State.Results.Add(FSearchResult(State.Graph, Node))
66 Перебор — for (UEdGraphPin* Pin : Node->Pins)
68   Если (!Pin)
70     Переходит к следующей итерации — continue;
73   Объявляет — const FText PinName = Pin->GetDisplayName();
74   Если (MatchString(PinName.ToString(), State))
76     Вызывает State.Results.Add(FSearchResult(State.Graph, Node, Pin->GetFName()))
```

<a id="sym-109531"></a>

## FObjectTreeGraphSearch::MatchString

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/ObjectTreeGraphSearch.cpp, строка 81 · function

```
bool FObjectTreeGraphSearch::MatchString(const FString & InString,const FSearchState & InState) const
```

AST · строки 81–97

```
83 Если (InString.IsEmpty())
85   Возвращает false
88 Перебор — for (const FString& Token : InState.Tokens)
90   Если (!InString.Contains(Token))
92     Возвращает false
96 Возвращает true
```

<a id="sym-109532"></a>

## UE::Cameras::SCameraAssetSourceCameraRigPicker::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 33 · function

```
UE::Cameras::SCameraAssetSourceCameraRigPicker::SLATE_BEGIN_ARGS(SCameraAssetSourceCameraRigPicker)
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-109533"></a>

## UE::Cameras::SCameraAssetSourceCameraRigPicker::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 35 · function

```
UE::Cameras::SCameraAssetSourceCameraRigPicker::SLATE_ARGUMENT(UCameraAssetInterfaceParameter *,InterfaceParameter)
```

Границы Ctags · строки 35–66

```
40 Записывает в InterfaceParameter значение Args._InterfaceParameter
42 Записывает в CameraAsset значение InterfaceParameter->GetTypedOuter<UCameraAsset>()
43 Если (ensure(CameraAsset))
45   Если (UCameraDirector* CameraDirector = CameraAsset->GetCameraDirector())
47     Объявляет — FCameraDirectorRigUsageInfo UsageInfo;
48     Вызывает CameraDirector->GatherRigUsageInfo(UsageInfo)
49     Перебор — for (const UCameraRigAsset* CameraRig : UsageInfo.CameraRigs)
51       Вызывает ReferencedCameraRigPaths.Add(CameraRig->GetPathName())
56 Операция — ChildSlot [ SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &SCameraAssetSourceCameraRigPicker::OnGenerateAssetPicker) .ButtonContent() [ SNew(STextBlock) .Text(this, &SCameraAssetSourceCameraRigPicker::GetSourceCameraRigName) ] ]
```

<a id="sym-109534"></a>

## UE::Cameras::SCameraAssetSourceCameraRigPicker::OnGenerateAssetPicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 70 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraAssetSourceCameraRigPicker::OnGenerateAssetPicker()
```

AST · строки 70–103

```
72 Объявляет — FAssetPickerConfig AssetPickerConfig;
73 Записывает в AssetPickerConfig.bAllowNullSelection значение false
74 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
75 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
76 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UCameraRigAsset::StaticClass()->GetClassPathName())
77 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SCameraAssetSourceCameraRigPicker::OnShouldFilterAsset)
78 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SCameraAssetSourceCameraRigPicker::OnAssetSelected)
79 Вызывает AssetPickerConfig.RefreshAssetViewDelegates.Add(&RefreshAssetPickerEvent)
81 Объявляет — IContentBrowserSingleton& ContentBrowser = IContentBrowserSingleton::Get();
82 Объявляет — TSharedRef<SWidget> AssetPicker = ContentBrowser.CreateAssetPicker(AssetPickerConfig);
84 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) .MinHeight(400.f) [ AssetPicker ] +SVerticalBox::Slot() .AutoHeight() .Padding(8.f) [ SNew(SCheckBox) .IsChecked(this, &SCameraAssetSourceCameraRigPicker::IsShowingOnlyReferencedCameraRigs) .OnCheckStateChanged(this, &SCameraAssetSourceCameraRigPicker::OnToggleOnlyShowReferencedCameraRigs) [ SNew(STextBlock) .Text(LOCTEXT("ShowOnlyReferencedCameraRigs", "Show only referenced camera rigs")) ] ]
```

<a id="sym-109535"></a>

## UE::Cameras::SCameraAssetSourceCameraRigPicker::GetSourceCameraRigName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 105 · function

```
FText UE::Cameras::SCameraAssetSourceCameraRigPicker::GetSourceCameraRigName() const
```

AST · строки 105–112

```
107 Если (UCameraRigAsset* CameraRig = InterfaceParameter->SourceCameraRig.Get())
109   Возвращает FText::FromName(CameraRig->GetFName())
111 Возвращает LOCTEXT("NoSourceCameraRig", "None")
```

<a id="sym-109536"></a>

## UE::Cameras::SCameraAssetSourceCameraRigPicker::OnShouldFilterAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 114 · function

```
bool UE::Cameras::SCameraAssetSourceCameraRigPicker::OnShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 114–121

```
116 Если (bShowOnlyReferencedCameraRigs)
118   Возвращает !ReferencedCameraRigPaths.Contains(AssetData.GetObjectPathString())
120 Возвращает false
```

<a id="sym-109537"></a>

## UE::Cameras::SCameraAssetSourceCameraRigPicker::OnAssetSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 123 · function

```
void UE::Cameras::SCameraAssetSourceCameraRigPicker::OnAssetSelected(const FAssetData & SelectedAsset)
```

AST · строки 123–135

```
125 Объявляет — UCameraRigAsset* SelectedCameraRig = Cast<UCameraRigAsset>(SelectedAsset.GetAsset());
126 Если (SelectedCameraRig != InterfaceParameter->SourceCameraRig)
128   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSourceCameraRig", "Set Source Camera Rig"));
130   Вызывает InterfaceParameter->Modify()
131   Записывает в InterfaceParameter->SourceCameraRig значение SelectedCameraRig
134 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-109538"></a>

## UE::Cameras::SCameraAssetSourceCameraRigPicker::IsShowingOnlyReferencedCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 137 · function

```
ECheckBoxState UE::Cameras::SCameraAssetSourceCameraRigPicker::IsShowingOnlyReferencedCameraRigs() const
```

AST · строки 137–140

```
139 Возвращает (bShowOnlyReferencedCameraRigs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-109539"></a>

## UE::Cameras::SCameraAssetSourceCameraRigPicker::OnToggleOnlyShowReferencedCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 142 · function

```
void UE::Cameras::SCameraAssetSourceCameraRigPicker::OnToggleOnlyShowReferencedCameraRigs(ECheckBoxState CheckBoxState)
```

AST · строки 142–147

```
144 Записывает в bShowOnlyReferencedCameraRigs значение (CheckBoxState == ECheckBoxState::Checked)
146 Вызывает RefreshAssetPickerEvent.ExecuteIfBound(false)
```

<a id="sym-109540"></a>

## UE::Cameras::SCameraAssetSourceParameterNamePicker::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 163 · function

```
UE::Cameras::SCameraAssetSourceParameterNamePicker::SLATE_BEGIN_ARGS(SCameraAssetSourceParameterNamePicker)
```

AST · строки 163–164

```
164 Пустое тело функции.
```

<a id="sym-109541"></a>

## UE::Cameras::SCameraAssetSourceParameterNamePicker::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 165 · function

```
UE::Cameras::SCameraAssetSourceParameterNamePicker::SLATE_ARGUMENT(UCameraAssetInterfaceParameter *,InterfaceParameter)
```

Границы Ctags · строки 165–187

```
170 Записывает в InterfaceParameter значение Args._InterfaceParameter
171 Записывает в CameraAsset значение InterfaceParameter->GetTypedOuter<UCameraAsset>()
173 Вызывает EnsureSourceParameterNamesCached()
175 Операция — ChildSlot [ SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&LastKnownSourceParameterNames) .OnGenerateWidget(this, &SCameraAssetSourceParameterNamePicker::OnGenerateParameterNameWidget) .OnSelectionChanged(this, &SCameraAssetSourceParameterNamePicker::OnParameterNameSelectionChanged) [ SNew(STextBlock) .ColorAndOpacity(this, &SCameraAssetSourceParameterNamePicker::GetSourceParameterNameColorAndOpacity) .Text(this, &SCameraAssetSourceParameterNamePicker::GetSourceParameterName) ] ]
```

<a id="sym-109542"></a>

## UE::Cameras::SCameraAssetSourceParameterNamePicker::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 191 · function

```
void UE::Cameras::SCameraAssetSourceParameterNamePicker::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 191–197

```
193 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
196 Вызывает EnsureSourceParameterNamesCached()
```

<a id="sym-109543"></a>

## UE::Cameras::SCameraAssetSourceParameterNamePicker::OnGenerateParameterNameWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 201 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraAssetSourceParameterNamePicker::OnGenerateParameterNameWidget(TSharedPtr<FName> Item)
```

AST · строки 201–206

```
203 Объявляет — const FName ItemName = Item ? *Item : NAME_None;
204 Возвращает SNew(STextBlock) .Text(FText::FromName(ItemName))
```

<a id="sym-109544"></a>

## UE::Cameras::SCameraAssetSourceParameterNamePicker::OnParameterNameSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 208 · function

```
void UE::Cameras::SCameraAssetSourceParameterNamePicker::OnParameterNameSelectionChanged(TSharedPtr<FName> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 208–218

```
210 Объявляет — FName NewName = Item ? *Item : NAME_None;
211 Если (InterfaceParameter->SourceParameterName != NewName)
213   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSourceParameterName", "Set Source Parameter Name"));
215   Вызывает InterfaceParameter->Modify()
216   Записывает в InterfaceParameter->SourceParameterName значение NewName
```

<a id="sym-109545"></a>

## UE::Cameras::SCameraAssetSourceParameterNamePicker::GetSourceParameterNameColorAndOpacity

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 220 · function

```
FSlateColor UE::Cameras::SCameraAssetSourceParameterNamePicker::GetSourceParameterNameColorAndOpacity() const
```

AST · строки 220–242

```
222 Объявляет — bool bIsValidParameter = false;
223 Объявляет — bool bIsParameterNone = InterfaceParameter->SourceParameterName.IsNone();
224 Если (LastKnownSourceCameraRig && !bIsParameterNone)
226   Объявляет — FCameraObjectInterfaceParameterDefinition ParameterDefinition;
227   Записывает в bIsValidParameter значение LastKnownSourceCameraRig->FindParameterDefinitionByName( InterfaceParameter->SourceParameterName, ParameterDefinition)
230 Если (bIsValidParameter)
232   Возвращает FSlateColor::UseForeground()
234 Иначе
234   Если (bIsParameterNone)
236     Возвращает FSlateColor::UseSubduedForeground()
238   Иначе
240     Возвращает FStyleColors::Error
```

<a id="sym-109546"></a>

## UE::Cameras::SCameraAssetSourceParameterNamePicker::GetSourceParameterName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 244 · function

```
FText UE::Cameras::SCameraAssetSourceParameterNamePicker::GetSourceParameterName() const
```

Возвращает результат FText::FromName с аргументами InterfaceParameter->SourceParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FText::FromName(InterfaceParameter->SourceParameterName)
```

<a id="sym-109547"></a>

## UE::Cameras::SCameraAssetSourceParameterNamePicker::EnsureSourceParameterNamesCached

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 249 · function

```
void UE::Cameras::SCameraAssetSourceParameterNamePicker::EnsureSourceParameterNamesCached()
```

AST · строки 249–273

```
251 Объявляет — UCameraRigAsset* CameraRig = InterfaceParameter->SourceCameraRig.Get();
252 Если (CameraRig == LastKnownSourceCameraRig)
254   Завершает вызов без значения
257 Записывает в LastKnownSourceCameraRig значение CameraRig
258 Вызывает LastKnownSourceParameterNames.Reset()
259 Если (CameraRig)
261   Перебор — for (const FCameraObjectInterfaceParameterDefinition& ParameterDefinition : CameraRig->GetParameterDefinitions())
263     Если (ParameterDefinition.bIsVisible)
265       Вызывает LastKnownSourceParameterNames.Add(MakeShared<FName>(ParameterDefinition.ParameterName))
269 Если (LastKnownSourceParameterNames.IsEmpty())
271   Вызывает LastKnownSourceParameterNames.Add(MakeShared<FName>(NAME_None))
```

<a id="sym-109548"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 288 · function

```
UE::Cameras::SCameraAssetInterfaceParameterTableRow::SLATE_BEGIN_ARGS(SCameraAssetInterfaceParameterTableRow)
```

AST · строки 288–289

```
289 Пустое тело функции.
```

<a id="sym-109549"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 296 · function

```
void UE::Cameras::SCameraAssetInterfaceParameterTableRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 296–305

```
298 Записывает в Item значение Args._Item
300 Вызывает EnsurePinTypeCached()
302 Вызывает FSuperRowType::Construct( FTableRowArgs(), OwnerTable)
```

<a id="sym-109550"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::EnterNameEditingMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 307 · function

```
void UE::Cameras::SCameraAssetInterfaceParameterTableRow::EnterNameEditingMode()
```

Передаёт управление NameTextBlock->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает NameTextBlock->EnterEditingMode()
```

<a id="sym-109551"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 314 · function

```
void UE::Cameras::SCameraAssetInterfaceParameterTableRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 314–320

```
316 Вызывает FSuperRowType::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
319 Вызывает EnsurePinTypeCached()
```

<a id="sym-109552"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::GenerateWidgetForColumn

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 324 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraAssetInterfaceParameterTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 324–357

```
326 Если (InColumnName == SCameraAssetInterfaceParametersPanel::ParameterTypeColumn)
328   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 2.f) [ SNew(SImage) .Image(this, &SCameraAssetInterfaceParameterTableRow::GetTypeIcon) .ColorAndOpacity(this, &SCameraAssetInterfaceParameterTableRow::GetTypeIconColor) ]
339 Иначе
339   Если (InColumnName == SCameraAssetInterfaceParametersPanel::ParameterNameColumn)
341     Возвращает SAssignNew(NameTextBlock, SInlineEditableTextBlock) .IsSelected(this, &SCameraAssetInterfaceParameterTableRow::IsSelected) .Text_Lambda([this]() { return FText::FromString(Item->InterfaceParameterName); }) .OnTextCommitted(this, &SCameraAssetInterfaceParameterTableRow::OnParameterNameTextCommitted) .ToolTipText(this, &SCameraAssetInterfaceParameterTableRow::GetParameterToolTip)
347   Иначе
347     Если (InColumnName == SCameraAssetInterfaceParametersPanel::SourceCameraRigColumn)
349       Возвращает SNew(SCameraAssetSourceCameraRigPicker).InterfaceParameter(Item)
351     Иначе
351       Если (InColumnName == SCameraAssetInterfaceParametersPanel::SourceParameterNameColumn)
353         Возвращает SNew(SCameraAssetSourceParameterNamePicker).InterfaceParameter(Item)
356 Возвращает SNullWidget::NullWidget
```

<a id="sym-109553"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::GenerateWidgetForColumn::__anon1ab402130102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 343 · function

```
UE::Cameras::SCameraAssetInterfaceParameterTableRow::GenerateWidgetForColumn::__anon1ab402130102()
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [this]
343 Возвращает FText::FromString(Item->InterfaceParameterName)
```

<a id="sym-109554"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::OnParameterNameTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 359 · function

```
void UE::Cameras::SCameraAssetInterfaceParameterTableRow::OnParameterNameTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 359–370

```
361 Объявляет — const FString NewParameterName = Text.ToString();
363 Если (Item->InterfaceParameterName != NewParameterName)
365   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameInterfaceParameterTransaction", "Rename Interface Parameter"));
367   Вызывает Item->Modify()
368   Записывает в Item->InterfaceParameterName значение NewParameterName
```

<a id="sym-109555"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::GetParameterToolTip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 372 · function

```
FText UE::Cameras::SCameraAssetInterfaceParameterTableRow::GetParameterToolTip() const
```

AST · строки 372–376

```
374 Объявляет — const FGuid Guid = Item->GetGuid();
375 Возвращает FText::FromString(Guid.ToString(EGuidFormats::DigitsWithHyphensInParentheses))
```

<a id="sym-109556"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::GetTypeIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 378 · function

```
const FSlateBrush * UE::Cameras::SCameraAssetInterfaceParameterTableRow::GetTypeIcon() const
```

AST · строки 378–381

```
380 Возвращает PinTypeIcon
```

<a id="sym-109557"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::GetTypeIconColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 383 · function

```
FSlateColor UE::Cameras::SCameraAssetInterfaceParameterTableRow::GetTypeIconColor() const
```

AST · строки 383–386

```
385 Возвращает PinTypeIconColor
```

<a id="sym-109558"></a>

## UE::Cameras::SCameraAssetInterfaceParameterTableRow::EnsurePinTypeCached

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 388 · function

```
void UE::Cameras::SCameraAssetInterfaceParameterTableRow::EnsurePinTypeCached()
```

AST · строки 388–430

```
390 Объявляет — UCameraRigAsset* CameraRig = Item->SourceCameraRig.Get();
391 Если (CameraRig == LastKnownSourceCameraRig && Item->SourceParameterName == LastKnownSourceParameterName)
393   Завершает вызов без значения
396 Объявляет — const FSlateBrush* InvalidIcon = FAppStyle::GetBrush("Icons.Warning.Solid");
397 Объявляет — const FLinearColor DefaultIconColor = FLinearColor::White;
399 Записывает в LastKnownSourceCameraRig значение CameraRig
400 Записывает в LastKnownSourceParameterName значение Item->SourceParameterName
402 Если (!CameraRig || Item->SourceParameterName.IsNone())
404   Записывает в PinTypeIcon значение InvalidIcon
405   Записывает в PinTypeIconColor значение DefaultIconColor
406   Завершает вызов без значения
409 Объявляет — FCameraObjectInterfaceParameterDefinition ParameterDefinition;
410 Объявляет — const bool bFoundSourceParameter = CameraRig->FindParameterDefinitionByName(Item->SourceParameterName, ParameterDefinition);
411 Если (!bFoundSourceParameter)
413   Записывает в PinTypeIcon значение InvalidIcon
414   Записывает в PinTypeIconColor значение DefaultIconColor
415   Завершает вызов без значения
418 Объявляет — FEdGraphPinType PinType;
419 Если (ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Blendable)
421   Записывает в PinType значение FCameraVariablePinTypeHelper::GetPinType(ParameterDefinition.VariableType, ParameterDefinition.BlendableStructType)
423 Иначе
423   Если (ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Data)
425     Записывает в PinType значение FCameraContextDataPinTypeHelper::GetPinType(ParameterDefinition.DataType, ParameterDefinition.DataContainerType, ParameterDefinition.DataTypeObject)
428 Записывает в PinTypeIcon значение FBlueprintEditorUtils::GetIconFromPin(PinType)
429 Записывает в PinTypeIconColor значение GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
```

<a id="sym-109559"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 449 · function

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::Construct(const FArguments & Args,FCameraAssetEditorToolkit * OwnerToolkit)
```

AST · строки 449–540

```
451 Записывает в CameraAsset значение OwnerToolkit->GetCameraAsset()
452 Вызывает CameraAsset->EventHandlers.Register(EventHandler, this)
454 Записывает в Toolkit значение OwnerToolkit
456 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(3, 5)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(5.f) [ SNew(SRichTextBlock) .Text(LOCTEXT("ParametersPanelTitle", "Parameters")) .TransformPolicy(ETextTransformPolicy::ToUpper) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("AddParameterToolTip", "Add a parameter")) .OnClicked(this, &SCameraAssetInterfaceParametersPanel::OnAddInterfaceParameter) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("RemoveParameterToolTip", "Removes the selected parameter(s)")) .OnClicked(this, &SCameraAssetInterfaceParametersPanel::OnDeleteSelectedInterfaceParameter) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.MinusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(ParametersListView, SListView<TObjectPtr<UCameraAssetInterfaceParameter>>) .ListItemsSource(&CameraAsset->Interface.Parameters) .OnGenerateRow(this, &SCameraAssetInterfaceParametersPanel::OnGenerateInterfaceParameterRow) .OnSelectionChanged(this, &SCameraAssetInterfaceParametersPanel::OnInterfaceParameterSelectionChanged) .OnContextMenuOpening(this, &SCameraAssetInterfaceParametersPanel::OnInterfaceParameterContextMenuOpening) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(ParameterTypeColumn) .FixedWidth(64) .DefaultLabel(LOCTEXT("ParameterTypeColumnLabel", "Type")) +SHeaderRow::Column(ParameterNameColumn) .FillWidth(0.3f) .DefaultLabel(LOCTEXT("ParameterNameColumnLabel", "Name")) +SHeaderRow::Column(SourceCameraRigColumn) .FillWidth(0.3f) .DefaultLabel(LOCTEXT("SourceCameraRigColumnLabel", "Source Camera Rig")) +SHeaderRow::Column(SourceParameterNameColumn) .FillWidth(0.3f) .DefaultLabel(LOCTEXT("SourceParameterNameColumnLabel", "Source Parameter")) ) ] ]
```

<a id="sym-109560"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::RequestListRefresh

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 542 · function

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::RequestListRefresh()
```

Выполняет присваивание bListRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 542–545

```
544 Записывает в bListRefreshRequested значение true
```

<a id="sym-109561"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::RenameSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 547 · function

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::RenameSelectedParameter()
```

AST · строки 547–557

```
549 Если (ParametersListView->HasKeyboardFocus())
551   Объявляет — TArray<TObjectPtr<UCameraAssetInterfaceParameter>> SelectedItems = ParametersListView->GetSelectedItems();
552   Если (SelectedItems.Num() > 0)
554     Вызывает OnRenameInterfaceParameter(SelectedItems[0])
```

<a id="sym-109562"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::DeleteSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 559 · function

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::DeleteSelectedParameter()
```

AST · строки 559–565

```
561 Если (ParametersListView->HasKeyboardFocus())
563   Вызывает OnDeleteSelectedInterfaceParameter()
```

<a id="sym-109563"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 567 · function

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 567–577

```
569 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
571 Если (bListRefreshRequested)
573   Записывает в bListRefreshRequested значение false
575   Вызывает ParametersListView->RequestListRefresh()
```

<a id="sym-109564"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnGenerateInterfaceParameterRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 579 · function

```
TSharedRef<ITableRow> UE::Cameras::SCameraAssetInterfaceParametersPanel::OnGenerateInterfaceParameterRow(TObjectPtr<UCameraAssetInterfaceParameter> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 579–583

```
581 Возвращает SNew(SCameraAssetInterfaceParameterTableRow, OwnerTable) .Item(Item)
```

<a id="sym-109565"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 585 · function

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterSelectionChanged(TObjectPtr<UCameraAssetInterfaceParameter> Item,ESelectInfo::Type Type)
```

Передаёт управление OnInterfaceParameterSelectedDelegate.Broadcast с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 585–588

```
587 Вызывает OnInterfaceParameterSelectedDelegate.Broadcast(Item)
```

<a id="sym-109566"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 590 · function

```
TSharedPtr<SWidget> UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterContextMenuOpening()
```

AST · строки 590–617

```
592 Объявляет — TArray<TObjectPtr<UCameraAssetInterfaceParameter>> SelectedItems = ParametersListView->GetSelectedItems();
593 Если (SelectedItems.Num() == 0)
595   Возвращает nullptr
598 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
599 Объявляет — TObjectPtr<UCameraAssetInterfaceParameter> Item = SelectedItems[0];
601 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("InterfaceParameterEditSection", "Edit Interface Parameter"))
603 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameInterfaceParameter", "Rename"), LOCTEXT("RenameInterfaceParameterToolTip", "Renames this interface parameter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"), FExecuteAction::CreateSP(this, &SCameraAssetInterfaceParametersPanel::OnRenameInterfaceParameter, Item))
608 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteInterfaceParameter", "Delete"), LOCTEXT("DeleteInterfaceParameterToolTip", "Deletes this interface parameter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FExecuteAction::CreateSP(this, &SCameraAssetInterfaceParametersPanel::OnDeleteInterfaceParameter, Item))
614 Вызывает MenuBuilder.EndSection()
616 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-109567"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnAddInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 619 · function

```
FReply UE::Cameras::SCameraAssetInterfaceParametersPanel::OnAddInterfaceParameter()
```

AST · строки 619–634

```
621 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddInterfaceParameter", "Add Interface Parameter"));
623 Вызывает CameraAsset->Modify()
625 Объявляет — UCameraAssetInterfaceParameter* NewParameter = NewObject<UCameraAssetInterfaceParameter>(CameraAsset, NAME_None, RF_Transactional);
626 Записывает в NewParameter->InterfaceParameterName значение GetNewParameterName()
628 Вызывает CameraAsset->Interface.Parameters.Add(NewParameter)
629 Вызывает CameraAsset->EventHandlers.Notify(&ICameraAssetEventHandler::OnCameraAssetInterfaceChanged)
631 Вызывает ParametersListView->RequestListRefresh()
633 Возвращает FReply::Handled()
```

<a id="sym-109568"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnDeleteSelectedInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 636 · function

```
FReply UE::Cameras::SCameraAssetInterfaceParametersPanel::OnDeleteSelectedInterfaceParameter()
```

AST · строки 636–659

```
638 Объявляет — TArray<TObjectPtr<UCameraAssetInterfaceParameter>> SelectedItems = ParametersListView->GetSelectedItems();
639 Если (SelectedItems.IsEmpty())
641   Возвращает FReply::Handled()
644 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveInterfaceParameter", "Remove Interface Parameter"));
646 Вызывает CameraAsset->Modify()
648 Перебор — for (TObjectPtr<UCameraAssetInterfaceParameter> Item : SelectedItems)
650   Объявляет — const int32 NumRemoved = CameraAsset->Interface.Parameters.Remove(Item);
651   Вызывает ensure(NumRemoved == 1)
654 Вызывает CameraAsset->EventHandlers.Notify(&ICameraAssetEventHandler::OnCameraAssetInterfaceChanged)
656 Вызывает ParametersListView->RequestListRefresh()
658 Возвращает FReply::Handled()
```

<a id="sym-109569"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnRenameInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 661 · function

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::OnRenameInterfaceParameter(TObjectPtr<UCameraAssetInterfaceParameter> Item)
```

AST · строки 661–672

```
663 Объявляет — TSharedPtr<ITableRow> RowWidget = ParametersListView->WidgetFromItem(Item);
664 Если (!ensure(RowWidget))
666   Завершает вызов без значения
669 Объявляет — TSharedPtr<SCameraAssetInterfaceParameterTableRow> TypedRowWidget = StaticCastSharedPtr<SCameraAssetInterfaceParameterTableRow>(RowWidget);
671 Вызывает TypedRowWidget->EnterNameEditingMode()
```

<a id="sym-109570"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnDeleteInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 674 · function

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::OnDeleteInterfaceParameter(TObjectPtr<UCameraAssetInterfaceParameter> Item)
```

AST · строки 674–686

```
676 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveInterfaceParameter", "Remove Interface Parameter"));
678 Вызывает CameraAsset->Modify()
680 Объявляет — const int32 NumRemoved = CameraAsset->Interface.Parameters.Remove(Item);
681 Вызывает ensure(NumRemoved == 1)
683 Вызывает CameraAsset->EventHandlers.Notify(&ICameraAssetEventHandler::OnCameraAssetInterfaceChanged)
685 Вызывает ParametersListView->RequestListRefresh()
```

<a id="sym-109571"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::GetNewParameterName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 688 · function

```
FString UE::Cameras::SCameraAssetInterfaceParametersPanel::GetNewParameterName()
```

AST · строки 688–712

```
690 Объявляет — static const FString BaseNewParameterName(TEXT("NewParameter"));
692 Объявляет — int32 NameIndex = 0;
693 Объявляет — bool bFoundUniqueName = false;
694 Объявляет — FString NewParameterName(BaseNewParameterName);
696 Цикл с условием — while (!bFoundUniqueName)
698   Объявляет — const bool bFoundConflict = CameraAsset->Interface.Parameters.ContainsByPredicate( [&NewParameterName](const UCameraAssetInterfaceParameter* Item) { return Item->InterfaceParameterName == NewParameterName; });
703   Записывает в bFoundUniqueName значение !bFoundConflict
704   Если (bFoundConflict)
706     Операция — ++NameIndex
707     Записывает в NewParameterName значение FString::Printf(TEXT("%s_%d"), *BaseNewParameterName, NameIndex)
711 Возвращает NewParameterName
```

<a id="sym-109572"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::GetNewParameterName::__anon1ab402130202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 700 · function

```
UE::Cameras::SCameraAssetInterfaceParametersPanel::GetNewParameterName::__anon1ab402130202(const UCameraAssetInterfaceParameter* Item)
```

Лямбда AST · строки 700–702

```
699 Захват лямбды — [&NewParameterName]
701 Возвращает Item->InterfaceParameterName == NewParameterName
```

<a id="sym-109573"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnCameraAssetInterfaceChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraAssetInterfaceParametersPanel.cpp, строка 714 · function

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::OnCameraAssetInterfaceChanged()
```

Выполняет присваивание bListRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 714–717

```
716 Записывает в bListRefreshRequested значение true
```

<a id="sym-109574"></a>

## SCameraNodeGraphEditor::OnDragOver

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraNodeGraphEditor.cpp, строка 9 · function

```
FReply SCameraNodeGraphEditor::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 9–19

```
11 Объявляет — TSharedPtr<FCameraNodeGraphInterfaceParameterDragDropOp> InterfaceParameterOp = DragDropEvent.GetOperationAs<FCameraNodeGraphInterfaceParameterDragDropOp>();
13 Если (InterfaceParameterOp)
15   Возвращает InterfaceParameterOp->ExecuteDragOver(GraphEditor)
18 Возвращает SObjectTreeGraphEditor::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-109575"></a>

## SCameraNodeGraphEditor::OnDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraNodeGraphEditor.cpp, строка 21 · function

```
FReply SCameraNodeGraphEditor::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 21–34

```
23 Объявляет — TSharedPtr<FCameraNodeGraphInterfaceParameterDragDropOp> InterfaceParameterOp = DragDropEvent.GetOperationAs<FCameraNodeGraphInterfaceParameterDragDropOp>();
25 Если (InterfaceParameterOp)
27   Объявляет — SGraphPanel* GraphPanel = GraphEditor->GetGraphPanel();
28   Объявляет — FSlateCompatVector2f NewLocation = GraphPanel->PanelCoordToGraphCoord(MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()));
30   Возвращает InterfaceParameterOp->ExecuteDrop(GraphEditor, NewLocation)
33 Возвращает SObjectTreeGraphEditor::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-109576"></a>

## SCameraNodeGraphNode::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraNodeGraphNode.cpp, строка 8 · function

```
void SCameraNodeGraphNode::Construct(const FArguments & InArgs)
```

AST · строки 8–13

```
10 Вызывает SObjectTreeGraphNode::Construct( SObjectTreeGraphNode::FArguments() .GraphNode(InArgs._GraphNode))
```

<a id="sym-109577"></a>

## SCameraNodeGraphNode::CreatePinWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraNodeGraphNode.cpp, строка 15 · function

```
TSharedPtr<SGraphPin> SCameraNodeGraphNode::CreatePinWidget(UEdGraphPin * InPin) const
```

AST · строки 15–35

```
17 Объявляет — using namespace UE::Cameras;
19 Объявляет — TSharedPtr<SGraphPin> PinWidget = SObjectTreeGraphNode::CreatePinWidget(InPin);
21 Если (const UCameraObjectGraphSchemaBase* GraphSchema = Cast<const UCameraObjectGraphSchemaBase>(InPin->GetSchema()))
23   Объявляет — TSharedRef<FGameplayCamerasEditorStyle> GraphStyle = FGameplayCamerasEditorStyle::Get();
25   Если (InPin->PinType.PinCategory == UCameraObjectGraphSchemaBase::PC_CameraParameter || InPin->PinType.PinCategory == UCameraObjectGraphSchemaBase::PC_CameraVariableReference)
28     Объявляет — const FSlateBrush* ConnectedBrush = GraphStyle->GetBrush("Graph.CameraRigParameterPin.Connected");
29     Объявляет — const FSlateBrush* DisconnectedBrush = GraphStyle->GetBrush("Graph.CameraRigParameterPin.Disconnected");
30     Вызывает PinWidget->SetCustomPinIcon(ConnectedBrush, DisconnectedBrush)
34 Возвращает PinWidget
```

<a id="sym-109578"></a>

## SCameraObjectInterfaceParameterGraphNode::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParameterGraphNode.cpp, строка 18 · function

```
void SCameraObjectInterfaceParameterGraphNode::Construct(const FArguments & InArgs)
```

AST · строки 18–24

```
20 Объявляет — SObjectTreeGraphNode::FArguments SuperArgs;
21 Вызывает SuperArgs .GraphNode(InArgs._GraphNode)
23 Вызывает SObjectTreeGraphNode::Construct(SuperArgs)
```

<a id="sym-109579"></a>

## SCameraObjectInterfaceParameterGraphNode::UpdateGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParameterGraphNode.cpp, строка 26 · function

```
void SCameraObjectInterfaceParameterGraphNode::UpdateGraphNode()
```

AST · строки 26–109

```
28 Объявляет — using namespace UE::Cameras;
30 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> CamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
32 Вызывает InputPins.Empty()
33 Вызывает OutputPins.Empty()
35 Вызывает RightNodeBox.Reset()
36 Вызывает LeftNodeBox.Reset()
38 Вызывает SetupErrorReporting()
40 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image(CamerasEditorStyle->GetBrush("Graph.CameraRigParameterNode.Body")) ] + SOverlay::Slot() .VAlign(VAlign_Top) [ SNew(SImage) .Image(CamerasEditorStyle->GetBrush("Graph.CameraRigParameterNode.ColorSpill")) .ColorAndOpacity(this, &SCameraObjectInterfaceParameterGraphNode::GetNodeTitleColor) ] +SOverlay::Slot() [ SNew(SImage) .Image(CamerasEditorStyle->GetBrush("Graph.CameraRigParameterNode.Gloss")) ] +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(12, 8, 38, 8)) [ // NODE TITLE SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.Node.NodeTitle") .Text(this, &SCameraObjectInterfaceParameterGraphNode::GetInterfaceParameterName) ] +SOverlay::Slot() .Padding(FMargin(0, 4)) [ // NODE CONTENT AREA SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) .Padding(FMargin(2, 0)) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(FMargin(2, 0)) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ] ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() .Padding( FMargin(5.0f, 1.0f) ) [ ErrorReporting->AsWidget() ] ]
108 Вызывает CreatePinWidgets()
```

<a id="sym-109580"></a>

## SCameraObjectInterfaceParameterGraphNode::GetShadowBrush

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParameterGraphNode.cpp, строка 111 · function

```
const FSlateBrush * SCameraObjectInterfaceParameterGraphNode::GetShadowBrush(bool bSelected) const
```

AST · строки 111–118

```
113 Объявляет — using namespace UE::Cameras;
114 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> CamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
115 Возвращает bSelected ? CamerasEditorStyle->GetBrush(TEXT("Graph.CameraRigParameterNode.ShadowSelected")) : CamerasEditorStyle->GetBrush(TEXT("Graph.CameraRigParameterNode.Shadow"))
```

<a id="sym-109581"></a>

## SCameraObjectInterfaceParameterGraphNode::CreatePinWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParameterGraphNode.cpp, строка 120 · function

```
TSharedPtr<SGraphPin> SCameraObjectInterfaceParameterGraphNode::CreatePinWidget(UEdGraphPin * InPin) const
```

AST · строки 120–129

```
122 Объявляет — using namespace UE::Cameras;
123 Объявляет — TSharedPtr<SGraphPin> PinWidget = SObjectTreeGraphNode::CreatePinWidget(InPin);
124 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> CamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
125 Объявляет — const FSlateBrush* ConnectedBrush = CamerasEditorStyle->GetBrush("Graph.CameraRigParameterPin.Connected");
126 Объявляет — const FSlateBrush* DisconnectedBrush = CamerasEditorStyle->GetBrush("Graph.CameraRigParameterPin.Disconnected");
127 Вызывает PinWidget->SetCustomPinIcon(ConnectedBrush, DisconnectedBrush)
128 Возвращает PinWidget
```

<a id="sym-109582"></a>

## SCameraObjectInterfaceParameterGraphNode::GetInterfaceParameterName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParameterGraphNode.cpp, строка 131 · function

```
FText SCameraObjectInterfaceParameterGraphNode::GetInterfaceParameterName() const
```

AST · строки 131–138

```
133 Если (UCameraObjectInterfaceParameterGetter* GetterNode = GetObjectGraphNode()->CastObject<UCameraObjectInterfaceParameterGetter>())
135   Возвращает FText::FromString(GetterNode->GetInterfaceParameterName())
137 Возвращает LOCTEXT("InvalidParameterName", "Invalid")
```

<a id="sym-109583"></a>

## UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 37 · function

```
UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::SLATE_BEGIN_ARGS(SCameraObjectInterfaceParameterTableRowBase<ParameterType>)
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-109584"></a>

## UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 45 · function

```
void UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 45–52

```
47 Записывает в Item значение Args._Item
49 Вызывает FSuperRowType::Construct( FTableRowArgs(), OwnerTable)
```

<a id="sym-109585"></a>

## UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::EnterNameEditingMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 54 · function

```
void UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::EnterNameEditingMode()
```

Передаёт управление NameTextBlock->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает NameTextBlock->EnterEditingMode()
```

<a id="sym-109586"></a>

## UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::GenerateWidgetForColumn

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 61 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 61–73

```
63 Если (InColumnName == SCameraObjectInterfaceParametersPanel::ParameterNameColumn)
65   Возвращает SAssignNew(NameTextBlock, SInlineEditableTextBlock) .IsSelected(this, &SCameraObjectInterfaceParameterTableRowBase<ParameterType>::IsSelected) .Text_Lambda([this]() { return FText::FromString(Item->InterfaceParameterName); }) .OnTextCommitted(this, &SCameraObjectInterfaceParameterTableRowBase<ParameterType>::OnParameterNameTextCommitted) .ToolTipText(this, &SCameraObjectInterfaceParameterTableRowBase<ParameterType>::GetParameterToolTip)
72 Возвращает SNullWidget::NullWidget
```

<a id="sym-109587"></a>

## UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::GenerateWidgetForColumn::__anon7761bb4a0102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 67 · function

```
UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::GenerateWidgetForColumn::__anon7761bb4a0102()
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Возвращает FText::FromString(Item->InterfaceParameterName)
```

<a id="sym-109588"></a>

## UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::OnDragDetected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 75 · function

```
FReply UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 75–82

```
77 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
79   Возвращает FReply::Handled().BeginDragDrop(FCameraNodeGraphInterfaceParameterDragDropOp::New(Item))
81 Возвращает SMultiColumnTableRow<TObjectPtr<ParameterType>>::OnDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-109589"></a>

## UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::OnParameterNameTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 84 · function

```
void UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::OnParameterNameTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 84–90

```
86 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameInterfaceParameterTransaction", "Rename Interface Parameter"));
88 Вызывает Item->Modify()
89 Записывает в Item->InterfaceParameterName значение Text.ToString()
```

<a id="sym-109590"></a>

## UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::GetParameterToolTip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 92 · function

```
FText UE::Cameras::SCameraObjectInterfaceParameterTableRowBase::GetParameterToolTip() const
```

AST · строки 92–96

```
94 Объявляет — const FGuid Guid = Item->GetGuid();
95 Возвращает FText::FromString(Guid.ToString(EGuidFormats::DigitsWithHyphensInParentheses))
```

<a id="sym-109591"></a>

## UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 111 · function

```
void UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 111–114

```
113 Вызывает SCameraObjectInterfaceParameterTableRowBase<UCameraObjectInterfaceBlendableParameter>::Construct(Args, OwnerTable)
```

<a id="sym-109592"></a>

## UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::GenerateWidgetForColumn

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 118 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 118–140

```
120 Если (InColumnName == SCameraObjectInterfaceParametersPanel::ParameterTypeColumn)
122   Объявляет — TSharedRef<FGameplayCamerasEditorStyle> GameplayCamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
124   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_CameraNodeK2>();
126   Возвращает SNew(SBox) .MinDesiredWidth(125.f) .Padding(this, &SCameraObjectInterfaceBlendableParameterTableRow::GetPinTypeSelectorPadding) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateSP(this, &SCameraObjectInterfaceBlendableParameterTableRow::GetPinTypeTreeInfos)) .OnPinTypeChanged(this, &SCameraObjectInterfaceBlendableParameterTableRow::OnBlendableParameterPinTypeChanged) .TargetPinType(this, &SCameraObjectInterfaceBlendableParameterTableRow::GetBlendableParameterPinType) .ReadOnly(this, &SCameraObjectInterfaceBlendableParameterTableRow::IsPinTypeSelectorReadOnly) .Schema(K2Schema) .bAllowArrays(false) ]
139 Возвращает SCameraObjectInterfaceParameterTableRowBase<UCameraObjectInterfaceBlendableParameter>::GenerateWidgetForColumn(InColumnName)
```

<a id="sym-109593"></a>

## UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::GetPinTypeSelectorPadding

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 142 · function

```
FMargin UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::GetPinTypeSelectorPadding() const
```

AST · строки 142–146

```
145 Возвращает IsHovered() ? FMargin(0) : FMargin(7, 0)
```

<a id="sym-109594"></a>

## UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::GetPinTypeTreeInfos

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 148 · function

```
void UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::GetPinTypeTreeInfos(TArray<FPinTypeTreeItem> & TypeTree,ETypeTreeFilter TypeTreeFilter) const
```

AST · строки 148–193

```
150 Операция — using FPinTypeTreeInfo = UEdGraphSchema_K2::FPinTypeTreeInfo;
152 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_CameraNodeK2>();
154 Вызывает TypeTree.Reset()
156 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::GetCategoryText(UEdGraphSchema_K2::PC_Boolean, true), UEdGraphSchema_K2::PC_Boolean, K2Schema, LOCTEXT("BooleanType", "True or false value")))
157 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::GetCategoryText(UEdGraphSchema_K2::PC_Int, true), UEdGraphSchema_K2::PC_Int, K2Schema, LOCTEXT("IntegerType", "Integer number")))
158 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::GetCategoryText(UEdGraphSchema_K2::PC_Float, true), UEdGraphSchema_K2::PC_Float, K2Schema, LOCTEXT("FloatType", "Floating point number")))
159 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::GetCategoryText(UEdGraphSchema_K2::PC_Double, true), UEdGraphSchema_K2::PC_Double, K2Schema, LOCTEXT("DoubleType", "Double precision floating point number")))
161 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TVariantStructure<FVector2f>::Get(), LOCTEXT("Vector2fType", "A 2D vector")))
162 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TBaseStructure<FVector2D>::Get(), LOCTEXT("Vector2dType", "A double precision 2D vector")))
163 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TVariantStructure<FVector3f>::Get(), LOCTEXT("Vector3fType", "A 3D vector")))
164 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TBaseStructure<FVector>::Get(), LOCTEXT("Vector3dType", "A double precision 3D vector")))
165 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TVariantStructure<FVector4f>::Get(), LOCTEXT("Vector4fType", "A 4D vector")))
166 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TBaseStructure<FVector4>::Get(), LOCTEXT("Vector4dType", "A double precision 4D vector")))
167 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TVariantStructure<FRotator3f>::Get(), LOCTEXT("Rotator3fType", "A 3D rotation")))
168 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TBaseStructure<FRotator>::Get(), LOCTEXT("Rotator3dType", "A double precision 3D rotation")))
169 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TVariantStructure<FTransform3f>::Get(), LOCTEXT("Transform3fType", "A 3D transformation")))
170 Вызывает TypeTree.Add(MakeShared<FPinTypeTreeInfo>(UEdGraphSchema_K2::PC_Struct, TBaseStructure<FTransform>::Get(), LOCTEXT("Transform3dType", "A double precision 3D transformation")))
172 Объявляет — TSharedPtr<FPinTypeTreeInfo> Structs = MakeShared<FPinTypeTreeInfo>( LOCTEXT("BlendableStructPinTypeLabel", "Blendable Structures"), UEdGraphSchema_K2::PC_Struct, K2Schema, LOCTEXT("BlendableStructPinTypeToolTip", "Blendable structure types"), true);
178 Объявляет — IGameplayCamerasModule& GameplayCamerasModule = IGameplayCamerasModule::Get();
179 Перебор — for (const FBlendableStructInfo& BlendableStruct : GameplayCamerasModule.GetBlendableStructs())
181   Если (const UScriptStruct* StructType = BlendableStruct.StructType)
183     Вызывает Structs->Children.Add( MakeShared<UEdGraphSchema_K2::FPinTypeTreeInfo>( UEdGraphSchema_K2::PC_Struct, const_cast<UScriptStruct*>(StructType), StructType->GetToolTipText(), false, (uint8)EObjectReferenceType::NotAnObject))
192 Вызывает TypeTree.Add(Structs)
```

<a id="sym-109595"></a>

## UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::GetBlendableParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 195 · function

```
FEdGraphPinType UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::GetBlendableParameterPinType() const
```

AST · строки 195–199

```
197 Возвращает FCameraVariablePinTypeHelper::GetPinType( Item->VariableType, Item->BlendableStructType.Get())
```

<a id="sym-109596"></a>

## UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::OnBlendableParameterPinTypeChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 201 · function

```
void UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::OnBlendableParameterPinTypeChanged(const FEdGraphPinType & PinType)
```

AST · строки 201–282

```
203 Объявляет — bool bIsValidType = true;
204 Объявляет — ECameraVariableType NewParameterType = ECameraVariableType::Boolean;
206 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
208   Записывает в NewParameterType значение ECameraVariableType::Boolean
210 Иначе
210   Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Int)
212     Записывает в NewParameterType значение ECameraVariableType::Integer32
214   Иначе
214     Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Float)
216       Записывает в NewParameterType значение ECameraVariableType::Float
218     Иначе
218       Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Double)
220         Записывает в NewParameterType значение ECameraVariableType::Double
222       Иначе
222         Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
224           Объявляет — const UObject* TypeObject = PinType.PinSubCategoryObject.Get();
225           Если (TypeObject == TVariantStructure<FVector2f>::Get())
227             Записывает в NewParameterType значение ECameraVariableType::Vector2f
229           Иначе
229             Если (TypeObject == TBaseStructure<FVector2D>::Get())
231               Записывает в NewParameterType значение ECameraVariableType::Vector2d
233             Иначе
233               Если (TypeObject == TVariantStructure<FVector3f>::Get())
235                 Записывает в NewParameterType значение ECameraVariableType::Vector3f
237               Иначе
237                 Если (TypeObject == TBaseStructure<FVector>::Get())
239                   Записывает в NewParameterType значение ECameraVariableType::Vector3d
241                 Иначе
241                   Если (TypeObject == TVariantStructure<FVector4f>::Get())
243                     Записывает в NewParameterType значение ECameraVariableType::Vector4f
245                   Иначе
245                     Если (TypeObject == TBaseStructure<FVector4>::Get())
247                       Записывает в NewParameterType значение ECameraVariableType::Vector4d
249                     Иначе
249                       Если (TypeObject == TVariantStructure<FRotator3f>::Get())
251                         Записывает в NewParameterType значение ECameraVariableType::Rotator3f
253                       Иначе
253                         Если (TypeObject == TBaseStructure<FRotator>::Get())
255                           Записывает в NewParameterType значение ECameraVariableType::Rotator3d
257                         Иначе
257                           Если (TypeObject == TVariantStructure<FTransform3f>::Get())
259                             Записывает в NewParameterType значение ECameraVariableType::Transform3f
261                           Иначе
261                             Если (TypeObject == TBaseStructure<FTransform>::Get())
263                               Записывает в NewParameterType значение ECameraVariableType::Transform3d
265                             Иначе
267                               Записывает в bIsValidType значение false
270         Иначе
272           Записывает в bIsValidType значение false
275 Если (ensure(bIsValidType) && Item->VariableType != NewParameterType)
277   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeBlendableParameterType", "Change Blendable Parameter Type"));
279   Вызывает Item->Modify()
280   Записывает в Item->VariableType значение NewParameterType
```

<a id="sym-109597"></a>

## UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::IsPinTypeSelectorReadOnly

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 284 · function

```
bool UE::Cameras::SCameraObjectInterfaceBlendableParameterTableRow::IsPinTypeSelectorReadOnly() const
```

AST · строки 284–287

```
286 Возвращает !IsHovered()
```

<a id="sym-109598"></a>

## UE::Cameras::FDataParameterPinTypeSelectorFilter::ShouldShowPinTypeTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 292 · function

```
bool UE::Cameras::FDataParameterPinTypeSelectorFilter::ShouldShowPinTypeTreeItem(FPinTypeTreeItem InItem) const
```

AST · строки 292–330

```
295 Объявляет — FEdGraphPinType PinType = InItem->GetPinType(false);
296 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Boolean || PinType.PinCategory == UEdGraphSchema_K2::PC_Int || PinType.PinCategory == UEdGraphSchema_K2::PC_Int64 || PinType.PinCategory == UEdGraphSchema_K2::PC_Float || PinType.PinCategory == UEdGraphSchema_K2::PC_Double || PinType.PinCategory == UEdGraphSchema_K2::PC_Real)
303   Возвращает false
306 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Byte && PinType.PinSubCategoryObject == nullptr)
308   Возвращает false
311 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
313   Объявляет — const UObject* TypeObject = PinType.PinSubCategoryObject.Get();
314   Если (TypeObject == TVariantStructure<FVector2f>::Get() || TypeObject == TBaseStructure<FVector2D>::Get() || TypeObject == TVariantStructure<FVector3f>::Get() || TypeObject == TBaseStructure<FVector>::Get() || TypeObject == TVariantStructure<FVector4f>::Get() || TypeObject == TBaseStructure<FVector4>::Get() || TypeObject == TVariantStructure<FRotator3f>::Get() || TypeObject == TBaseStructure<FRotator>::Get() || TypeObject == TVariantStructure<FTransform3f>::Get() || TypeObject == TBaseStructure<FTransform>::Get())
325     Возвращает false
329 Возвращает true
```

<a id="sym-109599"></a>

## UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::GenerateWidgetForColumn

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 340 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 340–364

```
342 Если (InColumnName == SCameraObjectInterfaceParametersPanel::ParameterTypeColumn)
344   Объявляет — TSharedRef<FGameplayCamerasEditorStyle> GameplayCamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
346   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_CameraNodeK2>();
347   Объявляет — TArray<TSharedPtr<IPinTypeSelectorFilter>> PinTypeSelectorFilters{ MakeShared<FDataParameterPinTypeSelectorFilter>() };
349   Возвращает SNew(SBox) .MinDesiredWidth(125.f) .Padding(this, &SCameraObjectInterfaceDataParameterTableRow::GetPinTypeSelectorPadding) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(K2Schema, &UEdGraphSchema_K2::GetVariableTypeTree)) .OnPinTypeChanged(this, &SCameraObjectInterfaceDataParameterTableRow::OnDataParameterPinTypeChanged) .TargetPinType(this, &SCameraObjectInterfaceDataParameterTableRow::GetDataParameterPinType) .ReadOnly(this, &SCameraObjectInterfaceDataParameterTableRow::IsPinTypeSelectorReadOnly) .Schema(K2Schema) .CustomFilters(PinTypeSelectorFilters) .bAllowArrays(true) ]
363 Возвращает SCameraObjectInterfaceParameterTableRowBase<UCameraObjectInterfaceDataParameter>::GenerateWidgetForColumn(InColumnName)
```

<a id="sym-109600"></a>

## UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::GetPinTypeSelectorPadding

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 366 · function

```
FMargin UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::GetPinTypeSelectorPadding() const
```

AST · строки 366–370

```
369 Возвращает IsHovered() ? FMargin(0) : FMargin(7, 0)
```

<a id="sym-109601"></a>

## UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::GetDataParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 372 · function

```
FEdGraphPinType UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::GetDataParameterPinType() const
```

AST · строки 372–376

```
374 Возвращает FCameraContextDataPinTypeHelper::GetPinType( Item->DataType, Item->DataContainerType, Item->DataTypeObject.Get())
```

<a id="sym-109602"></a>

## UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::OnDataParameterPinTypeChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 378 · function

```
void UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::OnDataParameterPinTypeChanged(const FEdGraphPinType & PinType)
```

AST · строки 378–442

```
380 Объявляет — bool bIsValidType = true;
381 Объявляет — ECameraContextDataType NewDataType = ECameraContextDataType::Name;
382 Объявляет — ECameraContextDataContainerType NewDataContainerType = ECameraContextDataContainerType::None;
383 Объявляет — const UObject* NewDataTypeObject = PinType.PinSubCategoryObject.Get();
385 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Name)
387   Записывает в NewDataType значение ECameraContextDataType::Name
389 Иначе
389   Если (PinType.PinCategory == UEdGraphSchema_K2::PC_String)
391     Записывает в NewDataType значение ECameraContextDataType::String
393   Иначе
393     Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Enum)
395       Записывает в NewDataType значение ECameraContextDataType::Enum
397     Иначе
397       Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Byte && PinType.PinSubCategoryObject != nullptr && PinType.PinSubCategoryObject->IsA<UEnum>())
400         Записывает в NewDataType значение ECameraContextDataType::Enum
402       Иначе
402         Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
404           Записывает в NewDataType значение ECameraContextDataType::Struct
406         Иначе
406           Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
408             Записывает в NewDataType значение ECameraContextDataType::Object
410           Иначе
410             Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Class)
412               Записывает в NewDataType значение ECameraContextDataType::Class
414             Иначе
416               Записывает в bIsValidType значение false
419 Выбор ветви — switch (PinType.ContainerType)
421   Ветка EPinContainerType::None
422     Записывает в NewDataContainerType значение ECameraContextDataContainerType::None
423     Выходит из ближайшего цикла или switch — break;
424   Ветка EPinContainerType::Array
425     Записывает в NewDataContainerType значение ECameraContextDataContainerType::Array
426     Выходит из ближайшего цикла или switch — break;
427   Ветка default
428     Записывает в bIsValidType значение false
429     Выходит из ближайшего цикла или switch — break;
432 Если (ensure(bIsValidType) && (NewDataType != Item->DataType || NewDataContainerType != Item->DataContainerType || NewDataTypeObject != Item->DataTypeObject))
434   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeDataParameterType", "Change Data Parameter Type"));
436   Вызывает Item->Modify()
438   Записывает в Item->DataType значение NewDataType
439   Записывает в Item->DataContainerType значение NewDataContainerType
440   Записывает в Item->DataTypeObject значение NewDataTypeObject
```

<a id="sym-109603"></a>

## UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::IsPinTypeSelectorReadOnly

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 444 · function

```
bool UE::Cameras::SCameraObjectInterfaceDataParameterTableRow::IsPinTypeSelectorReadOnly() const
```

AST · строки 444–447

```
446 Возвращает !IsHovered()
```

<a id="sym-109604"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 453 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::Construct(const FArguments & Args,FCameraObjectInterfaceParametersToolkit * OwnerToolkit)
```

AST · строки 453–621

```
455 Записывает в CameraObject значение OwnerToolkit->GetCameraObject()
456 Вызывает CameraObject->EventHandlers.Register(EventHandler, this)
458 Записывает в Toolkit значение OwnerToolkit
460 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Vertical) // The blendable parameters panel. +SSplitter::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(3, 5)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(5.f) [ SNew(SRichTextBlock) .Text(LOCTEXT("BlendableParametersPanelTitle", "Blendable Parameters")) .TransformPolicy(ETextTransformPolicy::ToUpper) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("AddBlendableToolTip", "Add a blendable parameter")) .OnClicked(this, &SCameraObjectInterfaceParametersPanel::OnAddBlendableParameter) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("RemoveBlendableToolTip", "Removes the selected blendable parameter(s)")) .OnClicked(this, &SCameraObjectInterfaceParametersPanel::OnDeleteSelectedBlendableParameter) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.MinusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(BlendableParametersListView, SListView<TObjectPtr<UCameraObjectInterfaceBlendableParameter>>) .ListItemsSource(&CameraObject->Interface.BlendableParameters) .OnGenerateRow(this, &SCameraObjectInterfaceParametersPanel::OnGenerateBlendableParameterRow) .OnSelectionChanged(this, &SCameraObjectInterfaceParametersPanel::OnBlendableSelectionChanged) .OnContextMenuOpening(this, &SCameraObjectInterfaceParametersPanel::OnBlendableParameterContextMenuOpening) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(ParameterTypeColumn) .FillWidth(0.3f) .DefaultLabel(LOCTEXT("ParameterTypeColumnLabel", "Type")) +SHeaderRow::Column(ParameterNameColumn) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("ParameterNameColumnLabel", "Name")) ) ] ] // The data parameters panel. +SSplitter::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(3, 5)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(5.f) [ SNew(SRichTextBlock) .Text(LOCTEXT("DataParametersPanelTitle", "Data Parameters")) .TransformPolicy(ETextTransformPolicy::ToUpper) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("AddDataParameterToolTip", "Add a data parameter")) .OnClicked(this, &SCameraObjectInterfaceParametersPanel::OnAddDataParameter) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("RemoveDataParameterToolTip", "Removes the selected data parameter(s)")) .OnClicked(this, &SCameraObjectInterfaceParametersPanel::OnDeleteSelectedDataParameter) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.MinusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(DataParametersListView, SListView<TObjectPtr<UCameraObjectInterfaceDataParameter>>) .ListItemsSource(&CameraObject->Interface.DataParameters) .OnGenerateRow(this, &SCameraObjectInterfaceParametersPanel::OnGenerateDataParameterRow) .OnSelectionChanged(this, &SCameraObjectInterfaceParametersPanel::OnDataParameterSelectionChanged) .OnContextMenuOpening(this, &SCameraObjectInterfaceParametersPanel::OnDataParameterContextMenuOpening) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(ParameterTypeColumn) .FillWidth(0.3f) .DefaultLabel(LOCTEXT("ParameterTypeColumnLabel", "Type")) +SHeaderRow::Column(ParameterNameColumn) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("ParameterNameColumnLabel", "Name")) ) ] ] ]
```

<a id="sym-109605"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::RequestListRefresh

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 623 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::RequestListRefresh()
```

Выполняет присваивание bListRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 623–626

```
625 Записывает в bListRefreshRequested значение true
```

<a id="sym-109606"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::RenameSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 628 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::RenameSelectedParameter()
```

AST · строки 628–638

```
630 Если (BlendableParametersListView->HasKeyboardFocus())
632   Вызывает OnRenameSelectedBlendableParameter()
634 Иначе
634   Если (DataParametersListView->HasKeyboardFocus())
636     Вызывает OnRenameSelectedDataParameter()
```

<a id="sym-109607"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::DeleteSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 640 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::DeleteSelectedParameter()
```

AST · строки 640–650

```
642 Если (BlendableParametersListView->HasKeyboardFocus())
644   Вызывает OnDeleteSelectedBlendableParameter()
646 Иначе
646   Если (DataParametersListView->HasKeyboardFocus())
648     Вызывает OnDeleteSelectedDataParameter()
```

<a id="sym-109608"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 652 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 652–663

```
654 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
656 Если (bListRefreshRequested)
658   Записывает в bListRefreshRequested значение false
660   Вызывает BlendableParametersListView->RequestListRefresh()
661   Вызывает DataParametersListView->RequestListRefresh()
```

<a id="sym-109609"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnGenerateBlendableParameterRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 665 · function

```
TSharedRef<ITableRow> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnGenerateBlendableParameterRow(TObjectPtr<UCameraObjectInterfaceBlendableParameter> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 665–669

```
667 Возвращает SNew(SCameraObjectInterfaceBlendableParameterTableRow, OwnerTable) .Item(Item)
```

<a id="sym-109610"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnGenerateDataParameterRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 671 · function

```
TSharedRef<ITableRow> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnGenerateDataParameterRow(TObjectPtr<UCameraObjectInterfaceDataParameter> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 671–675

```
673 Возвращает SNew(SCameraObjectInterfaceDataParameterTableRow, OwnerTable) .Item(Item)
```

<a id="sym-109611"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnBlendableSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 677 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnBlendableSelectionChanged(TObjectPtr<UCameraObjectInterfaceBlendableParameter> Item,ESelectInfo::Type Type)
```

AST · строки 677–680

```
679 Вызывает Toolkit->OnInterfaceParameterSelected().Broadcast(Item)
```

<a id="sym-109612"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDataParameterSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 682 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDataParameterSelectionChanged(TObjectPtr<UCameraObjectInterfaceDataParameter> Item,ESelectInfo::Type Type)
```

AST · строки 682–685

```
684 Вызывает Toolkit->OnInterfaceParameterSelected().Broadcast(Item)
```

<a id="sym-109613"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnBlendableParameterContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 687 · function

```
TSharedPtr<SWidget> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnBlendableParameterContextMenuOpening()
```

AST · строки 687–695

```
689 Объявляет — TArray<TObjectPtr<UCameraObjectInterfaceBlendableParameter>> SelectedItems = BlendableParametersListView->GetSelectedItems();
690 Если (SelectedItems.Num() > 0)
692   Возвращает OnInterfaceParameterContextMenuOpening(BlendableParametersListView, SelectedItems[0])
694 Возвращает nullptr
```

<a id="sym-109614"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDataParameterContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 697 · function

```
TSharedPtr<SWidget> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDataParameterContextMenuOpening()
```

AST · строки 697–705

```
699 Объявляет — TArray<TObjectPtr<UCameraObjectInterfaceDataParameter>> SelectedItems = DataParametersListView->GetSelectedItems();
700 Если (SelectedItems.Num() > 0)
702   Возвращает OnInterfaceParameterContextMenuOpening(DataParametersListView, SelectedItems[0])
704 Возвращает nullptr
```

<a id="sym-109615"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnSearchInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 707 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnSearchInterfaceParameter(TObjectPtr<UCameraObjectInterfaceParameterBase> Item)
```

AST · строки 707–710

```
709 Вызывает Toolkit->OnSearchInterfaceParameterNodes().Broadcast(Item)
```

<a id="sym-109616"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnInterfaceParameterContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 713 · function

```
TSharedPtr<SWidget> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnInterfaceParameterContextMenuOpening(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView,TObjectPtr<ItemType> Item)
```

AST · строки 713–745

```
716 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
718 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("InterfaceParameterActionsSection", "Actions"))
720 Объявляет — TObjectPtr<UCameraObjectInterfaceParameterBase> ItemBase(Item);
721 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SearchInterfaceParameterNodes", "Find References"), LOCTEXT("SearchInterfaceParameterNodesToolTip", "Find references to this interface parameter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), FExecuteAction::CreateSP(this, &SCameraObjectInterfaceParametersPanel::OnSearchInterfaceParameter, ItemBase))
727 Вызывает MenuBuilder.EndSection()
729 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("InterfaceParameterEditSection", "Edit Interface Parameter"))
731 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameInterfaceParameter", "Rename"), LOCTEXT("RenameInterfaceParameterToolTip", "Renames this interface parameter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"), FExecuteAction::CreateSP(this, &SCameraObjectInterfaceParametersPanel::OnRenameInterfaceParameter, ListView, Item))
736 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteInterfaceParameter", "Delete"), LOCTEXT("DeleteInterfaceParameterToolTip", "Deletes this interface parameter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FExecuteAction::CreateSP(this, &SCameraObjectInterfaceParametersPanel::OnDeleteInterfaceParameter, ListView, Item))
742 Вызывает MenuBuilder.EndSection()
744 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-109617"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 748 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameInterfaceParameter(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView,TObjectPtr<ItemType> Item)
```

AST · строки 748–760

```
751 Объявляет — TSharedPtr<ITableRow> RowWidget = ListView->WidgetFromItem(Item);
752 Если (!ensure(RowWidget))
754   Завершает вызов без значения
757 Объявляет — TSharedPtr<SCameraObjectInterfaceParameterTableRowBase<ItemType>> TypedRowWidget = StaticCastSharedPtr<SCameraObjectInterfaceParameterTableRowBase<ItemType>>(RowWidget);
759 Вызывает TypedRowWidget->EnterNameEditingMode()
```

<a id="sym-109618"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 763 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteInterfaceParameter(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView,TObjectPtr<ItemType> Item)
```

AST · строки 763–784

```
766 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveInterfaceParameter", "Remove Interface Parameter"));
768 Вызывает CameraObject->Modify()
770 Если (std::is_same_v<ItemType, UCameraObjectInterfaceBlendableParameter>)
772   Объявляет — const int32 NumRemoved = CameraObject->Interface.BlendableParameters.Remove(Item);
773   Вызывает ensure(NumRemoved == 1)
775 Иначе
775   Если (std::is_same_v<ItemType, UCameraObjectInterfaceDataParameter>)
777     Объявляет — const int32 NumRemoved = CameraObject->Interface.DataParameters.Remove(Item);
778     Вызывает ensure(NumRemoved == 1)
781 Вызывает CameraObject->EventHandlers.Notify(&ICameraObjectEventHandler::OnCameraObjectInterfaceChanged)
783 Вызывает ListView->RequestListRefresh()
```

<a id="sym-109619"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 787 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedInterfaceParameter(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView)
```

AST · строки 787–794

```
789 Объявляет — TArray<TObjectPtr<ItemType>> SelectedItems = ListView->GetSelectedItems();
790 Если (SelectedItems.Num() > 0)
792   Вызывает OnRenameInterfaceParameter(ListView, SelectedItems[0])
```

<a id="sym-109620"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 797 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedInterfaceParameter(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView)
```

AST · строки 797–826

```
799 Объявляет — TArray<TObjectPtr<ItemType>> SelectedItems = ListView->GetSelectedItems();
800 Если (SelectedItems.IsEmpty())
802   Завершает вызов без значения
805 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveInterfaceParameter", "Remove Interface Parameter"));
807 Вызывает CameraObject->Modify()
809 Перебор — for (TObjectPtr<ItemType> Item : SelectedItems)
811   Если (std::is_same_v<ItemType, UCameraObjectInterfaceBlendableParameter>)
813     Объявляет — const int32 NumRemoved = CameraObject->Interface.BlendableParameters.Remove(Item);
814     Вызывает ensure(NumRemoved == 1)
816   Иначе
816     Если (std::is_same_v<ItemType, UCameraObjectInterfaceDataParameter>)
818       Объявляет — const int32 NumRemoved = CameraObject->Interface.DataParameters.Remove(Item);
819       Вызывает ensure(NumRemoved == 1)
823 Вызывает CameraObject->EventHandlers.Notify(&ICameraObjectEventHandler::OnCameraObjectInterfaceChanged)
825 Вызывает ListView->RequestListRefresh()
```

<a id="sym-109621"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnAddBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 828 · function

```
FReply UE::Cameras::SCameraObjectInterfaceParametersPanel::OnAddBlendableParameter()
```

AST · строки 828–840

```
830 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddBlendableParameter", "Add Blendable Parameter"));
832 Объявляет — UCameraObjectInterfaceBlendableParameter* NewBlendableParameter = NewObject<UCameraObjectInterfaceBlendableParameter>(CameraObject, NAME_None, RF_Transactional);
833 Записывает в NewBlendableParameter->InterfaceParameterName значение GetNewParameterName()
835 Вызывает CameraObject->Modify()
836 Вызывает CameraObject->Interface.BlendableParameters.Add(NewBlendableParameter)
837 Вызывает CameraObject->EventHandlers.Notify(&ICameraObjectEventHandler::OnCameraObjectInterfaceChanged)
839 Возвращает FReply::Handled()
```

<a id="sym-109622"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnAddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 842 · function

```
FReply UE::Cameras::SCameraObjectInterfaceParametersPanel::OnAddDataParameter()
```

AST · строки 842–854

```
844 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddDataParameter", "Add Data Parameter"));
846 Объявляет — UCameraObjectInterfaceDataParameter* NewDataParameter = NewObject<UCameraObjectInterfaceDataParameter>(CameraObject, NAME_None, RF_Transactional);
847 Записывает в NewDataParameter->InterfaceParameterName значение GetNewParameterName()
849 Вызывает CameraObject->Modify()
850 Вызывает CameraObject->Interface.DataParameters.Add(NewDataParameter)
851 Вызывает CameraObject->EventHandlers.Notify(&ICameraObjectEventHandler::OnCameraObjectInterfaceChanged)
853 Возвращает FReply::Handled()
```

<a id="sym-109623"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 856 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedBlendableParameter()
```

Передаёт управление OnRenameSelectedInterfaceParameter с аргументами BlendableParametersListView. Сам вызов записан как отдельная инструкция.

AST · строки 856–859

```
858 Вызывает OnRenameSelectedInterfaceParameter(BlendableParametersListView)
```

<a id="sym-109624"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 861 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedDataParameter()
```

Передаёт управление OnRenameSelectedInterfaceParameter с аргументами DataParametersListView. Сам вызов записан как отдельная инструкция.

AST · строки 861–864

```
863 Вызывает OnRenameSelectedInterfaceParameter(DataParametersListView)
```

<a id="sym-109625"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 866 · function

```
FReply UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedBlendableParameter()
```

AST · строки 866–870

```
868 Вызывает OnDeleteSelectedInterfaceParameter(BlendableParametersListView)
869 Возвращает FReply::Handled()
```

<a id="sym-109626"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 872 · function

```
FReply UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedDataParameter()
```

AST · строки 872–876

```
874 Вызывает OnDeleteSelectedInterfaceParameter(DataParametersListView)
875 Возвращает FReply::Handled()
```

<a id="sym-109627"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::GetNewParameterName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 878 · function

```
FString UE::Cameras::SCameraObjectInterfaceParametersPanel::GetNewParameterName() const
```

AST · строки 878–906

```
880 Объявляет — static const FString BaseNewParameterName(TEXT("NewParameter"));
882 Объявляет — int32 NameIndex = 0;
883 Объявляет — bool bFoundUniqueName = false;
884 Объявляет — FString NewParameterName(BaseNewParameterName);
886 Объявляет — TArray<UCameraObjectInterfaceParameterBase*> AllParameters;
887 Вызывает AllParameters.Append(CameraObject->Interface.BlendableParameters)
888 Вызывает AllParameters.Append(CameraObject->Interface.DataParameters)
890 Цикл с условием — while (!bFoundUniqueName)
892   Объявляет — const bool bFoundConflict = AllParameters.ContainsByPredicate( [&NewParameterName](const UCameraObjectInterfaceParameterBase* Item) { return Item->InterfaceParameterName == NewParameterName; });
897   Записывает в bFoundUniqueName значение !bFoundConflict
898   Если (bFoundConflict)
900     Операция — ++NameIndex
901     Записывает в NewParameterName значение FString::Printf(TEXT("%s_%d"), *BaseNewParameterName, NameIndex)
905 Возвращает NewParameterName
```

<a id="sym-109628"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::GetNewParameterName::__anon7761bb4a0202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 894 · function

```
UE::Cameras::SCameraObjectInterfaceParametersPanel::GetNewParameterName::__anon7761bb4a0202(const UCameraObjectInterfaceParameterBase* Item)
```

Лямбда AST · строки 894–896

```
893 Захват лямбды — [&NewParameterName]
895 Возвращает Item->InterfaceParameterName == NewParameterName
```

<a id="sym-109629"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnCameraObjectInterfaceChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraObjectInterfaceParametersPanel.cpp, строка 908 · function

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnCameraObjectInterfaceChanged()
```

Выполняет присваивание bListRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 908–911

```
910 Записывает в bListRefreshRequested значение true
```

<a id="sym-109630"></a>

## UE::Cameras::SCameraRigAssetEditor::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 22 · function

```
void UE::Cameras::SCameraRigAssetEditor::Construct(const FArguments & InArgs)
```

AST · строки 22–39

```
24 Записывает в CameraRigAsset значение InArgs._CameraRigAsset
25 Записывает в DetailsView значение InArgs._DetailsView
26 Записывает в AssetEditorToolkit значение InArgs._AssetEditorToolkit
28 Записывает в CurrentMode значение ECameraRigAssetEditorMode::NodeGraph
30 Вызывает CreateGraphEditors()
32 Операция — ChildSlot [ SAssignNew(BoxPanel, SBox) [ NodeGraphEditor.ToSharedRef() ] ]
```

<a id="sym-109631"></a>

## UE::Cameras::SCameraRigAssetEditor::~SCameraRigAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 41 · function

```
UE::Cameras::SCameraRigAssetEditor::~SCameraRigAssetEditor()
```

AST · строки 41–47

```
43 Если (!GExitPurge)
45   Вызывает DiscardGraphEditors()
```

<a id="sym-109632"></a>

## UE::Cameras::SCameraRigAssetEditor::SetCameraRigAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 49 · function

```
void UE::Cameras::SCameraRigAssetEditor::SetCameraRigAsset(UCameraRigAsset * InCameraRig)
```

AST · строки 49–61

```
51 Если (CameraRigAsset != InCameraRig)
53   Вызывает DiscardGraphEditors()
55   Записывает в CameraRigAsset значение InCameraRig
57   Вызывает CreateGraphEditors()
59   Вызывает SetEditorModeImpl(CurrentMode, true)
```

<a id="sym-109633"></a>

## UE::Cameras::SCameraRigAssetEditor::CreateGraphEditors

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 63 · function

```
void UE::Cameras::SCameraRigAssetEditor::CreateGraphEditors()
```

AST · строки 63–67

```
65 Вызывает CreateNodeGraphEditor()
66 Вызывает CreateTransitionGraphEditor()
```

<a id="sym-109634"></a>

## UE::Cameras::SCameraRigAssetEditor::CreateNodeGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 69 · function

```
void UE::Cameras::SCameraRigAssetEditor::CreateNodeGraphEditor()
```

AST · строки 69–93

```
71 Объявляет — UClass* SchemaClass = UCameraRigCameraNodeGraphSchema::StaticClass();
72 Объявляет — UCameraRigCameraNodeGraphSchema* DefaultSchemaObject = Cast<UCameraRigCameraNodeGraphSchema>(SchemaClass->GetDefaultObject());
73 Объявляет — FObjectTreeGraphConfig GraphConfig = DefaultSchemaObject->BuildGraphConfig();
75 Записывает в NodeGraph значение NewObject<UObjectTreeGraph>(GetTransientPackage(), NAME_None, RF_Transactional | RF_Standalone)
76 Записывает в NodeGraph->Schema значение SchemaClass
77 Вызывает NodeGraph->Reset(CameraRigAsset, GraphConfig)
79 Записывает в NodeGraphChangedHandle значение NodeGraph->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this, &SCameraRigAssetEditor::OnGraphChanged))
82 Объявляет — FGraphAppearanceInfo Appearance;
83 Записывает в Appearance.CornerText значение LOCTEXT("CameraRigGraphText", "CAMERA NODES")
85 Записывает в NodeGraphEditor значение SNew(SCameraNodeGraphEditor) .Appearance(Appearance) .DetailsView(DetailsView) .GraphTitle(this, &SCameraRigAssetEditor::GetCameraRigAssetName, NodeGraph.Get()) .IsEnabled(this, &SCameraRigAssetEditor::IsGraphEditorEnabled) .GraphToEdit(NodeGraph) .AssetEditorToolkit(AssetEditorToolkit)
92 Вызывает NodeGraphEditor->RegisterEditor()
```

<a id="sym-109635"></a>

## UE::Cameras::SCameraRigAssetEditor::CreateTransitionGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 95 · function

```
void UE::Cameras::SCameraRigAssetEditor::CreateTransitionGraphEditor()
```

AST · строки 95–119

```
97 Объявляет — UClass* SchemaClass = UCameraRigTransitionGraphSchema::StaticClass();
98 Объявляет — UCameraRigTransitionGraphSchema* DefaultSchemaObject = Cast<UCameraRigTransitionGraphSchema>(SchemaClass->GetDefaultObject());
99 Объявляет — FObjectTreeGraphConfig GraphConfig = DefaultSchemaObject->BuildGraphConfig();
101 Записывает в TransitionGraph значение NewObject<UObjectTreeGraph>(GetTransientPackage(), NAME_None, RF_Transactional | RF_Standalone)
102 Записывает в TransitionGraph->Schema значение SchemaClass
103 Вызывает TransitionGraph->Reset(CameraRigAsset, GraphConfig)
105 Записывает в TransitionGraphChangedHandle значение TransitionGraph->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this, &SCameraRigAssetEditor::OnGraphChanged))
108 Объявляет — FGraphAppearanceInfo Appearance;
109 Записывает в Appearance.CornerText значение LOCTEXT("TransitionGraphText", "TRANSITIONS")
111 Записывает в TransitionGraphEditor значение SNew(SObjectTreeGraphEditor) .Appearance(Appearance) .DetailsView(DetailsView) .GraphTitle(this, &SCameraRigAssetEditor::GetCameraRigAssetName, TransitionGraph.Get()) .IsEnabled(this, &SCameraRigAssetEditor::IsGraphEditorEnabled) .GraphToEdit(TransitionGraph) .AssetEditorToolkit(AssetEditorToolkit)
118 Вызывает TransitionGraphEditor->RegisterEditor()
```

<a id="sym-109636"></a>

## UE::Cameras::SCameraRigAssetEditor::DiscardGraphEditors

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 121 · function

```
void UE::Cameras::SCameraRigAssetEditor::DiscardGraphEditors()
```

AST · строки 121–151

```
123 Объявляет — TArray<TTuple<UObjectTreeGraph*, FDelegateHandle>> Graphs { { NodeGraph, NodeGraphChangedHandle }, { TransitionGraph, TransitionGraphChangedHandle } };
128 Перебор — for (auto& Pair : Graphs)
130   Операция — UObjectTreeGraph* Graph(Pair.Key)
131   Объявляет — FDelegateHandle GraphChangedHandle(Pair.Value);
132   Если (Graph)
134     Вызывает Graph->RemoveFromRoot()
136     Если (GraphChangedHandle.IsValid())
138       Вызывает Graph->RemoveOnGraphChangedHandler(GraphChangedHandle)
143 Вызывает NodeGraphEditor->UnregisterEditor()
144 Вызывает TransitionGraphEditor->UnregisterEditor()
146 Вызывает NodeGraphChangedHandle.Reset()
147 Вызывает TransitionGraphChangedHandle.Reset()
```

<a id="sym-109637"></a>

## UE::Cameras::SCameraRigAssetEditor::GetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 153 · function

```
ECameraRigAssetEditorMode UE::Cameras::SCameraRigAssetEditor::GetEditorMode() const
```

AST · строки 153–156

```
155 Возвращает CurrentMode
```

<a id="sym-109638"></a>

## UE::Cameras::SCameraRigAssetEditor::IsEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 158 · function

```
bool UE::Cameras::SCameraRigAssetEditor::IsEditorMode(ECameraRigAssetEditorMode InMode) const
```

Результат определяет оператор == для левого операнда CurrentMode и правого операнда InMode.

AST · строки 158–161

```
160 Возвращает CurrentMode == InMode
```

<a id="sym-109639"></a>

## UE::Cameras::SCameraRigAssetEditor::SetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 163 · function

```
void UE::Cameras::SCameraRigAssetEditor::SetEditorMode(ECameraRigAssetEditorMode InMode)
```

Передаёт управление SetEditorModeImpl с аргументами InMode, false. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает SetEditorModeImpl(InMode, false)
```

<a id="sym-109640"></a>

## UE::Cameras::SCameraRigAssetEditor::SetEditorModeImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 168 · function

```
void UE::Cameras::SCameraRigAssetEditor::SetEditorModeImpl(ECameraRigAssetEditorMode InMode,bool bForceSet)
```

AST · строки 168–188

```
170 Если (bForceSet || InMode != CurrentMode)
172   Объявляет — TSharedPtr<SObjectTreeGraphEditor> CurrentGraphEditor;
173   Выбор ветви — switch(InMode)
175     Ветка ECameraRigAssetEditorMode::NodeGraph
176     Ветка default
177       Записывает в CurrentGraphEditor значение NodeGraphEditor
178       Выходит из ближайшего цикла или switch — break;
179     Ветка ECameraRigAssetEditorMode::TransitionGraph
180       Записывает в CurrentGraphEditor значение TransitionGraphEditor
181       Выходит из ближайшего цикла или switch — break;
184   Вызывает BoxPanel->SetContent(CurrentGraphEditor.ToSharedRef())
185   Вызывает CurrentGraphEditor->ResyncDetailsView()
186   Записывает в CurrentMode значение InMode
```

<a id="sym-109641"></a>

## UE::Cameras::SCameraRigAssetEditor::GetGraphs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 190 · function

```
void UE::Cameras::SCameraRigAssetEditor::GetGraphs(TArray<UEdGraph * > & OutGraphs) const
```

AST · строки 190–194

```
192 Вызывает OutGraphs.Add(NodeGraph)
193 Вызывает OutGraphs.Add(TransitionGraph)
```

<a id="sym-109642"></a>

## UE::Cameras::SCameraRigAssetEditor::GetFocusedGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 196 · function

```
UEdGraph * UE::Cameras::SCameraRigAssetEditor::GetFocusedGraph() const
```

AST · строки 196–208

```
198 Выбор ветви — switch (CurrentMode)
200   Ветка ECameraRigAssetEditorMode::NodeGraph
201     Возвращает NodeGraph
202   Ветка ECameraRigAssetEditorMode::TransitionGraph
203     Возвращает TransitionGraph
204   Ветка default
205     Вызывает ensure(false)
206     Возвращает nullptr
```

<a id="sym-109643"></a>

## UE::Cameras::SCameraRigAssetEditor::GetFocusedGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 210 · function

```
const FObjectTreeGraphConfig & UE::Cameras::SCameraRigAssetEditor::GetFocusedGraphConfig() const
```

Границы Ctags · строки 210–224

```
212 Объявляет — static const FObjectTreeGraphConfig DefaultConfig;
214 Выбор ветви — switch (CurrentMode)
216   Ветка ECameraRigAssetEditorMode::NodeGraph
217     Возвращает NodeGraph->GetConfig()
218   Ветка ECameraRigAssetEditorMode::TransitionGraph
219     Возвращает TransitionGraph->GetConfig()
220   Ветка default
221     Вызывает ensure(false)
222     Возвращает DefaultConfig
```

<a id="sym-109644"></a>

## UE::Cameras::SCameraRigAssetEditor::FocusHome

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 226 · function

```
void UE::Cameras::SCameraRigAssetEditor::FocusHome()
```

Передаёт управление FindAndJumpToObjectNode с аргументами CameraRigAsset, CurrentMode. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает FindAndJumpToObjectNode(CameraRigAsset, CurrentMode)
```

<a id="sym-109645"></a>

## UE::Cameras::SCameraRigAssetEditor::JumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 231 · function

```
bool UE::Cameras::SCameraRigAssetEditor::JumpToNode(UEdGraphNode * InNode,FName InPinName)
```

AST · строки 231–247

```
233 Объявляет — UEdGraph* OwningGraph = InNode->GetGraph();
234 Если (OwningGraph == NodeGraph)
236   Вызывает SetEditorMode(ECameraRigAssetEditorMode::NodeGraph)
237   Вызывает NodeGraphEditor->JumpToNode(InNode, InPinName)
238   Возвращает true
240 Иначе
240   Если (OwningGraph == TransitionGraph)
242     Вызывает SetEditorMode(ECameraRigAssetEditorMode::TransitionGraph)
243     Вызывает TransitionGraphEditor->JumpToNode(InNode, InPinName)
244     Возвращает true
246 Возвращает false
```

<a id="sym-109646"></a>

## UE::Cameras::SCameraRigAssetEditor::FindAndJumpToObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 249 · function

```
bool UE::Cameras::SCameraRigAssetEditor::FindAndJumpToObjectNode(UObject * InObject)
```

AST · строки 249–262

```
251 Если (FindAndJumpToObjectNode(InObject, ECameraRigAssetEditorMode::NodeGraph))
253   Вызывает SetEditorMode(ECameraRigAssetEditorMode::NodeGraph)
254   Возвращает true
256 Если (FindAndJumpToObjectNode(InObject, ECameraRigAssetEditorMode::TransitionGraph))
258   Вызывает SetEditorMode(ECameraRigAssetEditorMode::TransitionGraph)
259   Возвращает true
261 Возвращает false
```

<a id="sym-109647"></a>

## UE::Cameras::SCameraRigAssetEditor::FindAndJumpToObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 264 · function

```
bool UE::Cameras::SCameraRigAssetEditor::FindAndJumpToObjectNode(UObject * InObject,ECameraRigAssetEditorMode InEditorMode)
```

AST · строки 264–289

```
266 Объявляет — UObjectTreeGraph* FocusGraph = nullptr;
267 Объявляет — TSharedPtr<SObjectTreeGraphEditor> FocusGraphEditor = nullptr;
269 Выбор ветви — switch (InEditorMode)
271   Ветка ECameraRigAssetEditorMode::NodeGraph
272     Записывает в FocusGraph значение NodeGraph
273     Записывает в FocusGraphEditor значение NodeGraphEditor
274     Выходит из ближайшего цикла или switch — break;
275   Ветка ECameraRigAssetEditorMode::TransitionGraph
276     Записывает в FocusGraph значение TransitionGraph
277     Записывает в FocusGraphEditor значение TransitionGraphEditor
280 Если (FocusGraph && FocusGraphEditor)
282   Если (UObjectTreeGraphNode* NodeGraphObjectNode = FocusGraph->FindObjectNode(InObject))
284     Вызывает FocusGraphEditor->JumpToNode(NodeGraphObjectNode)
285     Возвращает true
288 Возвращает false
```

<a id="sym-109648"></a>

## UE::Cameras::SCameraRigAssetEditor::GetCameraRigAssetName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 291 · function

```
FText UE::Cameras::SCameraRigAssetEditor::GetCameraRigAssetName(UObjectTreeGraph * ForGraph) const
```

AST · строки 291–299

```
293 Если (CameraRigAsset && ForGraph)
295   Объявляет — const FObjectTreeGraphConfig& GraphConfig = ForGraph->GetConfig();
296   Возвращает GraphConfig.GetDisplayNameText(CameraRigAsset)
298 Возвращает LOCTEXT("NoCameraRig", "No Camera Rig")
```

<a id="sym-109649"></a>

## UE::Cameras::SCameraRigAssetEditor::IsGraphEditorEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 301 · function

```
bool UE::Cameras::SCameraRigAssetEditor::IsGraphEditorEnabled() const
```

Результат определяет оператор != для левого операнда CameraRigAsset и правого операнда nullptr.

AST · строки 301–304

```
303 Возвращает CameraRigAsset != nullptr
```

<a id="sym-109650"></a>

## UE::Cameras::SCameraRigAssetEditor::OnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 306 · function

```
void UE::Cameras::SCameraRigAssetEditor::OnGraphChanged(const FEdGraphEditAction & InEditAction)
```

Передаёт управление OnAnyGraphChanged.Broadcast с аргументами InEditAction. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает OnAnyGraphChanged.Broadcast(InEditAction)
```

<a id="sym-109651"></a>

## UE::Cameras::SCameraRigAssetEditor::AddOnAnyGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 311 · function

```
FDelegateHandle UE::Cameras::SCameraRigAssetEditor::AddOnAnyGraphChanged(FOnGraphChanged::FDelegate InAddDelegate)
```

Возвращает результат OnAnyGraphChanged.Add с аргументами InAddDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает OnAnyGraphChanged.Add(InAddDelegate)
```

<a id="sym-109652"></a>

## UE::Cameras::SCameraRigAssetEditor::RemoveOnAnyGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 316 · function

```
void UE::Cameras::SCameraRigAssetEditor::RemoveOnAnyGraphChanged(FDelegateHandle InDelegateHandle)
```

AST · строки 316–322

```
318 Если (InDelegateHandle.IsValid())
320   Вызывает OnAnyGraphChanged.Remove(InDelegateHandle)
```

<a id="sym-109653"></a>

## UE::Cameras::SCameraRigAssetEditor::RemoveOnAnyGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigAssetEditor.cpp, строка 324 · function

```
void UE::Cameras::SCameraRigAssetEditor::RemoveOnAnyGraphChanged(FDelegateUserObjectConst InUserObject)
```

Передаёт управление OnAnyGraphChanged.RemoveAll с аргументами InUserObject. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает OnAnyGraphChanged.RemoveAll(InUserObject)
```

<a id="sym-109654"></a>

## UE::Cameras::SCameraRigTransitionEditor::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 23 · function

```
void UE::Cameras::SCameraRigTransitionEditor::Construct(const FArguments & InArgs)
```

AST · строки 23–40

```
25 Записывает в TransitionOwner значение InArgs._TransitionOwner
26 Записывает в TransitionGraphSchemaClass значение InArgs._TransitionGraphSchemaClass
27 Записывает в DetailsView значение InArgs._DetailsView
28 Записывает в AssetEditorToolkit значение InArgs._AssetEditorToolkit
29 Записывает в TransitionGraphEditorAppearance значение InArgs._TransitionGraphEditorAppearance
31 Вызывает CreateTransitionGraphEditor()
33 Операция — ChildSlot [ SAssignNew(BoxPanel, SBox) [ TransitionGraphEditor.ToSharedRef() ] ]
```

<a id="sym-109655"></a>

## UE::Cameras::SCameraRigTransitionEditor::~SCameraRigTransitionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 42 · function

```
UE::Cameras::SCameraRigTransitionEditor::~SCameraRigTransitionEditor()
```

AST · строки 42–48

```
44 Если (!GExitPurge)
46   Вызывает DiscardTransitionGraphEditor()
```

<a id="sym-109656"></a>

## UE::Cameras::SCameraRigTransitionEditor::SetTransitionOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 50 · function

```
void UE::Cameras::SCameraRigTransitionEditor::SetTransitionOwner(UObject * InTransitionOwner)
```

AST · строки 50–63

```
52 Если (TransitionOwner != InTransitionOwner)
54   Вызывает DiscardTransitionGraphEditor()
56   Записывает в TransitionOwner значение InTransitionOwner
58   Вызывает CreateTransitionGraphEditor()
60   Вызывает BoxPanel->SetContent(TransitionGraphEditor.ToSharedRef())
61   Вызывает TransitionGraphEditor->ResyncDetailsView()
```

<a id="sym-109657"></a>

## UE::Cameras::SCameraRigTransitionEditor::CreateTransitionGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 65 · function

```
void UE::Cameras::SCameraRigTransitionEditor::CreateTransitionGraphEditor()
```

AST · строки 65–91

```
67 Объявляет — UCameraRigTransitionGraphSchemaBase* DefaultSchemaObject = Cast<UCameraRigTransitionGraphSchemaBase>(TransitionGraphSchemaClass->GetDefaultObject());
68 Объявляет — FObjectTreeGraphConfig GraphConfig = DefaultSchemaObject->BuildGraphConfig();
70 Записывает в TransitionGraph значение NewObject<UObjectTreeGraph>(GetTransientPackage(), NAME_None, RF_Transactional | RF_Standalone)
71 Записывает в TransitionGraph->Schema значение TransitionGraphSchemaClass
72 Вызывает TransitionGraph->Reset(TransitionOwner, GraphConfig)
74 Записывает в TransitionGraphChangedHandle значение TransitionGraph->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this, &SCameraRigTransitionEditor::OnGraphChanged))
77 Объявляет — FGraphAppearanceInfo Appearance;
78 Записывает в Appearance.CornerText значение LOCTEXT("TransitionGraphText", "TRANSITIONS")
79 Если (TransitionGraphEditorAppearance.IsSet())
81   Записывает в Appearance значение TransitionGraphEditorAppearance.Get()
84 Записывает в TransitionGraphEditor значение SNew(SObjectTreeGraphEditor) .Appearance(Appearance) .DetailsView(DetailsView) .GraphTitle(this, &SCameraRigTransitionEditor::GetTransitionOwnerName) .GraphToEdit(TransitionGraph) .AssetEditorToolkit(AssetEditorToolkit)
90 Вызывает TransitionGraphEditor->RegisterEditor()
```

<a id="sym-109658"></a>

## UE::Cameras::SCameraRigTransitionEditor::DiscardTransitionGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 93 · function

```
void UE::Cameras::SCameraRigTransitionEditor::DiscardTransitionGraphEditor()
```

AST · строки 93–111

```
95 Если (TransitionGraph)
97   Вызывает TransitionGraph->RemoveFromRoot()
99   Если (TransitionGraphChangedHandle.IsValid())
101     Вызывает TransitionGraph->RemoveOnGraphChangedHandler(TransitionGraphChangedHandle)
105 Вызывает TransitionGraphEditor->UnregisterEditor()
106 Записывает в TransitionGraph значение nullptr
107 Вызывает TransitionGraphChangedHandle.Reset()
```

<a id="sym-109659"></a>

## UE::Cameras::SCameraRigTransitionEditor::OnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 113 · function

```
void UE::Cameras::SCameraRigTransitionEditor::OnGraphChanged(const FEdGraphEditAction & InEditAction)
```

Передаёт управление OnTransitionGraphChanged.Broadcast с аргументами InEditAction. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает OnTransitionGraphChanged.Broadcast(InEditAction)
```

<a id="sym-109660"></a>

## UE::Cameras::SCameraRigTransitionEditor::AddOnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 118 · function

```
FDelegateHandle UE::Cameras::SCameraRigTransitionEditor::AddOnGraphChanged(FOnGraphChanged::FDelegate InAddDelegate)
```

Возвращает результат OnTransitionGraphChanged.Add с аргументами InAddDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает OnTransitionGraphChanged.Add(InAddDelegate)
```

<a id="sym-109661"></a>

## UE::Cameras::SCameraRigTransitionEditor::RemoveOnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 123 · function

```
void UE::Cameras::SCameraRigTransitionEditor::RemoveOnGraphChanged(FDelegateHandle InDelegateHandle)
```

Передаёт управление OnTransitionGraphChanged.Remove с аргументами InDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает OnTransitionGraphChanged.Remove(InDelegateHandle)
```

<a id="sym-109662"></a>

## UE::Cameras::SCameraRigTransitionEditor::RemoveOnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 128 · function

```
void UE::Cameras::SCameraRigTransitionEditor::RemoveOnGraphChanged(FDelegateUserObjectConst InUserObject)
```

Передаёт управление OnTransitionGraphChanged.RemoveAll с аргументами InUserObject. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает OnTransitionGraphChanged.RemoveAll(InUserObject)
```

<a id="sym-109663"></a>

## UE::Cameras::SCameraRigTransitionEditor::GetTransitionGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 133 · function

```
UEdGraph * UE::Cameras::SCameraRigTransitionEditor::GetTransitionGraph() const
```

AST · строки 133–136

```
135 Возвращает TransitionGraph
```

<a id="sym-109664"></a>

## UE::Cameras::SCameraRigTransitionEditor::GetTransitionGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 138 · function

```
const FObjectTreeGraphConfig & UE::Cameras::SCameraRigTransitionEditor::GetTransitionGraphConfig() const
```

Возвращает результат TransitionGraph->GetConfig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–141

```
140 Возвращает TransitionGraph->GetConfig()
```

<a id="sym-109665"></a>

## UE::Cameras::SCameraRigTransitionEditor::FocusHome

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 143 · function

```
void UE::Cameras::SCameraRigTransitionEditor::FocusHome()
```

AST · строки 143–149

```
145 Если (UObjectTreeGraphNode* RootObjectNode = TransitionGraph->GetRootObjectNode())
147   Вызывает JumpToNode(RootObjectNode)
```

<a id="sym-109666"></a>

## UE::Cameras::SCameraRigTransitionEditor::JumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 151 · function

```
void UE::Cameras::SCameraRigTransitionEditor::JumpToNode(UEdGraphNode * InGraphNode,FName InPinName)
```

AST · строки 151–157

```
153 Если (InGraphNode)
155   Вызывает TransitionGraphEditor->JumpToNode(InGraphNode, InPinName)
```

<a id="sym-109667"></a>

## UE::Cameras::SCameraRigTransitionEditor::FindAndJumpToObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 159 · function

```
bool UE::Cameras::SCameraRigTransitionEditor::FindAndJumpToObjectNode(UObject * InObject)
```

AST · строки 159–167

```
161 Если (UObjectTreeGraphNode* NodeGraphObjectNode = TransitionGraph->FindObjectNode(InObject))
163   Вызывает TransitionGraphEditor->JumpToNode(NodeGraphObjectNode)
164   Возвращает true
166 Возвращает false
```

<a id="sym-109668"></a>

## UE::Cameras::SCameraRigTransitionEditor::GetTransitionOwnerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraRigTransitionEditor.cpp, строка 169 · function

```
FText UE::Cameras::SCameraRigTransitionEditor::GetTransitionOwnerName() const
```

AST · строки 169–177

```
171 Если (TransitionOwner && TransitionGraph)
173   Объявляет — const FObjectTreeGraphConfig& GraphConfig = TransitionGraph->GetConfig();
174   Возвращает GraphConfig.GetDisplayNameText(TransitionOwner)
176 Возвращает LOCTEXT("NoTransitionOwner", "No Transition Owner")
```

<a id="sym-109669"></a>

## UE::Cameras::SCameraVariableCollectionListRow::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 30 · function

```
UE::Cameras::SCameraVariableCollectionListRow::SLATE_BEGIN_ARGS(SCameraVariableCollectionListRow)
```

AST · строки 30–32

```
31 Инициализирует — : _CameraVariable(nullptr)
32 Пустое тело функции.
```

<a id="sym-109670"></a>

## UE::Cameras::SCameraVariableCollectionListRow::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 34 · prototype

```
UE::Cameras::SCameraVariableCollectionListRow::SLATE_ARGUMENT(UCameraVariableAsset *,CameraVariable)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The camera variable corresponding to this entry.
```

<a id="sym-109671"></a>

## UE::Cameras::SCameraVariableCollectionListRow::EnterNameEditingMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 41 · prototype

```
void UE::Cameras::SCameraVariableCollectionListRow::EnterNameEditingMode(FSimpleDelegate InOnTextCommitted)
```

[Разбор связанной реализации](symbols-0110.md#sym-109679)

<a id="sym-109672"></a>

## UE::Cameras::SCameraVariableCollectionListRow::GenerateWidgetForColumn

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 45 · prototype

```
TSharedRef<SWidget> UE::Cameras::SCameraVariableCollectionListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109680)

<a id="sym-109673"></a>

## UE::Cameras::SCameraVariableCollectionListRow::GetVariableName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 49 · prototype

```
FText UE::Cameras::SCameraVariableCollectionListRow::GetVariableName() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109681)

<a id="sym-109674"></a>

## UE::Cameras::SCameraVariableCollectionListRow::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 50 · prototype

```
FText UE::Cameras::SCameraVariableCollectionListRow::GetVariableType() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109682)

<a id="sym-109675"></a>

## UE::Cameras::SCameraVariableCollectionListRow::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 51 · prototype

```
FText UE::Cameras::SCameraVariableCollectionListRow::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109683)

<a id="sym-109676"></a>

## UE::Cameras::SCameraVariableCollectionListRow::OnVerifyVariableNameChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 53 · prototype

```
bool UE::Cameras::SCameraVariableCollectionListRow::OnVerifyVariableNameChanged(const FText & Text,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0110.md#sym-109684)

<a id="sym-109677"></a>

## UE::Cameras::SCameraVariableCollectionListRow::OnVariableNameCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 54 · prototype

```
void UE::Cameras::SCameraVariableCollectionListRow::OnVariableNameCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0110.md#sym-109685)

<a id="sym-109678"></a>

## UE::Cameras::SCameraVariableCollectionListRow::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 66 · function

```
void UE::Cameras::SCameraVariableCollectionListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 66–74

```
68 Записывает в CameraVariable значение InArgs._CameraVariable
69 Записывает в HighlightText значение InArgs._HighlightText
71 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments().Padding(1.0f), OwnerTableView)
```

<a id="sym-109679"></a>

## UE::Cameras::SCameraVariableCollectionListRow::EnterNameEditingMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 76 · function

```
void UE::Cameras::SCameraVariableCollectionListRow::EnterNameEditingMode(FSimpleDelegate InOnTextCommitted)
```

AST · строки 76–80

```
78 Записывает в OnTextComitted значение InOnTextCommitted
79 Вызывает EditableTextBlock->EnterEditingMode()
```

<a id="sym-109680"></a>

## UE::Cameras::SCameraVariableCollectionListRow::GenerateWidgetForColumn

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 82 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraVariableCollectionListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 82–131

```
84 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> CamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
86 Если (ColumnName == TEXT("VariableName"))
88   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f) .VAlign(VAlign_Center) [ SAssignNew(EditableTextBlock, SInlineEditableTextBlock) .Style(CamerasEditorStyle, "CameraVariableCollectionEditor.Entry.Name") .Text(this, &SCameraVariableCollectionListRow::GetVariableName) .OnTextCommitted(this, &SCameraVariableCollectionListRow::OnVariableNameCommitted) .OnVerifyTextChanged(this, &SCameraVariableCollectionListRow::OnVerifyVariableNameChanged) .HighlightText(HighlightText) .IsSelected(this, &FSuperRowType::IsSelectedExclusively) ]
103 Иначе
103   Если (ColumnName == TEXT("VariableType"))
105     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(CamerasEditorStyle, "CameraVariableCollectionEditor.Entry.Type") .Text(this, &SCameraVariableCollectionListRow::GetVariableType) .HighlightText(HighlightText) ]
117   Иначе
117     Если (ColumnName == TEXT("DefaultValue"))
119       Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(CamerasEditorStyle, "CameraVariableCollectionEditor.Entry.Value") .Text(this, &SCameraVariableCollectionListRow::GetDefaultValue) ]
130 Возвращает SNullWidget::NullWidget
```

<a id="sym-109681"></a>

## UE::Cameras::SCameraVariableCollectionListRow::GetVariableName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 133 · function

```
FText UE::Cameras::SCameraVariableCollectionListRow::GetVariableName() const
```

AST · строки 133–138

```
135 Возвращает CameraVariable->DisplayName.IsEmpty() ? FText::FromName(CameraVariable->GetFName()) : FText::FromString(CameraVariable->DisplayName)
```

<a id="sym-109682"></a>

## UE::Cameras::SCameraVariableCollectionListRow::GetVariableType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 140 · function

```
FText UE::Cameras::SCameraVariableCollectionListRow::GetVariableType() const
```

AST · строки 140–145

```
142 Объявляет — FString ClassName = CameraVariable->GetClass()->GetName();
143 Вызывает ClassName.RemoveFromEnd(TEXT("CameraVariable"))
144 Возвращает FText::FromString(ClassName)
```

<a id="sym-109683"></a>

## UE::Cameras::SCameraVariableCollectionListRow::GetDefaultValue

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 147 · function

```
FText UE::Cameras::SCameraVariableCollectionListRow::GetDefaultValue() const
```

AST · строки 147–150

```
149 Возвращает FText::FromString(CameraVariable->FormatDefaultValue())
```

<a id="sym-109684"></a>

## UE::Cameras::SCameraVariableCollectionListRow::OnVerifyVariableNameChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 152 · function

```
bool UE::Cameras::SCameraVariableCollectionListRow::OnVerifyVariableNameChanged(const FText & Text,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–155

```
154 Возвращает true
```

<a id="sym-109685"></a>

## UE::Cameras::SCameraVariableCollectionListRow::OnVariableNameCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 157 · function

```
void UE::Cameras::SCameraVariableCollectionListRow::OnVariableNameCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 157–173

```
159 Если (CameraVariable)
161   Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameCameraVariable", "Rename camera variable"));
163   Объявляет — const FString NewDisplayName = Text.ToString();
164   Вызывает CameraVariable->Modify()
165   Записывает в CameraVariable->DisplayName значение NewDisplayName
168 Если (OnTextComitted.IsBound())
170   Вызывает OnTextComitted.Execute()
171   Вызывает OnTextComitted.Unbind()
```

<a id="sym-109686"></a>

## UE::Cameras::SCameraVariableCollectionEditor::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 175 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::Construct(const FArguments & InArgs)
```

AST · строки 175–239

```
177 Записывает в VariableCollection значение InArgs._VariableCollection
179 Записывает в WeakDetailsView значение InArgs._DetailsView
181 Записывает в CommandList значение MakeShared<FUICommandList>()
182 Если (InArgs._AdditionalCommands)
184   Вызывает CommandList->Append(InArgs._AdditionalCommands.ToSharedRef())
187 Записывает в SearchTextFilter значение MakeShareable(new FEntryTextFilter( FEntryTextFilter::FItemToStringArray::CreateSP(this, &SCameraVariableCollectionEditor::GetEntryStrings)))
190 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.f) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search")) .OnTextChanged(this, &SCameraVariableCollectionEditor::OnSearchTextChanged) .OnTextCommitted(this, &SCameraVariableCollectionEditor::OnSearchTextCommitted) ] ] +SVerticalBox::Slot() .Padding(0, 3.f) [ SAssignNew(ListView, SListView<UCameraVariableAsset*>) .ListItemsSource(&FilteredItemSource) .OnGenerateRow(this, &SCameraVariableCollectionEditor::OnListGenerateRow) .OnSelectionChanged(this, &SCameraVariableCollectionEditor::OnListSectionChanged) .OnItemScrolledIntoView(this, &SCameraVariableCollectionEditor::OnListItemScrolledIntoView) .OnContextMenuOpening(this, &SCameraVariableCollectionEditor::OnListContextMenuOpening) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column("VariableName") .DefaultLabel(LOCTEXT("VariableNameColumn", "Variable Name")) .FillWidth(0.4f) +SHeaderRow::Column("VariableType") .DefaultLabel(LOCTEXT("VariableTypeColumn", "Variable Type")) .FillWidth(0.3f) +SHeaderRow::Column("DefaultValue") .DefaultLabel(LOCTEXT("DefaultValueColumn", "Default Value")) .FillWidth(0.3f) ) ] ]
236 Записывает в bUpdateFilteredItemSource значение true
238 Вызывает SetDetailsViewObject(nullptr)
```

<a id="sym-109687"></a>

## UE::Cameras::SCameraVariableCollectionEditor::~SCameraVariableCollectionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 241 · function

```
UE::Cameras::SCameraVariableCollectionEditor::~SCameraVariableCollectionEditor()
```

AST · строки 241–243

```
242 Пустое тело функции.
```

<a id="sym-109688"></a>

## UE::Cameras::SCameraVariableCollectionEditor::GetSelectedVariables

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 245 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::GetSelectedVariables(TArray<UCameraVariableAsset * > & OutSelection) const
```

Передаёт управление ListView->GetSelectedItems с аргументами OutSelection. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает ListView->GetSelectedItems(OutSelection)
```

<a id="sym-109689"></a>

## UE::Cameras::SCameraVariableCollectionEditor::SelectVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 250 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::SelectVariable(UCameraVariableAsset * InItem)
```

Передаёт управление ListView->SetSelection с аргументами InItem, ESelectInfo::Direct. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает ListView->SetSelection(InItem, ESelectInfo::Direct)
```

<a id="sym-109690"></a>

## UE::Cameras::SCameraVariableCollectionEditor::RequestRenameVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 255 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::RequestRenameVariable(UCameraVariableAsset * InItem,FSimpleDelegate InOnRenamedItem)
```

AST · строки 255–260

```
257 Записывает в bDeferredRequestRenameItem значение true
258 Записывает в OnDeferredRenamedItem значение InOnRenamedItem
259 Вызывает ListView->RequestScrollIntoView(InItem)
```

<a id="sym-109691"></a>

## UE::Cameras::SCameraVariableCollectionEditor::RequestRenameSelectedVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 262 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::RequestRenameSelectedVariable()
```

AST · строки 262–272

```
264 Объявляет — TArray<UCameraVariableAsset*> SelectedVariables = ListView->GetSelectedItems();
265 Если (SelectedVariables.IsEmpty())
267   Завершает вызов без значения
270 Записывает в bDeferredRequestRenameItem значение true
271 Вызывает ListView->RequestScrollIntoView(SelectedVariables[0])
```

<a id="sym-109692"></a>

## UE::Cameras::SCameraVariableCollectionEditor::RequestListRefresh

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 274 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::RequestListRefresh()
```

Выполняет присваивание bUpdateFilteredItemSource из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–277

```
276 Записывает в bUpdateFilteredItemSource значение true
```

<a id="sym-109693"></a>

## UE::Cameras::SCameraVariableCollectionEditor::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 279 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 279–289

```
281 Если (bUpdateFilteredItemSource)
283   Вызывает UpdateFilteredItemSource()
284   Вызывает ListView->RequestListRefresh()
286 Записывает в bUpdateFilteredItemSource значение false
288 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-109694"></a>

## UE::Cameras::SCameraVariableCollectionEditor::UpdateFilteredItemSource

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 291 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::UpdateFilteredItemSource()
```

AST · строки 291–309

```
293 Вызывает FilteredItemSource.Reset()
295 Если (!SearchTextFilter->GetRawFilterText().IsEmpty())
297   Перебор — for (UCameraVariableAsset* Item : VariableCollection->Variables)
299     Если (SearchTextFilter->PassesFilter(Item))
301       Вызывает FilteredItemSource.Add(Item)
305 Иначе
307   Записывает в FilteredItemSource значение VariableCollection->Variables
```

<a id="sym-109695"></a>

## UE::Cameras::SCameraVariableCollectionEditor::SetDetailsViewObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 311 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::SetDetailsViewObject(UObject * InObject) const
```

AST · строки 311–317

```
313 Если (TSharedPtr<IDetailsView> DetailsView = WeakDetailsView.Pin())
315   Вызывает DetailsView->SetObject(InObject)
```

<a id="sym-109696"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnListGenerateRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 319 · function

```
TSharedRef<ITableRow> UE::Cameras::SCameraVariableCollectionEditor::OnListGenerateRow(UCameraVariableAsset * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 319–324

```
321 Возвращает SNew(SCameraVariableCollectionListRow, OwnerTable) .CameraVariable(Item) .HighlightText(this, &SCameraVariableCollectionEditor::GetHighlightText)
```

<a id="sym-109697"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnListSectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 326 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::OnListSectionChanged(UCameraVariableAsset * Item,ESelectInfo::Type SelectInfo) const
```

Передаёт управление SetDetailsViewObject с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает SetDetailsViewObject(Item)
```

<a id="sym-109698"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnListItemScrolledIntoView

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 331 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::OnListItemScrolledIntoView(UCameraVariableAsset * Item,const TSharedPtr<ITableRow> & ItemWidget)
```

AST · строки 331–354

```
333 Если (bDeferredRequestRenameItem)
335   Записывает в bDeferredRequestRenameItem значение false
337   Объявляет — TSharedPtr<ITableRow> RowWidget = ListView->WidgetFromItem(Item);
338   Если (!ensure(RowWidget))
340     Завершает вызов без значения
343   Объявляет — TSharedPtr<SCameraVariableCollectionListRow> TypedRowWidget = StaticCastSharedPtr<SCameraVariableCollectionListRow>(RowWidget);
344   Если (!ensure(TypedRowWidget))
346     Завершает вызов без значения
349   Вызывает TypedRowWidget->EnterNameEditingMode(OnDeferredRenamedItem)
352   Вызывает OnDeferredRenamedItem.Unbind()
```

<a id="sym-109699"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnListContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 356 · function

```
TSharedPtr<SWidget> UE::Cameras::SCameraVariableCollectionEditor::OnListContextMenuOpening()
```

AST · строки 356–376

```
358 Объявляет — static const FName ContextMenuName("CameraVariableList.ContextMenu");
360 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
362 Если (!ToolMenus->IsMenuRegistered(ContextMenuName))
364   Объявляет — const FCameraVariableCollectionEditorCommands& Commands = FCameraVariableCollectionEditorCommands::Get();
366   Объявляет — UToolMenu* ContextMenu = ToolMenus->RegisterMenu(ContextMenuName, NAME_None, EMultiBoxType::Menu);
368   Объявляет — FToolMenuSection& Section = ContextMenu->AddSection("Actions");
369   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(Commands.RenameVariable))
370   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(Commands.DeleteVariable))
373 Объявляет — FToolMenuContext MenuContext;
374 Вызывает MenuContext.AppendCommandList(CommandList)
375 Возвращает ToolMenus->GenerateWidget(ContextMenuName, MenuContext)
```

<a id="sym-109700"></a>

## UE::Cameras::SCameraVariableCollectionEditor::GetEntryStrings

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 378 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::GetEntryStrings(const UCameraVariableAsset * InItem,TArray<FString> & OutStrings)
```

AST · строки 378–382

```
380 Вызывает OutStrings.Add(InItem->GetName())
381 Вызывает OutStrings.Add(InItem->GetClass()->GetName())
```

<a id="sym-109701"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnSearchTextChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 384 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 384–390

```
386 Вызывает SearchTextFilter->SetRawFilterText(InFilterText)
387 Вызывает SearchBox->SetError(SearchTextFilter->GetFilterErrorText())
389 Записывает в bUpdateFilteredItemSource значение true
```

<a id="sym-109702"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnSearchTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 392 · function

```
void UE::Cameras::SCameraVariableCollectionEditor::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

Передаёт управление OnSearchTextChanged с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает OnSearchTextChanged(InFilterText)
```

<a id="sym-109703"></a>

## UE::Cameras::SCameraVariableCollectionEditor::GetHighlightText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableCollectionEditor.cpp, строка 397 · function

```
FText UE::Cameras::SCameraVariableCollectionEditor::GetHighlightText() const
```

Возвращает результат SearchTextFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает SearchTextFilter->GetRawFilterText()
```

<a id="sym-109704"></a>

## UE::Cameras::SCameraVariableNameGraphPin::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 20 · function

```
void UE::Cameras::SCameraVariableNameGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 20–23

```
22 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-109705"></a>

## UE::Cameras::SCameraVariableNameGraphPin::GetDefaultValueWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraVariableNameGraphPin::GetDefaultValueWidget()
```

AST · строки 25–76

```
27 Если (!GraphPinObj)
29   Возвращает SNullWidget::NullWidget
32 Возвращает SNew(SHorizontalBox) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .MaxWidth(200.f) [ SAssignNew(CameraVariablePickerButton, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ContentPadding(FMargin(2.f, 2.f, 2.f, 1.f)) .ForegroundColor(this, &SCameraVariableNameGraphPin::OnGetComboForeground) .ButtonColorAndOpacity(this, &SCameraVariableNameGraphPin::OnGetWidgetBackground) .MenuPlacement(MenuPlacement_BelowAnchor) .IsEnabled(this, &SCameraVariableNameGraphPin::IsEditingEnabled) .ButtonContent() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .ColorAndOpacity(this, &SCameraVariableNameGraphPin::OnGetComboForeground) .Text(this, &SCameraVariableNameGraphPin::OnGetSelectedCameraVariableName) .ToolTipText(this, &SCameraVariableNameGraphPin::OnGetCameraVariablePickerToolTipText) ] .OnGetMenuContent(this, &SCameraVariableNameGraphPin::OnBuildCameraVariablePicker) ] // Reset button +SHorizontalBox::Slot() .AutoWidth() .Padding(1,0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ButtonColorAndOpacity(this, &SCameraVariableNameGraphPin::OnGetWidgetBackground) .OnClicked(this, &SCameraVariableNameGraphPin::OnResetButtonClicked) .ContentPadding(1.f) .ToolTipText(LOCTEXT("ResetButtonToolTip", "Reset the camera rig reference.")) .IsEnabled(this, &SGraphPin::IsEditingEnabled) [ SNew(SImage) .ColorAndOpacity(this, &SCameraVariableNameGraphPin::OnGetWidgetForeground) .Image(FAppStyle::GetBrush(TEXT("Icons.CircleArrowLeft"))) ] ]
```

<a id="sym-109706"></a>

## UE::Cameras::SCameraVariableNameGraphPin::DoesWidgetHandleSettingEditingEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 78 · function

```
bool UE::Cameras::SCameraVariableNameGraphPin::DoesWidgetHandleSettingEditingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-109707"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetComboForeground

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 83 · function

```
FSlateColor UE::Cameras::SCameraVariableNameGraphPin::OnGetComboForeground() const
```

AST · строки 83–87

```
85 Объявляет — float Alpha = (IsHovered() || bOnlyShowDefaultValue) ? ActiveComboAlpha : InactiveComboAlpha;
86 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-109708"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetWidgetForeground

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 89 · function

```
FSlateColor UE::Cameras::SCameraVariableNameGraphPin::OnGetWidgetForeground() const
```

AST · строки 89–93

```
91 Объявляет — float Alpha = (IsHovered() || bOnlyShowDefaultValue) ? ActivePinForegroundAlpha : InactivePinForegroundAlpha;
92 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-109709"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetWidgetBackground

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 95 · function

```
FSlateColor UE::Cameras::SCameraVariableNameGraphPin::OnGetWidgetBackground() const
```

AST · строки 95–99

```
97 Объявляет — float Alpha = (IsHovered() || bOnlyShowDefaultValue) ? ActivePinBackgroundAlpha : InactivePinBackgroundAlpha;
98 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-109710"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetSelectedCameraVariableName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 101 · function

```
FText UE::Cameras::SCameraVariableNameGraphPin::OnGetSelectedCameraVariableName() const
```

AST · строки 101–116

```
103 Объявляет — FText Value;
104 Если (GraphPinObj != nullptr)
106   Если (const UCameraVariableAsset* CameraVariable = Cast<const UCameraVariableAsset>(GraphPinObj->DefaultObject))
108     Записывает в Value значение FText::FromString(CameraVariable->GetDisplayName())
111 Если (Value.IsEmpty())
113   Возвращает LOCTEXT("DefaultComboText", "Select Camera Variable")
115 Возвращает Value
```

<a id="sym-109711"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetCameraVariablePickerToolTipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 118 · function

```
FText UE::Cameras::SCameraVariableNameGraphPin::OnGetCameraVariablePickerToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ComboToolTipText", "The name of the camera variable.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает LOCTEXT("ComboToolTipText", "The name of the camera variable.")
```

<a id="sym-109712"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnBuildCameraVariablePicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 123 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraVariableNameGraphPin::OnBuildCameraVariablePicker() const
```

AST · строки 123–146

```
125 Объявляет — FCameraVariablePickerConfig CameraVariablePickerConfig;
126 Записывает в CameraVariablePickerConfig.CameraAssetViewType значение EAssetViewType::List
127 Записывает в CameraVariablePickerConfig.CameraVariableCollectionSaveSettingsName значение TEXT("CameraVariableNameGraphPinAssetPicker")
128 Записывает в CameraVariablePickerConfig.OnCameraVariableSelected значение FOnCameraVariableSelected::CreateSP( this, &SCameraVariableNameGraphPin::OnPickerAssetSelected)
132 Если (GraphPinObj)
134   Объявляет — UClass* VariableClass = Cast<UClass>(GraphPinObj->PinType.PinSubCategoryObject);
135   Записывает в CameraVariablePickerConfig.CameraVariableClass значение VariableClass
137   Объявляет — UCameraVariableAsset* DefaultCameraVariable = Cast<UCameraVariableAsset>(GraphPinObj->DefaultObject);
138   Если (DefaultCameraVariable)
140     Записывает в CameraVariablePickerConfig.InitialCameraVariableSelection значение DefaultCameraVariable
144 Объявляет — IGameplayCamerasEditorModule& CamerasEditorModule = IGameplayCamerasEditorModule::Get();
145 Возвращает CamerasEditorModule.CreateCameraVariablePicker(CameraVariablePickerConfig)
```

<a id="sym-109713"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnPickerAssetSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 148 · function

```
void UE::Cameras::SCameraVariableNameGraphPin::OnPickerAssetSelected(UCameraVariableAsset * SelectedItem) const
```

AST · строки 148–155

```
150 Если (SelectedItem)
152   Вызывает CameraVariablePickerButton->SetIsOpen(false)
153   Вызывает SetCameraVariable(SelectedItem)
```

<a id="sym-109714"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnResetButtonClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 157 · function

```
FReply UE::Cameras::SCameraVariableNameGraphPin::OnResetButtonClicked()
```

AST · строки 157–162

```
159 Вызывает CameraVariablePickerButton->SetIsOpen(false)
160 Вызывает SetCameraVariable(nullptr)
161 Возвращает FReply::Handled()
```

<a id="sym-109715"></a>

## UE::Cameras::SCameraVariableNameGraphPin::SetCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariableNameGraphPin.cpp, строка 164 · function

```
void UE::Cameras::SCameraVariableNameGraphPin::SetCameraVariable(UCameraVariableAsset * SelectedCameraVariable) const
```

AST · строки 164–170

```
166 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeObjectPinValue", "Change Object Pin Value"));
168 Вызывает GraphPinObj->Modify()
169 Вызывает GraphPinObj->GetSchema()->TrySetDefaultObject(*GraphPinObj, SelectedCameraVariable)
```

<a id="sym-109716"></a>

## UE::Cameras::SCameraVariablePicker::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.cpp, строка 14 · function

```
void UE::Cameras::SCameraVariablePicker::Construct(const FArguments & InArgs)
```

AST · строки 14–69

```
16 Объявляет — const FCameraVariablePickerConfig& PickerConfig = InArgs._CameraVariablePickerConfig;
18 Записывает в VariableClass значение PickerConfig.CameraVariableClass
19 Записывает в OnCameraVariableSelected значение PickerConfig.OnCameraVariableSelected
21 Операция — ChildSlot [ SNew(SBox) .HeightOverride(400) .WidthOverride(350) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SVerticalBox) // Camera variable collection asset picker. +SVerticalBox::Slot() .FillHeight(0.55f) [ BuildVariableCollectionAssetPicker(PickerConfig) ] // Camera variable list. +SVerticalBox::Slot() .FillHeight(0.45f) .Padding(0.f, 3.f) [ SAssignNew(CameraVariableListView, SListView<UCameraVariableAsset*>) .ListItemsSource(&CameraVariableItemsSource) .OnGenerateRow(this, &SCameraVariablePicker::OnVariableListGenerateRow) .OnSelectionChanged(this, &SCameraVariablePicker::OnVariableListSelectionChanged) ] // Number of items in the camera variable list. +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(8, 5) [ SNew(STextBlock) .Text(this, &SCameraVariablePicker::GetCameraVariableCountText) ] ] ] ] ]
65 Если (PickerConfig.InitialCameraVariableSelection)
67   Вызывает SetupInitialSelections(PickerConfig.InitialCameraVariableSelection)
```

<a id="sym-109717"></a>

## UE::Cameras::SCameraVariablePicker::SetupInitialSelections

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.cpp, строка 71 · function

```
void UE::Cameras::SCameraVariablePicker::SetupInitialSelections(UCameraVariableAsset * InSelectedCameraVariable)
```

AST · строки 71–83

```
73 Объявляет — UCameraVariableCollection* InitialVariableCollection = nullptr;
74 Если (InSelectedCameraVariable)
76   Записывает в InitialVariableCollection значение InSelectedCameraVariable->GetTypedOuter<UCameraVariableCollection>()
79 Вызывает UpdateVariableListItemsSource(InitialVariableCollection)
81 Вызывает CameraVariableListView->SetSelection(InSelectedCameraVariable)
82 Вызывает CameraVariableListView->RequestScrollIntoView(InSelectedCameraVariable)
```

<a id="sym-109718"></a>

## UE::Cameras::SCameraVariablePicker::BuildVariableCollectionAssetPicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.cpp, строка 85 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraVariablePicker::BuildVariableCollectionAssetPicker(const FCameraVariablePickerConfig & InPickerConfig)
```

AST · строки 85–114

```
87 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
89 Объявляет — FAssetPickerConfig AssetPickerConfig;
91 Объявляет — FARFilter ARFilter;
92 Вызывает ARFilter.ClassPaths.Add(FTopLevelAssetPath(UCameraVariableCollection::StaticClass()->GetPathName()))
94 Объявляет — FAssetData InitialVariableCollection = InPickerConfig.InitialCameraVariableCollectionSelection;
95 Если (InPickerConfig.InitialCameraVariableSelection)
97   Записывает в InitialVariableCollection значение InPickerConfig.InitialCameraVariableSelection->GetTypedOuter<UCameraVariableCollection>()
100 Записывает в AssetPickerConfig.bAllowDragging значение false
101 Записывает в AssetPickerConfig.bCanShowClasses значение false
102 Записывает в AssetPickerConfig.bAllowNullSelection значение false
103 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
104 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
105 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
106 Записывает в AssetPickerConfig.Filter значение ARFilter
107 Записывает в AssetPickerConfig.SaveSettingsName значение InPickerConfig.CameraVariableCollectionSaveSettingsName
108 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
109 Записывает в AssetPickerConfig.InitialAssetSelection значение InitialVariableCollection
110 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SCameraVariablePicker::OnAssetSelected)
111 Вызывает AssetPickerConfig.GetCurrentSelectionDelegates.Add(&GetCurrentAssetPickerSelection)
113 Возвращает ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig)
```

<a id="sym-109719"></a>

## UE::Cameras::SCameraVariablePicker::OnAssetSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.cpp, строка 116 · function

```
void UE::Cameras::SCameraVariablePicker::OnAssetSelected(const FAssetData & SelectedAsset)
```

Передаёт управление UpdateVariableListItemsSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает UpdateVariableListItemsSource()
```

<a id="sym-109720"></a>

## UE::Cameras::SCameraVariablePicker::UpdateVariableListItemsSource

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.cpp, строка 121 · function

```
void UE::Cameras::SCameraVariablePicker::UpdateVariableListItemsSource(UCameraVariableCollection * InCameraVariableCollection)
```

AST · строки 121–153

```
123 Объявляет — UCameraVariableCollection* CameraVariableCollection = InCameraVariableCollection;
124 Если (!CameraVariableCollection)
126   Объявляет — TArray<FAssetData> SelectedAssets;
127   Если (GetCurrentAssetPickerSelection.IsBound())
129     Записывает в SelectedAssets значение GetCurrentAssetPickerSelection.Execute()
132   Если (!SelectedAssets.IsEmpty())
134     Записывает в CameraVariableCollection значение Cast<UCameraVariableCollection>(SelectedAssets[0].GetAsset())
138 Вызывает CameraVariableItemsSource.Reset()
139 Если (CameraVariableCollection)
141   Если (VariableClass)
143     Записывает в CameraVariableItemsSource значение CameraVariableCollection->Variables.FilterByPredicate( [this](UCameraVariableAsset* Item) { return Item->GetClass() == VariableClass; })
146   Иначе
148     Записывает в CameraVariableItemsSource значение CameraVariableCollection->Variables
152 Вызывает CameraVariableListView->RequestListRefresh()
```

<a id="sym-109721"></a>

## UE::Cameras::SCameraVariablePicker::UpdateVariableListItemsSource::__anon22e912820102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.cpp, строка 144 · function

```
UE::Cameras::SCameraVariablePicker::UpdateVariableListItemsSource::__anon22e912820102(UCameraVariableAsset* Item)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [this]
144 Возвращает Item->GetClass() == VariableClass
```

<a id="sym-109722"></a>

## UE::Cameras::SCameraVariablePicker::OnVariableListGenerateRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.cpp, строка 155 · function

```
TSharedRef<ITableRow> UE::Cameras::SCameraVariablePicker::OnVariableListGenerateRow(UCameraVariableAsset * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 155–180

```
157 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> GameplayCamerasStyle = FGameplayCamerasEditorStyle::Get();
159 Объявляет — const FText DisplayName = Item->DisplayName.IsEmpty() ? FText::FromName(Item->GetFName()) : FText::FromString(Item->DisplayName);
162 Возвращает SNew(STableRow<UCameraVariableAsset*>, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(GameplayCamerasStyle->GetBrush("CameraParameter.VariableBrowser")) ] +SHorizontalBox::Slot() .FillWidth(1.f) .Padding(4.f, 2.f) [ SNew(STextBlock) .Text(DisplayName) ] ]
```

<a id="sym-109723"></a>

## UE::Cameras::SCameraVariablePicker::OnVariableListSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.cpp, строка 182 · function

```
void UE::Cameras::SCameraVariablePicker::OnVariableListSelectionChanged(UCameraVariableAsset * Item,ESelectInfo::Type SelectInfo) const
```

AST · строки 182–188

```
184 Если (SelectInfo != ESelectInfo::Direct)
186   Вызывает OnCameraVariableSelected.ExecuteIfBound(Item)
```

<a id="sym-109724"></a>

## UE::Cameras::SCameraVariablePicker::GetCameraVariableCountText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.cpp, строка 190 · function

```
FText UE::Cameras::SCameraVariablePicker::GetCameraVariableCountText() const
```

AST · строки 190–204

```
192 Объявляет — const int32 NumCameraVariables = CameraVariableItemsSource.Num();
194 Объявляет — FText CountText = FText::GetEmpty();
195 Если (NumCameraVariables == 1)
197   Записывает в CountText значение LOCTEXT("CameraVariableCountTextSingular", "1 item")
199 Иначе
201   Записывает в CountText значение FText::Format(LOCTEXT("CameraVariableCountTextPlural", "{0} items"), FText::AsNumber(NumCameraVariables))
203 Возвращает CountText
```

<a id="sym-109725"></a>

## UE::Cameras::SCameraVariablePicker::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.h, строка 24 · function

```
UE::Cameras::SCameraVariablePicker::SLATE_BEGIN_ARGS(SCameraVariablePicker)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-109726"></a>

## UE::Cameras::SCameraVariablePicker::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.h, строка 26 · prototype

```
UE::Cameras::SCameraVariablePicker::SLATE_ARGUMENT(FCameraVariablePickerConfig,CameraVariablePickerConfig)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-109727"></a>

## UE::Cameras::SCameraVariablePicker::SetupInitialSelections

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.h, строка 33 · prototype

```
void UE::Cameras::SCameraVariablePicker::SetupInitialSelections(UCameraVariableAsset * InSelectedCameraVariable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109717)

<a id="sym-109728"></a>

## UE::Cameras::SCameraVariablePicker::BuildVariableCollectionAssetPicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::Cameras::SCameraVariablePicker::BuildVariableCollectionAssetPicker(const FCameraVariablePickerConfig & InPickerConfig)
```

[Разбор связанной реализации](symbols-0110.md#sym-109718)

<a id="sym-109729"></a>

## UE::Cameras::SCameraVariablePicker::OnAssetSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.h, строка 37 · prototype

```
void UE::Cameras::SCameraVariablePicker::OnAssetSelected(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-0110.md#sym-109719)

<a id="sym-109730"></a>

## UE::Cameras::SCameraVariablePicker::UpdateVariableListItemsSource

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.h, строка 39 · prototype

```
void UE::Cameras::SCameraVariablePicker::UpdateVariableListItemsSource(UCameraVariableCollection * InCameraVariableCollection=nullptr)
```

[Разбор связанной реализации](symbols-0110.md#sym-109720)

<a id="sym-109731"></a>

## UE::Cameras::SCameraVariablePicker::OnVariableListGenerateRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.h, строка 40 · prototype

```
TSharedRef<ITableRow> UE::Cameras::SCameraVariablePicker::OnVariableListGenerateRow(UCameraVariableAsset * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109722)

<a id="sym-109732"></a>

## UE::Cameras::SCameraVariablePicker::OnVariableListSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.h, строка 41 · prototype

```
void UE::Cameras::SCameraVariablePicker::OnVariableListSelectionChanged(UCameraVariableAsset * Item,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109723)

<a id="sym-109733"></a>

## UE::Cameras::SCameraVariablePicker::GetCameraVariableCountText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SCameraVariablePicker.h, строка 43 · prototype

```
FText UE::Cameras::SCameraVariablePicker::GetCameraVariableCountText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109724)

<a id="sym-109734"></a>

## FFindInObjectTreeGraphResult::FFindInObjectTreeGraphResult

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 20 · function

```
FFindInObjectTreeGraphResult::FFindInObjectTreeGraphResult(const FText & InCustomText)
```

AST · строки 20–23

```
21 Инициализирует — : CustomText(InCustomText)
22 Пустое тело функции.
```

<a id="sym-109735"></a>

## FFindInObjectTreeGraphResult::FFindInObjectTreeGraphResult

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 25 · function

```
FFindInObjectTreeGraphResult::FFindInObjectTreeGraphResult(TSharedPtr<FFindInObjectTreeGraphResult> & InParent,UEdGraphNode * InNode,FName InPinName)
```

AST · строки 25–33

```
29 Инициализирует — : Parent(InParent) , WeakNode(InNode) , PinName(InPinName)
32 Пустое тело функции.
```

<a id="sym-109736"></a>

## FFindInObjectTreeGraphResult::GetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 35 · function

```
TSharedRef<SWidget> FFindInObjectTreeGraphResult::GetIcon() const
```

AST · строки 35–60

```
37 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
38 Объявляет — const FSlateBrush* Brush = NULL;
40 Объявляет — UEdGraphNode* Node = WeakNode.Get();
42 Если (Node && !PinName.IsNone())
44   Если (UEdGraphPin* Pin = Node->FindPin(PinName))
46     Объявляет — const UEdGraphSchema* Schema = Node->GetSchema();
47     Записывает в IconColor значение Schema->GetPinTypeColor(Pin->PinType)
48     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.PinIcon"))
51 Иначе
51   Если (Node)
53     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.NodeGlyph"))
56 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor) .ToolTipText(GetCategory())
```

<a id="sym-109737"></a>

## FFindInObjectTreeGraphResult::GetCategory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 62 · function

```
FText FFindInObjectTreeGraphResult::GetCategory() const
```

AST · строки 62–76

```
64 Если (WeakNode.IsValid())
66   Если (PinName.IsNone())
68     Возвращает LOCTEXT("NodeCategory", "Node")
70   Иначе
72     Возвращает LOCTEXT("PinCategory", "Pin")
75 Возвращает FText::GetEmpty()
```

<a id="sym-109738"></a>

## FFindInObjectTreeGraphResult::GetText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 78 · function

```
FText FFindInObjectTreeGraphResult::GetText() const
```

AST · строки 78–97

```
80 Объявляет — UEdGraphNode* Node = WeakNode.Get();
81 Если (Node)
83   Если (PinName.IsNone())
85     Возвращает Node->GetNodeTitle(ENodeTitleType::FullTitle)
87   Иначе
87     Если (UEdGraphPin* Pin = Node->FindPin(PinName))
89       Возвращает Pin->GetDisplayName()
91     Иначе
93       Возвращает FText::FromName(PinName)
96 Возвращает CustomText
```

<a id="sym-109739"></a>

## FFindInObjectTreeGraphResult::GetCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 99 · function

```
FText FFindInObjectTreeGraphResult::GetCommentText() const
```

AST · строки 99–106

```
101 Если (UEdGraphNode* Node = WeakNode.Get())
103   Возвращает FText::FromString(Node->NodeComment)
105 Возвращает FText::GetEmpty()
```

<a id="sym-109740"></a>

## FFindInObjectTreeGraphResult::OnClick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 108 · function

```
FReply FFindInObjectTreeGraphResult::OnClick(TSharedRef<SFindInObjectTreeGraph> FindInObjectTreeGraph)
```

AST · строки 108–116

```
110 Если (UEdGraphNode* Node = WeakNode.Get())
112   Вызывает FindInObjectTreeGraph->OnJumpToNodeRequested.ExecuteIfBound(Node, PinName)
113   Возвращает FReply::Handled()
115 Возвращает FReply::Unhandled()
```

<a id="sym-109741"></a>

## SFindInObjectTreeGraph::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 118 · function

```
void SFindInObjectTreeGraph::Construct(const FArguments & InArgs)
```

AST · строки 118–156

```
120 Записывает в OnGetGraphsToSearch значение InArgs._OnGetGraphsToSearch
121 Записывает в OnJumpToNodeRequested значение InArgs._OnJumpToNodeRequested
123 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search")) .OnTextChanged(this, &SFindInObjectTreeGraph::OnSearchTextChanged) .OnTextCommitted(this, &SFindInObjectTreeGraph::OnSearchTextCommitted) ] ] + SVerticalBox::Slot() .FillHeight(1.f) .Padding(0, 4, 0, 0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(ResultTreeView, SResultTreeView) .TreeItemsSource(&Results) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SFindInObjectTreeGraph::OnResultTreeViewGenerateRow) .OnGetChildren(this, &SFindInObjectTreeGraph::OnResultTreeViewGetChildren) .OnSelectionChanged(this, &SFindInObjectTreeGraph::OnResultTreeViewSelectionChanged) .OnMouseButtonDoubleClick(this, &SFindInObjectTreeGraph::OnResultTreeViewMouseButtonDoubleClick) ] ] ]
```

<a id="sym-109742"></a>

## SFindInObjectTreeGraph::FocusSearchEditBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 158 · function

```
void SFindInObjectTreeGraph::FocusSearchEditBox()
```

AST · строки 158–161

```
160 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
```

<a id="sym-109743"></a>

## SFindInObjectTreeGraph::Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 163 · function

```
void SFindInObjectTreeGraph::Search(const FString & InSearchQuery)
```

AST · строки 163–168

```
165 Вызывает SearchBox->SetText(FText::FromString(InSearchQuery))
166 Записывает в SearchQuery значение InSearchQuery
167 Вызывает StartSearch()
```

<a id="sym-109744"></a>

## SFindInObjectTreeGraph::OnSearchTextChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 170 · function

```
void SFindInObjectTreeGraph::OnSearchTextChanged(const FText & Text)
```

AST · строки 170–173

```
172 Записывает в SearchQuery значение Text.ToString()
```

<a id="sym-109745"></a>

## SFindInObjectTreeGraph::OnSearchTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 175 · function

```
void SFindInObjectTreeGraph::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 175–181

```
177 Если (CommitType == ETextCommit::OnEnter)
179   Вызывает StartSearch()
```

<a id="sym-109746"></a>

## SFindInObjectTreeGraph::OnResultTreeViewGenerateRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 183 · function

```
TSharedRef<ITableRow> SFindInObjectTreeGraph::OnResultTreeViewGenerateRow(FResultPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 183–219

```
185 Объявляет — const FText CommentText = InItem->GetCommentText();
187 Возвращает SNew(STableRow<FResultPtr>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ InItem->GetIcon() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(InItem->GetText()) .HighlightText(HighlightText) .ToolTipText(FText::Format(LOCTEXT("ResultToolTipFmt", "{0} : {1}"), InItem->GetCategory(), InItem->GetText())) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(CommentText.IsEmpty() ? FText::GetEmpty() : FText::Format(LOCTEXT("NodeCommentFmt", "Node Comment: {0}"), CommentText)) .HighlightText(HighlightText) ] ]
```

<a id="sym-109747"></a>

## SFindInObjectTreeGraph::OnResultTreeViewGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 221 · function

```
void SFindInObjectTreeGraph::OnResultTreeViewGetChildren(FResultPtr InItem,TArray<FResultPtr> & OutChildren)
```

AST · строки 221–224

```
223 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-109748"></a>

## SFindInObjectTreeGraph::OnResultTreeViewSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 226 · function

```
void SFindInObjectTreeGraph::OnResultTreeViewSelectionChanged(FResultPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 226–232

```
228 Если (Item.IsValid())
230   Вызывает Item->OnClick(SharedThis(this))
```

<a id="sym-109749"></a>

## SFindInObjectTreeGraph::OnResultTreeViewMouseButtonDoubleClick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 234 · function

```
void SFindInObjectTreeGraph::OnResultTreeViewMouseButtonDoubleClick(FResultPtr Item)
```

AST · строки 234–240

```
236 Если (Item.IsValid())
238   Вызывает Item->OnClick(SharedThis(this))
```

<a id="sym-109750"></a>

## SFindInObjectTreeGraph::StartSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 242 · function

```
void SFindInObjectTreeGraph::StartSearch()
```

AST · строки 242–349

```
244 Объявляет — TArray<FString> Tokens;
245 Если (SearchQuery.Contains("\"") && SearchQuery.ParseIntoArray(Tokens, TEXT("\""), true) > 0)
247   Перебор — for (FString& Token : Tokens)
249     Записывает в Token значение Token.TrimQuotes()
252 Иначе
254   Вызывает SearchQuery.ParseIntoArray(Tokens, TEXT(" "), true)
256 Вызывает Tokens.RemoveAll([](const FString& Item) { return Item.IsEmpty(); })
258 Вызывает Results.Empty()
259 Записывает в HighlightText значение FText::GetEmpty()
260 Объявляет — TArray<FObjectTreeGraphSearchResult> SearchResults;
261 Если (Tokens.Num() > 0)
263   Записывает в HighlightText значение FText::FromString(SearchQuery)
265   Объявляет — TArray<FFindInObjectTreeGraphSource> Sources;
266   Вызывает OnGetGraphsToSearch.ExecuteIfBound(Sources)
268   Объявляет — FObjectTreeGraphSearch Searcher;
269   Перебор — for (const FFindInObjectTreeGraphSource& Source : Sources)
271     Вызывает Searcher.AddGraph(Source.Graph)
274   Вызывает Searcher.Search(Tokens, SearchResults)
283 Объявляет — TMap<UEdGraph*, FResultPtr> RootGraphToWidgetResult;
284 Объявляет — TMap<UEdGraphNode*, FResultPtr> NodeToWidgetResult;
285 Перебор — for (const FObjectTreeGraphSearchResult& SearchResult : SearchResults)
287   Объявляет — FResultPtr GraphResult;
288   Если (SearchResult.Graph)
290     Записывает в GraphResult значение RootGraphToWidgetResult.FindRef(SearchResult.Graph)
291     Если (!GraphResult)
293       Объявляет — FGraphDisplayInfo GraphDisplayInfo;
294       Объявляет — const UEdGraphSchema* Schema = SearchResult.Graph->GetSchema();
295       Вызывает Schema->GetGraphDisplayInformation(*SearchResult.Graph, GraphDisplayInfo)
297       Объявляет — FText GraphResultText;
298       Если (UObjectTreeGraph* ObjectTreeGraph = Cast<UObjectTreeGraph>(SearchResult.Graph))
300         Объявляет — const UObject* RootObject = ObjectTreeGraph->GetRootObject();
301         Объявляет — const FText RootObjectText = ObjectTreeGraph->GetConfig().GetDisplayNameText(RootObject);
302         Записывает в GraphResultText значение FText::Format( LOCTEXT("GraphResultFmt", "{0}: {1}"), { RootObjectText, GraphDisplayInfo.DisplayName })
305       Иначе
307         Записывает в GraphResultText значение GraphDisplayInfo.DisplayName
310       Записывает в GraphResult значение MakeShared<FFindInObjectTreeGraphResult>(GraphResultText)
311       Вызывает RootGraphToWidgetResult.Add(SearchResult.Graph, GraphResult)
312       Вызывает Results.Add(GraphResult)
316   Объявляет — FResultPtr NodeResult;
317   Если (SearchResult.Node)
319     Записывает в NodeResult значение NodeToWidgetResult.FindRef(SearchResult.Node)
320     Если (!NodeResult)
322       Вызывает ensure(GraphResult)
323       Записывает в NodeResult значение MakeShared<FFindInObjectTreeGraphResult>(GraphResult, SearchResult.Node)
324       Вызывает NodeToWidgetResult.Add(SearchResult.Node, NodeResult)
325       Вызывает GraphResult->Children.Add(NodeResult)
329   Если (!SearchResult.PinName.IsNone())
331     Вызывает ensure(NodeResult)
332     Объявляет — FResultPtr PropertyResult = MakeShared<FFindInObjectTreeGraphResult>( NodeResult, SearchResult.Node, SearchResult.PinName);
334     Вызывает NodeResult->Children.Add(PropertyResult)
339 Если (Results.IsEmpty())
341   Вызывает Results.Add(MakeShared<FFindInObjectTreeGraphResult>(LOCTEXT("NoResults", "No results found")))
344 Вызывает ResultTreeView->RequestTreeRefresh()
345 Перебор — for (FResultPtr Result : Results)
347   Вызывает ResultTreeView->SetItemExpansion(Result, true)
```

<a id="sym-109751"></a>

## SFindInObjectTreeGraph::StartSearch::__anone51c26860102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SFindInObjectTreeGraph.cpp, строка 256 · function

```
SFindInObjectTreeGraph::StartSearch::__anone51c26860102(const FString& Item)
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — []
256 Возвращает Item.IsEmpty()
```

<a id="sym-109752"></a>

## SObjectTreeGraphCommentNode::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphCommentNode.cpp, строка 8 · function

```
void SObjectTreeGraphCommentNode::Construct(const FArguments & InArgs)
```

AST · строки 8–13

```
10 Вызывает SGraphNodeComment::Construct(SGraphNodeComment::FArguments(), InArgs._GraphNode)
12 Записывает в ObjectGraphNode значение InArgs._GraphNode
```

<a id="sym-109753"></a>

## SObjectTreeGraphCommentNode::MoveTo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphCommentNode.cpp, строка 15 · function

```
void SObjectTreeGraphCommentNode::MoveTo(const FSlateCompatVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 15–35

```
17 Вызывает SGraphNodeComment::MoveTo(NewPosition, NodeFilter, bMarkDirty)
19 Если (ObjectGraphNode)
21   Вызывает ObjectGraphNode->OnGraphNodeMoved(bMarkDirty)
23   Если (ObjectGraphNode && ObjectGraphNode->MoveMode == ECommentBoxMode::GroupMovement)
26     Цикл — for (FCommentNodeSet::TConstIterator NodeIt(ObjectGraphNode->GetNodesUnderComment()); NodeIt; ++NodeIt)
28       Если (UObjectTreeGraphNode* Node = Cast<UObjectTreeGraphNode>(*NodeIt))
30         Вызывает Node->OnGraphNodeMoved(bMarkDirty)
```

<a id="sym-109754"></a>

## SObjectTreeGraphEditor::FindGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 30 · function

```
TSharedPtr<SObjectTreeGraphEditor> SObjectTreeGraphEditor::FindGraphEditor(UObjectTreeGraph * InGraph)
```

Возвращает результат ActiveGraphEditors.FindRef с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает ActiveGraphEditors.FindRef(InGraph)
```

<a id="sym-109755"></a>

## SObjectTreeGraphEditor::OnBeginEditingGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 35 · function

```
void SObjectTreeGraphEditor::OnBeginEditingGraph(UObjectTreeGraph * InGraph,TSharedRef<SObjectTreeGraphEditor> InGraphEditor)
```

Передаёт управление ActiveGraphEditors.Add с аргументами InGraph, InGraphEditor. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает ActiveGraphEditors.Add(InGraph, InGraphEditor)
```

<a id="sym-109756"></a>

## SObjectTreeGraphEditor::OnEndEditingGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 40 · function

```
void SObjectTreeGraphEditor::OnEndEditingGraph(UObjectTreeGraph * InGraph,TSharedRef<SObjectTreeGraphEditor> InGraphEditor)
```

AST · строки 40–45

```
42 Объявляет — TSharedPtr<SObjectTreeGraphEditor> RemovedGraphEditor;
43 Вызывает ActiveGraphEditors.RemoveAndCopyValue(InGraph, RemovedGraphEditor)
44 Вызывает ensure(RemovedGraphEditor == InGraphEditor)
```

<a id="sym-109757"></a>

## SObjectTreeGraphEditor::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 47 · function

```
void SObjectTreeGraphEditor::Construct(const FArguments & InArgs)
```

AST · строки 47–90

```
49 Записывает в DetailsView значение InArgs._DetailsView
51 Объявляет — TSharedPtr<SWidget> GraphTitleBar = InArgs._GraphTitleBar;
52 Если (!GraphTitleBar.IsValid())
54   Объявляет — TSharedRef<SWidget> DefaultTitleBar = SNew(SObjectTreeGraphTitleBar) .Graph(InArgs._GraphToEdit) .TitleText(InArgs._GraphTitle);
57   Записывает в GraphTitleBar значение DefaultTitleBar.ToSharedPtr()
60 Объявляет — SGraphEditor::FGraphEditorEvents GraphEditorEvents;
61 Записывает в GraphEditorEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &SObjectTreeGraphEditor::OnGraphSelectionChanged)
62 Записывает в GraphEditorEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &SObjectTreeGraphEditor::OnNodeTextCommitted)
63 Записывает в GraphEditorEvents.OnDoubleClicked значение SGraphEditor::FOnDoubleClicked::CreateSP(this, &SObjectTreeGraphEditor::OnDoubleClicked)
64 Записывает в GraphEditorEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &SObjectTreeGraphEditor::OnNodeDoubleClicked)
66 Вызывает InitializeBuiltInCommands()
68 Объявляет — TSharedPtr<FUICommandList> AdditionalCommands = BuiltInCommands;
69 Если (InArgs._AdditionalCommands)
71   Записывает в AdditionalCommands значение MakeShared<FUICommandList>()
72   Вызывает AdditionalCommands->Append(BuiltInCommands.ToSharedRef())
73   Вызывает AdditionalCommands->Append(InArgs._AdditionalCommands.ToSharedRef())
76 Записывает в GraphEditor значение SNew(SGraphEditor) .AdditionalCommands(AdditionalCommands) .Appearance(InArgs._Appearance) .TitleBar(GraphTitleBar) .GraphToEdit(InArgs._GraphToEdit) .GraphEvents(GraphEditorEvents) .AssetEditorToolkit(InArgs._AssetEditorToolkit)
84 Операция — ChildSlot [ GraphEditor.ToSharedRef() ]
89 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-109758"></a>

## SObjectTreeGraphEditor::~SObjectTreeGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 92 · function

```
SObjectTreeGraphEditor::~SObjectTreeGraphEditor()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-109759"></a>

## SObjectTreeGraphEditor::RegisterEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 97 · function

```
void SObjectTreeGraphEditor::RegisterEditor()
```

AST · строки 97–103

```
99 Если (UObjectTreeGraph* CurrentGraph = Cast<UObjectTreeGraph>(GraphEditor->GetCurrentGraph()))
101   Вызывает OnBeginEditingGraph(CurrentGraph, SharedThis(this))
```

<a id="sym-109760"></a>

## SObjectTreeGraphEditor::UnregisterEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 105 · function

```
void SObjectTreeGraphEditor::UnregisterEditor()
```

AST · строки 105–111

```
107 Если (UObjectTreeGraph* CurrentGraph = Cast<UObjectTreeGraph>(GraphEditor->GetCurrentGraph()))
109   Вызывает OnEndEditingGraph(CurrentGraph, SharedThis(this))
```

<a id="sym-109761"></a>

## SObjectTreeGraphEditor::InitializeBuiltInCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 113 · function

```
void SObjectTreeGraphEditor::InitializeBuiltInCommands()
```

AST · строки 113–211

```
115 Объявляет — using namespace UE::Cameras;
117 Если (BuiltInCommands.IsValid())
119   Завершает вызов без значения
122 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
123 Объявляет — const FGraphEditorCommandsImpl& GraphEditorCommands = FGraphEditorCommands::Get();
124 Объявляет — const FObjectTreeGraphEditorCommands& ObjectTreeGraphEditorCommands = FObjectTreeGraphEditorCommands::Get();
126 Записывает в BuiltInCommands значение MakeShared<FUICommandList>()
129 Вызывает BuiltInCommands->MapAction(GenericCommands.SelectAll, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::SelectAllNodes), FCanExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::CanSelectAllNodes) )
134 Вызывает BuiltInCommands->MapAction(GenericCommands.Delete, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::DeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::CanDeleteSelectedNodes) )
139 Вызывает BuiltInCommands->MapAction(GenericCommands.Copy, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::CopySelectedNodes), FCanExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::CanCopySelectedNodes) )
144 Вызывает BuiltInCommands->MapAction(GenericCommands.Cut, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::CanCutSelectedNodes) )
149 Вызывает BuiltInCommands->MapAction(GenericCommands.Paste, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::PasteNodes), FCanExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::CanPasteNodes) )
154 Вызывает BuiltInCommands->MapAction(GenericCommands.Duplicate, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::DuplicateNodes), FCanExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::CanDuplicateNodes) )
158 Вызывает BuiltInCommands->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnRenameNode), FCanExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::CanRenameNode) )
164 Вызывает BuiltInCommands->MapAction(GraphEditorCommands.AlignNodesTop, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnAlignTop) )
168 Вызывает BuiltInCommands->MapAction(GraphEditorCommands.AlignNodesMiddle, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnAlignMiddle) )
172 Вызывает BuiltInCommands->MapAction(GraphEditorCommands.AlignNodesBottom, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnAlignBottom) )
176 Вызывает BuiltInCommands->MapAction(GraphEditorCommands.AlignNodesLeft, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnAlignLeft) )
180 Вызывает BuiltInCommands->MapAction(GraphEditorCommands.AlignNodesCenter, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnAlignCenter) )
184 Вызывает BuiltInCommands->MapAction(GraphEditorCommands.AlignNodesRight, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnAlignRight) )
188 Вызывает BuiltInCommands->MapAction(GraphEditorCommands.StraightenConnections, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnStraightenConnections) )
193 Вызывает BuiltInCommands->MapAction(GraphEditorCommands.DistributeNodesHorizontally, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnDistributeNodesHorizontally) )
197 Вызывает BuiltInCommands->MapAction(GraphEditorCommands.DistributeNodesVertically, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnDistributeNodesVertically) )
202 Вызывает BuiltInCommands->MapAction(ObjectTreeGraphEditorCommands.InsertArrayItemPinBefore, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnInsertArrayItemPinBefore) )
205 Вызывает BuiltInCommands->MapAction(ObjectTreeGraphEditorCommands.InsertArrayItemPinAfter, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnInsertArrayItemPinAfter) )
208 Вызывает BuiltInCommands->MapAction(ObjectTreeGraphEditorCommands.RemoveArrayItemPin, FExecuteAction::CreateSP(this, &SObjectTreeGraphEditor::OnRemoveArrayItemPin) )
```

<a id="sym-109762"></a>

## SObjectTreeGraphEditor::JumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 213 · function

```
void SObjectTreeGraphEditor::JumpToNode(UEdGraphNode * InNode,FName InPinName)
```

AST · строки 213–224

```
215 Если (InPinName != NAME_None)
217   Если (UEdGraphPin* Pin = InNode->FindPin(InPinName))
219     Вызывает GraphEditor->JumpToPin(Pin)
220     Завершает вызов без значения
223 Вызывает GraphEditor->JumpToNode(InNode)
```

<a id="sym-109763"></a>

## SObjectTreeGraphEditor::FindAndJumpToObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 226 · function

```
bool SObjectTreeGraphEditor::FindAndJumpToObjectNode(UObject * InObject,FName InPropertyName)
```

AST · строки 226–237

```
228 Если (UObjectTreeGraph* CurrentGraph = Cast<UObjectTreeGraph>(GraphEditor->GetCurrentGraph()))
230   Если (UObjectTreeGraphNode* Node = CurrentGraph->FindObjectNode(InObject))
232     Вызывает JumpToNode(Node, InPropertyName)
233     Возвращает true
236 Возвращает false
```

<a id="sym-109764"></a>

## SObjectTreeGraphEditor::ResyncDetailsView

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 239 · function

```
void SObjectTreeGraphEditor::ResyncDetailsView()
```

AST · строки 239–242

```
241 Вызывает OnGraphSelectionChanged(GraphEditor->GetSelectedNodes())
```

<a id="sym-109765"></a>

## SObjectTreeGraphEditor::OnDragOver

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 244 · function

```
FReply SObjectTreeGraphEditor::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 244–253

```
246 Объявляет — TSharedPtr<FObjectTreeClassDragDropOp> ObjectClassOp = DragDropEvent.GetOperationAs<FObjectTreeClassDragDropOp>();
247 Если (ObjectClassOp)
249   Возвращает ObjectClassOp->ExecuteDragOver(GraphEditor)
252 Возвращает SCompoundWidget::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-109766"></a>

## SObjectTreeGraphEditor::OnDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 255 · function

```
FReply SObjectTreeGraphEditor::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 255–267

```
257 Объявляет — TSharedPtr<FObjectTreeClassDragDropOp> ObjectClassOp = DragDropEvent.GetOperationAs<FObjectTreeClassDragDropOp>();
258 Если (ObjectClassOp)
260   Объявляет — SGraphPanel* GraphPanel = GraphEditor->GetGraphPanel();
261   Объявляет — FSlateCompatVector2f NewLocation = GraphPanel->PanelCoordToGraphCoord(MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()));
263   Возвращает ObjectClassOp->ExecuteDrop(GraphEditor, NewLocation)
266 Возвращает SCompoundWidget::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-109767"></a>

## SObjectTreeGraphEditor::PostUndo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 269 · function

```
void SObjectTreeGraphEditor::PostUndo(bool bSuccess)
```

AST · строки 269–279

```
271 Если (bSuccess)
273   Вызывает GraphEditor->ClearSelectionSet()
275   Вызывает GraphEditor->NotifyGraphChanged()
277   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-109768"></a>

## SObjectTreeGraphEditor::PostRedo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 281 · function

```
void SObjectTreeGraphEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает PostUndo(bSuccess)
```

<a id="sym-109769"></a>

## SObjectTreeGraphEditor::OnGraphSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 286 · function

```
void SObjectTreeGraphEditor::OnGraphSelectionChanged(const FGraphPanelSelectionSet & SelectionSet)
```

AST · строки 286–301

```
288 Если (DetailsView)
290   Объявляет — TArray<UObject*> SelectedObjects;
291   Перебор — for (UObject* Selection : SelectionSet)
293     Если (UObjectTreeGraphNode* GraphNode = Cast<UObjectTreeGraphNode>(Selection))
295       Вызывает SelectedObjects.Add(GraphNode->GetObject())
299   Вызывает DetailsView->SetObjects(SelectedObjects)
```

<a id="sym-109770"></a>

## SObjectTreeGraphEditor::OnNodeTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 303 · function

```
void SObjectTreeGraphEditor::OnNodeTextCommitted(const FText & InText,ETextCommit::Type InCommitType,UEdGraphNode * InEditedNode)
```

AST · строки 303–325

```
305 Если (InEditedNode)
307   Объявляет — FString NewName = InText.ToString().TrimStartAndEnd();
308   Если (NewName.IsEmpty())
310     Завершает вызов без значения
313   Если (NewName.Len() >= NAME_SIZE)
315     Записывает в NewName значение NewName.Left(NAME_SIZE - 1)
318   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameNode", "Rename Node"));
320   Вызывает InEditedNode->Modify()
321   Вызывает InEditedNode->OnRenameNode(NewName)
323   Вызывает GraphEditor->GetCurrentGraph()->NotifyNodeChanged(InEditedNode)
```

<a id="sym-109771"></a>

## SObjectTreeGraphEditor::OnNodeDoubleClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 327 · function

```
void SObjectTreeGraphEditor::OnNodeDoubleClicked(UEdGraphNode * InClickedNode)
```

AST · строки 327–334

```
329 Объявляет — UObjectTreeGraphNode* SelectedNode = Cast<UObjectTreeGraphNode>(InClickedNode);
330 Если (SelectedNode)
332   Вызывает SelectedNode->OnDoubleClicked()
```

<a id="sym-109772"></a>

## SObjectTreeGraphEditor::OnDoubleClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 336 · function

```
void SObjectTreeGraphEditor::OnDoubleClicked()
```

AST · строки 336–338

```
337 Пустое тело функции.
```

<a id="sym-109773"></a>

## SObjectTreeGraphEditor::ExportNodesToText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 340 · function

```
FString SObjectTreeGraphEditor::ExportNodesToText(const FGraphPanelSelectionSet & Nodes,bool bOnlyCanDuplicateNodes,bool bOnlyCanDeleteNodes)
```

AST · строки 340–346

```
342 Объявляет — UEdGraph* CurrentGraph = GraphEditor->GetCurrentGraph();
343 Объявляет — const UObjectTreeGraphSchema* Schema = CastChecked<UObjectTreeGraphSchema>(CurrentGraph->GetSchema());
345 Возвращает Schema->ExportNodesToText(Nodes, bOnlyCanDuplicateNodes, bOnlyCanDeleteNodes)
```

<a id="sym-109774"></a>

## SObjectTreeGraphEditor::ImportNodesFromText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 348 · function

```
void SObjectTreeGraphEditor::ImportNodesFromText(const FSlateCompatVector2f & Location,const FString & TextToImport)
```

AST · строки 348–400

```
351 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteNodes", "Paste Nodes"));
353 Объявляет — UObjectTreeGraph* Graph = CastChecked<UObjectTreeGraph>(GraphEditor->GetCurrentGraph());
354 Вызывает Graph->Modify()
356 Объявляет — UPackage* ObjectPackage = Graph->GetRootObject()->GetOutermost();
357 Вызывает ObjectPackage->Modify()
360 Объявляет — TArray<UEdGraphNode*> PastedNodes;
361 Объявляет — const UObjectTreeGraphSchema* Schema = CastChecked<UObjectTreeGraphSchema>(Graph->GetSchema());
362 Вызывает Schema->ImportNodesFromText(Graph, TextToImport, PastedNodes)
365 Объявляет — FVector2D PastedNodesClusterCenter(FVector2D::ZeroVector);
366 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
368   Обновляет PastedNodesClusterCenter.X операцией += с PastedNode->NodePosX
369   Обновляет PastedNodesClusterCenter.Y операцией += с PastedNode->NodePosY
371 Если (PastedNodes.Num() > 0)
373   Объявляет — float InvNumNodes = 1.0f / float(PastedNodes.Num());
374   Обновляет PastedNodesClusterCenter.X операцией *= с InvNumNodes
375   Обновляет PastedNodesClusterCenter.Y операцией *= с InvNumNodes
379 Вызывает GraphEditor->ClearSelectionSet()
381 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
383   Записывает в PastedNode->NodePosX значение (PastedNode->NodePosX - PastedNodesClusterCenter.X) + Location.X
384   Записывает в PastedNode->NodePosY значение (PastedNode->NodePosY - PastedNodesClusterCenter.Y) + Location.Y
386   Вызывает PastedNode->SnapToGrid(SNodePanel::GetSnapGridSize())
390   Если (UObjectTreeGraphNode* PastedObjectNode = Cast<UObjectTreeGraphNode>(PastedNode))
392     Вызывает PastedObjectNode->OnGraphNodeMoved(false)
395   Вызывает GraphEditor->SetNodeSelection(PastedNode, true)
399 Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-109775"></a>

## SObjectTreeGraphEditor::CanImportNodesFromText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 402 · function

```
bool SObjectTreeGraphEditor::CanImportNodesFromText(const FString & TextToImport)
```

AST · строки 402–408

```
404 Объявляет — UObjectTreeGraph* CurrentGraph = CastChecked<UObjectTreeGraph>(GraphEditor->GetCurrentGraph());
405 Объявляет — const UObjectTreeGraphSchema* Schema = CastChecked<UObjectTreeGraphSchema>(CurrentGraph->GetSchema());
407 Возвращает Schema->CanImportNodesFromText(CurrentGraph, TextToImport)
```

<a id="sym-109776"></a>

## SObjectTreeGraphEditor::DeleteNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 410 · function

```
void SObjectTreeGraphEditor::DeleteNodes(TArrayView<UEdGraphNode * > NodesToDelete)
```

AST · строки 410–426

```
412 Объявляет — UEdGraph* CurrentGraph = GraphEditor->GetCurrentGraph();
413 Объявляет — const UEdGraphSchema* Schema = CurrentGraph->GetSchema();
415 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteNode", "Delete Node(s)"));
417 Перебор — for (UEdGraphNode* Node : NodesToDelete)
419   Если (Node)
421     Вызывает Schema->SafeDeleteNodeFromGraph(CurrentGraph, Node)
423     Вызывает Node->DestroyNode()
```

<a id="sym-109777"></a>

## SObjectTreeGraphEditor::SelectAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 428 · function

```
void SObjectTreeGraphEditor::SelectAllNodes()
```

Передаёт управление GraphEditor->SelectAllNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает GraphEditor->SelectAllNodes()
```

<a id="sym-109778"></a>

## SObjectTreeGraphEditor::CanSelectAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 433 · function

```
bool SObjectTreeGraphEditor::CanSelectAllNodes()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 433–436

```
435 Возвращает true
```

<a id="sym-109779"></a>

## SObjectTreeGraphEditor::DeleteSelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 438 · function

```
void SObjectTreeGraphEditor::DeleteSelectedNodes()
```

AST · строки 438–456

```
440 Объявляет — TArray<UEdGraphNode*> NodesToDelete;
441 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
443 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
445   Объявляет — UEdGraphNode* GraphNode = Cast<UEdGraphNode>(*NodeIt);
446   Если (GraphNode && GraphNode->CanUserDeleteNode())
448     Вызывает NodesToDelete.Add(GraphNode)
452 Вызывает DeleteNodes(NodesToDelete)
455 Вызывает GraphEditor->ClearSelectionSet()
```

<a id="sym-109780"></a>

## SObjectTreeGraphEditor::CanDeleteSelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 458 · function

```
bool SObjectTreeGraphEditor::CanDeleteSelectedNodes()
```

AST · строки 458–473

```
460 Объявляет — bool bDeletableNodeExists = false;
461 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
463 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
465   Объявляет — UEdGraphNode* GraphNode = Cast<UEdGraphNode>(*NodeIt);
466   Если (GraphNode && GraphNode->CanUserDeleteNode())
468     Записывает в bDeletableNodeExists значение true
472 Возвращает SelectedNodes.Num() > 0 && bDeletableNodeExists
```

<a id="sym-109781"></a>

## SObjectTreeGraphEditor::CopySelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 475 · function

```
void SObjectTreeGraphEditor::CopySelectedNodes()
```

AST · строки 475–479

```
477 Объявляет — const FString Buffer = ExportNodesToText(GraphEditor->GetSelectedNodes(), true, false);
478 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Buffer)
```

<a id="sym-109782"></a>

## SObjectTreeGraphEditor::CanCopySelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 481 · function

```
bool SObjectTreeGraphEditor::CanCopySelectedNodes()
```

AST · строки 481–495

```
483 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
485 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
487   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt);
488   Если (Node != nullptr && Node->CanDuplicateNode())
490     Возвращает true
494 Возвращает false
```

<a id="sym-109783"></a>

## SObjectTreeGraphEditor::CutSelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 497 · function

```
void SObjectTreeGraphEditor::CutSelectedNodes()
```

AST · строки 497–503

```
499 Объявляет — const FString Buffer = ExportNodesToText(GraphEditor->GetSelectedNodes(), true, true);
500 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Buffer)
502 Вызывает DeleteSelectedNodes()
```

<a id="sym-109784"></a>

## SObjectTreeGraphEditor::CanCutSelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 505 · function

```
bool SObjectTreeGraphEditor::CanCutSelectedNodes()
```

AST · строки 505–508

```
507 Возвращает CanCopySelectedNodes() && CanDeleteSelectedNodes()
```

<a id="sym-109785"></a>

## SObjectTreeGraphEditor::PasteNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 510 · function

```
void SObjectTreeGraphEditor::PasteNodes()
```

AST · строки 510–521

```
512 Объявляет — FString TextToImport;
513 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
515 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
516   Объявляет — FVector2f PasteLocation = GraphEditor->GetPasteLocation2f();
517   Ветка препроцессора — #else
518     Объявляет — FVector2D PasteLocation = GraphEditor->GetPasteLocation();
520 Вызывает ImportNodesFromText(PasteLocation, TextToImport)
```

<a id="sym-109786"></a>

## SObjectTreeGraphEditor::CanPasteNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 523 · function

```
bool SObjectTreeGraphEditor::CanPasteNodes()
```

AST · строки 523–529

```
525 Объявляет — FString ClipboardContent;
526 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
528 Возвращает CanImportNodesFromText(ClipboardContent)
```

<a id="sym-109787"></a>

## SObjectTreeGraphEditor::DuplicateNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 531 · function

```
void SObjectTreeGraphEditor::DuplicateNodes()
```

AST · строки 531–535

```
533 Вызывает CopySelectedNodes()
534 Вызывает PasteNodes()
```

<a id="sym-109788"></a>

## SObjectTreeGraphEditor::CanDuplicateNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 537 · function

```
bool SObjectTreeGraphEditor::CanDuplicateNodes()
```

Возвращает результат CanCopySelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает CanCopySelectedNodes()
```

<a id="sym-109789"></a>

## SObjectTreeGraphEditor::OnRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 542 · function

```
void SObjectTreeGraphEditor::OnRenameNode()
```

AST · строки 542–556

```
544 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
546 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
548   Объявляет — UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt);
549   Если (SelectedNode != nullptr && SelectedNode->GetCanRenameNode())
551     Объявляет — const bool bRequestRename = true;
552     Вызывает GraphEditor->IsNodeTitleVisible(SelectedNode, bRequestRename)
553     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-109790"></a>

## SObjectTreeGraphEditor::CanRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 558 · function

```
bool SObjectTreeGraphEditor::CanRenameNode()
```

AST · строки 558–572

```
560 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
562 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
564   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt);
565   Если (Node != nullptr && Node->GetCanRenameNode())
567     Возвращает true
571 Возвращает false
```

<a id="sym-109791"></a>

## SObjectTreeGraphEditor::OnAlignTop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 574 · function

```
void SObjectTreeGraphEditor::OnAlignTop()
```

Передаёт управление GraphEditor->OnAlignTop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает GraphEditor->OnAlignTop()
```

<a id="sym-109792"></a>

## SObjectTreeGraphEditor::OnAlignMiddle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 579 · function

```
void SObjectTreeGraphEditor::OnAlignMiddle()
```

Передаёт управление GraphEditor->OnAlignMiddle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 579–582

```
581 Вызывает GraphEditor->OnAlignMiddle()
```

<a id="sym-109793"></a>

## SObjectTreeGraphEditor::OnAlignBottom

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 584 · function

```
void SObjectTreeGraphEditor::OnAlignBottom()
```

Передаёт управление GraphEditor->OnAlignBottom без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает GraphEditor->OnAlignBottom()
```

<a id="sym-109794"></a>

## SObjectTreeGraphEditor::OnAlignLeft

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 589 · function

```
void SObjectTreeGraphEditor::OnAlignLeft()
```

Передаёт управление GraphEditor->OnAlignLeft без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 589–592

```
591 Вызывает GraphEditor->OnAlignLeft()
```

<a id="sym-109795"></a>

## SObjectTreeGraphEditor::OnAlignCenter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 594 · function

```
void SObjectTreeGraphEditor::OnAlignCenter()
```

Передаёт управление GraphEditor->OnAlignCenter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 594–597

```
596 Вызывает GraphEditor->OnAlignCenter()
```

<a id="sym-109796"></a>

## SObjectTreeGraphEditor::OnAlignRight

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 599 · function

```
void SObjectTreeGraphEditor::OnAlignRight()
```

Передаёт управление GraphEditor->OnAlignRight без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 599–602

```
601 Вызывает GraphEditor->OnAlignRight()
```

<a id="sym-109797"></a>

## SObjectTreeGraphEditor::OnStraightenConnections

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 604 · function

```
void SObjectTreeGraphEditor::OnStraightenConnections()
```

Передаёт управление GraphEditor->OnStraightenConnections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает GraphEditor->OnStraightenConnections()
```

<a id="sym-109798"></a>

## SObjectTreeGraphEditor::OnDistributeNodesHorizontally

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 609 · function

```
void SObjectTreeGraphEditor::OnDistributeNodesHorizontally()
```

Передаёт управление GraphEditor->OnDistributeNodesH без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает GraphEditor->OnDistributeNodesH()
```

<a id="sym-109799"></a>

## SObjectTreeGraphEditor::OnDistributeNodesVertically

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 614 · function

```
void SObjectTreeGraphEditor::OnDistributeNodesVertically()
```

Передаёт управление GraphEditor->OnDistributeNodesV без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 614–617

```
616 Вызывает GraphEditor->OnDistributeNodesV()
```

<a id="sym-109800"></a>

## SObjectTreeGraphEditor::OnInsertArrayItemPinBefore

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 619 · function

```
void SObjectTreeGraphEditor::OnInsertArrayItemPinBefore()
```

AST · строки 619–630

```
621 Если (UEdGraphPin* SelectedPin = GraphEditor->GetGraphPinForMenu())
623   Объявляет — UEdGraph* CurrentGraph = GraphEditor->GetCurrentGraph();
624   Объявляет — const UObjectTreeGraphSchema* Schema = CastChecked<UObjectTreeGraphSchema>(CurrentGraph->GetSchema());
626   Вызывает Schema->InsertArrayItemPinBefore(SelectedPin)
628   Вызывает GraphEditor->RefreshNode(*SelectedPin->GetOwningNode())
```

<a id="sym-109801"></a>

## SObjectTreeGraphEditor::OnInsertArrayItemPinAfter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 632 · function

```
void SObjectTreeGraphEditor::OnInsertArrayItemPinAfter()
```

AST · строки 632–643

```
634 Если (UEdGraphPin* SelectedPin = GraphEditor->GetGraphPinForMenu())
636   Объявляет — UEdGraph* CurrentGraph = GraphEditor->GetCurrentGraph();
637   Объявляет — const UObjectTreeGraphSchema* Schema = CastChecked<UObjectTreeGraphSchema>(CurrentGraph->GetSchema());
639   Вызывает Schema->InsertArrayItemPinAfter(SelectedPin)
641   Вызывает GraphEditor->RefreshNode(*SelectedPin->GetOwningNode())
```

<a id="sym-109802"></a>

## SObjectTreeGraphEditor::OnRemoveArrayItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphEditor.cpp, строка 645 · function

```
void SObjectTreeGraphEditor::OnRemoveArrayItemPin()
```

AST · строки 645–662

```
647 Если (UEdGraphPin* SelectedPin = GraphEditor->GetGraphPinForMenu())
649   Объявляет — UEdGraph* CurrentGraph = GraphEditor->GetCurrentGraph();
650   Объявляет — const UObjectTreeGraphSchema* Schema = CastChecked<UObjectTreeGraphSchema>(CurrentGraph->GetSchema());
653   Объявляет — UEdGraphNode* OwningNode = SelectedPin->GetOwningNode();
655   Вызывает Schema->RemoveArrayItemPin(SelectedPin)
657   Если (ensure(OwningNode))
659     Вызывает GraphEditor->RefreshNode(*OwningNode)
```

<a id="sym-109803"></a>

## SObjectTreeGraphNode::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 18 · function

```
void SObjectTreeGraphNode::Construct(const FArguments & InArgs)
```

AST · строки 18–28

```
20 Записывает в GraphNode значение InArgs._GraphNode
21 Записывает в ObjectGraphNode значение InArgs._GraphNode
23 Записывает в TitleBorderMargin значение FMargin(12, 6, 6, 6)
25 Вызывает SetCursor(EMouseCursor::CardinalCross)
27 Вызывает UpdateGraphNode()
```

<a id="sym-109804"></a>

## SObjectTreeGraphNode::MoveTo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 30 · function

```
void SObjectTreeGraphNode::MoveTo(const FSlateCompatVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 30–38

```
32 Вызывает SGraphNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
34 Если (ObjectGraphNode)
36   Вызывает ObjectGraphNode->OnGraphNodeMoved(bMarkDirty)
```

<a id="sym-109805"></a>

## SObjectTreeGraphNode::GetShadowBrush

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 40 · function

```
const FSlateBrush * SObjectTreeGraphNode::GetShadowBrush(bool bSelected) const
```

AST · строки 40–46

```
42 Объявляет — TSharedRef<FObjectTreeGraphEditorStyle> GraphStyle = FObjectTreeGraphEditorStyle::Get();
43 Возвращает bSelected ? GraphStyle->GetBrush(TEXT("ObjectTreeGraphNode.ShadowSelected")) : GraphStyle->GetBrush(TEXT("ObjectTreeGraphNode.Shadow"))
```

<a id="sym-109806"></a>

## SObjectTreeGraphNode::CreateInputSideAddButton

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 48 · function

```
void SObjectTreeGraphNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

Передаёт управление MakeAllAddArrayPropertyPinButtons с аргументами InputBox, EEdGraphPinDirection::EGPD_Input. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает MakeAllAddArrayPropertyPinButtons(InputBox, EEdGraphPinDirection::EGPD_Input)
```

<a id="sym-109807"></a>

## SObjectTreeGraphNode::CreateOutputSideAddButton

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 53 · function

```
void SObjectTreeGraphNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

Передаёт управление MakeAllAddArrayPropertyPinButtons с аргументами OutputBox, EEdGraphPinDirection::EGPD_Output. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает MakeAllAddArrayPropertyPinButtons(OutputBox, EEdGraphPinDirection::EGPD_Output)
```

<a id="sym-109808"></a>

## SObjectTreeGraphNode::CreatePinWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 58 · function

```
TSharedPtr<SGraphPin> SObjectTreeGraphNode::CreatePinWidget(UEdGraphPin * InPin) const
```

AST · строки 58–82

```
60 Объявляет — TSharedPtr<SGraphPin> PinWidget = SGraphNode::CreatePinWidget(InPin);
62 Если (const UObjectTreeGraphSchema* GraphSchema = Cast<const UObjectTreeGraphSchema>(InPin->GetSchema()))
64   Объявляет — TSharedRef<FObjectTreeGraphEditorStyle> GraphStyle = FObjectTreeGraphEditorStyle::Get();
66   Если (InPin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Self)
68     Объявляет — const FSlateBrush* ConnectedBrush = GraphStyle->GetBrush("ObjectTreeGraphNode.SelfPin.Connected");
69     Объявляет — const FSlateBrush* DisconnectedBrush = GraphStyle->GetBrush("ObjectTreeGraphNode.SelfPin.Disconnected");
70     Вызывает PinWidget->SetCustomPinIcon(ConnectedBrush, DisconnectedBrush)
72   Иначе
72     Если (InPin->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property || InPin->PinType.PinCategory == UObjectTreeGraphSchema::PSC_ArrayProperty)
75       Объявляет — const FSlateBrush* ConnectedBrush = GraphStyle->GetBrush("ObjectTreeGraphNode.ObjectPin.Connected");
76       Объявляет — const FSlateBrush* DisconnectedBrush = GraphStyle->GetBrush("ObjectTreeGraphNode.ObjectPin.Disconnected");
77       Вызывает PinWidget->SetCustomPinIcon(ConnectedBrush, DisconnectedBrush)
81 Возвращает PinWidget
```

<a id="sym-109809"></a>

## SObjectTreeGraphNode::AddPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 84 · function

```
void SObjectTreeGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 84–122

```
86 Вызывает SGraphNode::AddPin(PinToAdd)
88 Если (const UEdGraphPin* PinObj = PinToAdd->GetPinObj())
91   Объявляет — const UEdGraphPin* ArrayPinObj = PinObj->ParentPin;
92   Если (PinObj->PinType.PinCategory == UObjectTreeGraphSchema::PC_Property && PinObj->PinType.PinSubCategory == UObjectTreeGraphSchema::PSC_ArrayPropertyItem && ArrayPinObj && ArrayPinObj->SubPins.Num() > 0 && ArrayPinObj->SubPins.Last() == PinObj)
96     Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
98       Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ SNew(SSpacer) .Size(FVector2D(12, 12)) ]
108     Иначе
110       Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(Settings->GetOutputPinPadding()) [ SNew(SSpacer) .Size(FVector2D(12, 12)) ]
```

<a id="sym-109810"></a>

## SObjectTreeGraphNode::SetDefaultTitleAreaWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 124 · function

```
void SObjectTreeGraphNode::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 124–198

```
126 Вызывает SGraphNode::SetDefaultTitleAreaWidget(DefaultTitleAreaWidget)
129 Вызывает DefaultTitleAreaWidget->ClearChildren()
132 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
135 Записывает в IconColor значение FLinearColor::White
136 Объявляет — const FSlateBrush* IconBrush = nullptr;
137 Если (GraphNode != NULL && GraphNode->ShowPaletteIconOnNode())
139   Записывает в IconBrush значение GraphNode->GetIconAndTint(IconColor).GetOptionalIcon()
142 Объявляет — TSharedRef<FObjectTreeGraphEditorStyle> GraphStyle = FObjectTreeGraphEditorStyle::Get();
144 Операция — DefaultTitleAreaWidget->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(0) .BorderImage(GraphStyle->GetBrush("ObjectTreeGraphNode.TitleBackground")) .BorderBackgroundColor(this, &SGraphNode::GetNodeTitleColor) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(TitleBorderMargin) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() .Padding(FMargin(0, 0, 4, 0)) [ SNew(SImage) .Image(IconBrush) .ColorAndOpacity(this, &SGraphNode::GetNodeTitleIconColor) ] +SHorizontalBox::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ CreateTitleWidget(NodeTitle) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(6, 6, 12, 6) .AutoWidth() [ CreateTitleRightWidget() ] ] ]
```

<a id="sym-109811"></a>

## SObjectTreeGraphNode::GetNodeBodyBrush

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 200 · function

```
const FSlateBrush * SObjectTreeGraphNode::GetNodeBodyBrush() const
```

AST · строки 200–204

```
202 Объявляет — TSharedRef<FObjectTreeGraphEditorStyle> GraphStyle = FObjectTreeGraphEditorStyle::Get();
203 Возвращает GraphStyle->GetBrush("ObjectTreeGraphNode.Body")
```

<a id="sym-109812"></a>

## SObjectTreeGraphNode::MakeAllAddArrayPropertyPinButtons

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 206 · function

```
void SObjectTreeGraphNode::MakeAllAddArrayPropertyPinButtons(TSharedPtr<SVerticalBox> Box,EEdGraphPinDirection Direction)
```

AST · строки 206–226

```
208 Объявляет — TArray<FArrayProperty*> ArrayProperties;
209 Вызывает ObjectGraphNode->GetArrayProperties(ArrayProperties, Direction)
210 Перебор — for (FArrayProperty* ArrayProperty : ArrayProperties)
212   Объявляет — TSharedRef<SWidget> AddPinButton = MakeAddArrayPropertyPinButton(ArrayProperty);
214   Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
215   Обновляет AddPinPadding.Top операцией += с 6.0f
217   Операция — Box->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-109813"></a>

## SObjectTreeGraphNode::MakeAddArrayPropertyPinButton

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 228 · function

```
TSharedRef<SWidget> SObjectTreeGraphNode::MakeAddArrayPropertyPinButton(FArrayProperty * ArrayProperty)
```

AST · строки 228–265

```
230 Объявляет — TSharedRef<SWidget> ButtonContent = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("AddPropertyPinButtonLabelFmt", "Add {0} pin"), FText::FromName(ArrayProperty->GetFName()))) .ColorAndOpacity(FLinearColor::White) ] +SHorizontalBox::Slot() .AutoWidth() . VAlign(VAlign_Center) . Padding(7, 0, 0, 0) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) ];
250 Объявляет — TSharedRef<SButton> AddPinButton = SNew(SButton) .ContentPadding(0.0f) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked(this, &SObjectTreeGraphNode::OnAddArrayPropertyPin, ArrayProperty) .IsEnabled(this, &SGraphNode::IsNodeEditable) .ToolTipText(FText::Format( LOCTEXT("AddPropertyPinButtonTooltipFmt", "Adds a new pin for the '{0}' property on this node"), FText::FromName(ArrayProperty->GetFName()))) [ ButtonContent ];
262 Вызывает AddPinButton->SetCursor( EMouseCursor::Hand )
264 Возвращает AddPinButton
```

<a id="sym-109814"></a>

## SObjectTreeGraphNode::OnAddArrayPropertyPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphNode.cpp, строка 267 · function

```
FReply SObjectTreeGraphNode::OnAddArrayPropertyPin(FArrayProperty * ArrayProperty)
```

AST · строки 267–280

```
269 Если (ObjectGraphNode)
271   Объявляет — UEdGraph* Graph = ObjectGraphNode->GetGraph();
272   Объявляет — const UObjectTreeGraphSchema* Schema = Cast<const UObjectTreeGraphSchema>(Graph->GetSchema());
274   Объявляет — UEdGraphPin* ArrayPin = ObjectGraphNode->GetPinForProperty(ArrayProperty);
275   Вызывает Schema->InsertArrayItemPin(ArrayPin, INDEX_NONE)
277   Вызывает UpdateGraphNode()
279 Возвращает FReply::Handled()
```

<a id="sym-109815"></a>

## SObjectTreeGraphTitleBar::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphTitleBar.cpp, строка 24 · function

```
void SObjectTreeGraphTitleBar::Construct(const FArguments & InArgs)
```

AST · строки 24–163

```
26 Записывает в Graph значение InArgs._Graph
27 Записывает в OnBreadcrumbClicked значение InArgs._OnBreadcrumbClicked
29 Объявляет — const ISlateStyle& AppStyle = FAppStyle::Get();
30 Объявляет — const FMargin BreadcrumbTrailPadding = FMargin(4.f, 2.f);
31 Объявляет — const FSlateBrush* BreadcrumbButtonImage = FAppStyle::GetBrush("BreadcrumbTrail.Delimiter");
33 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ];
41 Если (InArgs._HistoryNavigationWidget)
44   Операция — HorizontalBox->AddSlot() .AutoWidth() [ InArgs._HistoryNavigationWidget.ToSharedRef() ]
49   Операция — HorizontalBox->AddSlot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ]
59 Операция — HorizontalBox->AddSlot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 10.0f,5.0f ) .VAlign(VAlign_Center) [ // Icon. SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("GraphEditor.EventGraph_24x"))) ] +SHorizontalBox::Slot() .FillWidth(1.f) [ // Breadcrumb trail. SAssignNew(BreadcrumbTrailScrollBox, SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarVisibility(EVisibility::Collapsed) +SScrollBox::Slot() .Padding(0.f) .VAlign(VAlign_Center) [ // Root breadcrumb, defined by title text. SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(BreadcrumbTrailPadding) [ SNew(STextBlock) .Text(InArgs._TitleText) .TextStyle(AppStyle, TEXT("GraphBreadcrumbButtonText")) .Visibility(EVisibility::Visible) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(BreadcrumbButtonImage) .Visibility(EVisibility::Visible) ] // Graph name, defined by current graph. +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<UEdGraph*>) .ButtonStyle(AppStyle, "GraphBreadcrumbButton") .TextStyle(AppStyle, "GraphBreadcrumbButtonText") .ButtonContentPadding(BreadcrumbTrailPadding) .DelimiterImage(BreadcrumbButtonImage) .PersistentBreadcrumbs(true) .OnCrumbClicked(this, &SObjectTreeGraphTitleBar::OnBreadcrumbClickedImpl) ] ] ] ] ]
128 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("EventGraphTitleBar"))) [ HorizontalBox ] ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .AutoWidth() [ SAssignNew(GraphListView, SListView<TSharedPtr<FObjectTreeGraphInfo>>) .ListItemsSource(InArgs._GraphList) .OnGenerateRow(this, &SObjectTreeGraphTitleBar::GenerateGraphInfoRow) .SelectionMode( ESelectionMode::None ) .Visibility(EVisibility::Collapsed) ] ] ]
161 Вызывает RebuildBreadcrumbTrail()
162 Вызывает BreadcrumbTrailScrollBox->ScrollToEnd()
```

<a id="sym-109816"></a>

## SObjectTreeGraphTitleBar::GenerateGraphInfoRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphTitleBar.cpp, строка 165 · function

```
TSharedRef<ITableRow> SObjectTreeGraphTitleBar::GenerateGraphInfoRow(TSharedPtr<FObjectTreeGraphInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 165–187

```
167 Объявляет — const int32 FontSize = 9;
169 Объявляет — const FObjectTreeGraphInfo* GraphInfo = Item.Get();
171 Если (GraphInfo->GraphName.IsEmpty())
173   Возвращает SNew(STableRow<TSharedPtr<FObjectTreeGraphInfo>>, OwnerTable) [ SNew(SSpacer) ]
178 Иначе
180   Возвращает SNew(STableRow<TSharedPtr<FObjectTreeGraphInfo>>, OwnerTable) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", FontSize)) .Text(FText::FromString(GraphInfo->GraphName)) ]
```

<a id="sym-109817"></a>

## SObjectTreeGraphTitleBar::OnBreadcrumbClickedImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphTitleBar.cpp, строка 189 · function

```
void SObjectTreeGraphTitleBar::OnBreadcrumbClickedImpl(UEdGraph * const & Item)
```

Передаёт управление OnBreadcrumbClicked.ExecuteIfBound с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает OnBreadcrumbClicked.ExecuteIfBound(Item)
```

<a id="sym-109818"></a>

## SObjectTreeGraphTitleBar::RebuildBreadcrumbTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphTitleBar.cpp, строка 194 · function

```
void SObjectTreeGraphTitleBar::RebuildBreadcrumbTrail()
```

AST · строки 194–214

```
196 Объявляет — TArray<UEdGraph*> GraphStack;
197 Цикл — for (UEdGraph* OuterChain = Graph; OuterChain != nullptr; OuterChain = UEdGraph::GetOuterGraph(OuterChain))
199   Вызывает GraphStack.Push(OuterChain)
202 Вызывает BreadcrumbTrail->ClearCrumbs(false)
204 Объявляет — const UEdGraph* LastGraph = (GraphStack.Num() > 0 ? GraphStack.Last() : nullptr);
206 Цикл с условием — while (GraphStack.Num() > 0)
208   Объявляет — UEdGraph* CurGraph = GraphStack.Pop();
210   Объявляет — TAttribute<FText> TitleText = TAttribute<FText>::Create( TAttribute<FText>::FGetter::CreateStatic(&SObjectTreeGraphTitleBar::GetTitleForOneCrumb, LastGraph, (const UEdGraph*)CurGraph));
212   Вызывает BreadcrumbTrail->PushCrumb(TitleText, CurGraph)
```

<a id="sym-109819"></a>

## SObjectTreeGraphTitleBar::GetTitleForOneCrumb

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphTitleBar.cpp, строка 216 · function

```
FText SObjectTreeGraphTitleBar::GetTitleForOneCrumb(const UEdGraph * BaseGraph,const UEdGraph * CurGraph)
```

AST · строки 216–227

```
218 Объявляет — const UEdGraphSchema* Schema = CurGraph->GetSchema();
220 Объявляет — FGraphDisplayInfo DisplayInfo;
221 Вызывает Schema->GetGraphDisplayInformation(*CurGraph, DisplayInfo)
223 Объявляет — FFormatNamedArguments Args;
224 Вызывает Args.Add(TEXT("BreadcrumbDisplayName"), DisplayInfo.DisplayName)
225 Вызывает Args.Add(TEXT("BreadcrumbNotes"), FText::FromString(DisplayInfo.GetNotesAsString()))
226 Возвращает FText::Format(LOCTEXT("BreadcrumbTitle", "{BreadcrumbDisplayName} {BreadcrumbNotes}"), Args)
```

<a id="sym-109820"></a>

## SObjectTreeGraphToolboxEntry::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 18 · function

```
void SObjectTreeGraphToolboxEntry::Construct(const FArguments & InArgs)
```

AST · строки 18–94

```
20 Записывает в ObjectClass значение InArgs._ObjectClass
22 Если (ObjectClass)
24   Если (InArgs._GraphConfig)
26     Записывает в DisplayNameText значение InArgs._GraphConfig->GetDisplayNameText(ObjectClass)
28   Иначе
30     Записывает в DisplayNameText значение ObjectClass->GetDisplayNameText()
34 Объявляет — TSharedRef<FObjectTreeGraphEditorStyle> ObjectTreeStyle = FObjectTreeGraphEditorStyle::Get();
36 Объявляет — TSharedPtr<IToolTip> EntryToolTip = FEditorClassUtils::GetTooltip(ObjectClass);
37 Объявляет — TSharedRef<SWidget> DocWidget = FEditorClassUtils::GetDocumentationLinkWidget(ObjectClass);
39 Объявляет — const FButtonStyle& ButtonStyle = ObjectTreeStyle->GetWidgetStyle<FButtonStyle>("ObjectTreeGraphToolbox.Entry");
40 Записывает в NormalImage значение &ButtonStyle.Normal
41 Записывает в HoverImage значение &ButtonStyle.Hovered
42 Записывает в PressedImage значение &ButtonStyle.Pressed
44 Операция — ChildSlot .Padding(FMargin(8.f, 2.f, 12.f, 2.f)) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .BorderImage(ObjectTreeStyle->GetBrush("ObjectTreeGraphToolbox.Entry.Background")) .Cursor(EMouseCursor::GrabHand) .ToolTip(EntryToolTip) .Padding(0) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(0) [ SNew(SBorder) .BorderImage(ObjectTreeStyle->GetBrush("ObjectTreeGraphToolbox.Entry.LabelBack")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(8.f, 4.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(ObjectTreeStyle, "ObjectTreeGraphToolbox.Entry.Name") .Text(DisplayNameText) .HighlightText(InArgs._HighlightText) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ DocWidget ] ] ] ] ] +SOverlay::Slot() [ SNew(SBorder) .BorderImage(this, &SObjectTreeGraphToolboxEntry::GetBorder) .Cursor(EMouseCursor::GrabHand) .ToolTip(EntryToolTip) ] ]
```

<a id="sym-109821"></a>

## SObjectTreeGraphToolboxEntry::OnMouseButtonDown

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 96 · function

```
FReply SObjectTreeGraphToolboxEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 96–106

```
98 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
100   Записывает в bIsPressed значение true
102   Возвращает FReply::Handled().DetectDrag(SharedThis(this), MouseEvent.GetEffectingButton())
105 Возвращает FReply::Unhandled()
```

<a id="sym-109822"></a>

## SObjectTreeGraphToolboxEntry::OnMouseButtonUp

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 108 · function

```
FReply SObjectTreeGraphToolboxEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 108–116

```
110 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
112   Записывает в bIsPressed значение false
115 Возвращает FReply::Unhandled()
```

<a id="sym-109823"></a>

## SObjectTreeGraphToolboxEntry::OnDragDetected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 118 · function

```
FReply SObjectTreeGraphToolboxEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 118–130

```
120 Записывает в bIsPressed значение false
122 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
124   Возвращает FReply::Handled().BeginDragDrop(FObjectTreeClassDragDropOp::New(ObjectClass))
126 Иначе
128   Возвращает FReply::Handled()
```

<a id="sym-109824"></a>

## SObjectTreeGraphToolboxEntry::GetBorder

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 132 · function

```
const FSlateBrush * SObjectTreeGraphToolboxEntry::GetBorder() const
```

AST · строки 132–146

```
134 Если (bIsPressed)
136   Возвращает PressedImage
138 Иначе
138   Если (IsHovered())
140     Возвращает HoverImage
142   Иначе
144     Возвращает NormalImage
```

<a id="sym-109825"></a>

## SObjectTreeGraphToolbox::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 148 · function

```
void SObjectTreeGraphToolbox::Construct(const FArguments & InArgs)
```

AST · строки 148–182

```
150 Записывает в GraphConfig значение InArgs._GraphConfig
152 Записывает в SearchTextFilter значение MakeShareable(new FEntryTextFilter( FEntryTextFilter::FItemToStringArray::CreateSP(this, &SObjectTreeGraphToolbox::GetEntryStrings)))
155 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.f) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search")) .OnTextChanged(this, &SObjectTreeGraphToolbox::OnSearchTextChanged) .OnTextCommitted(this, &SObjectTreeGraphToolbox::OnSearchTextCommitted) ] ] +SVerticalBox::Slot() .Padding(0.f, 3.f) [ SAssignNew(ListView, SListView<UClass*>) .ListItemsSource(&FilteredItemSource) .OnGenerateRow(this, &SObjectTreeGraphToolbox::OnGenerateItemRow) ] ]
180 Записывает в bUpdateItemSource значение true
181 Записывает в bUpdateFilteredItemSource значение true
```

<a id="sym-109826"></a>

## SObjectTreeGraphToolbox::GetEntryStrings

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 184 · function

```
void SObjectTreeGraphToolbox::GetEntryStrings(const UClass * InItem,TArray<FString> & OutStrings)
```

AST · строки 184–188

```
186 Объявляет — FText DisplayNameText = GraphConfig.GetDisplayNameText(InItem);
187 Вызывает OutStrings.Add(DisplayNameText.ToString())
```

<a id="sym-109827"></a>

## SObjectTreeGraphToolbox::SetGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 190 · function

```
void SObjectTreeGraphToolbox::SetGraphConfig(const FObjectTreeGraphConfig & InGraphConfig)
```

AST · строки 190–194

```
192 Записывает в GraphConfig значение InGraphConfig
193 Записывает в bUpdateItemSource значение true
```

<a id="sym-109828"></a>

## SObjectTreeGraphToolbox::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 196 · function

```
void SObjectTreeGraphToolbox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 196–218

```
198 Если (bUpdateItemSource)
200   Вызывает UpdateItemSource()
203 Если (bUpdateItemSource || bUpdateFilteredItemSource)
205   Вызывает UpdateFilteredItemSource()
208 Объявляет — const bool bRequestListRefresh = bUpdateItemSource || bUpdateFilteredItemSource;
209 Записывает в bUpdateItemSource значение false
210 Записывает в bUpdateFilteredItemSource значение false
212 Если (bRequestListRefresh)
214   Вызывает ListView->RequestListRefresh()
217 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-109829"></a>

## SObjectTreeGraphToolbox::UpdateItemSource

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 220 · function

```
void SObjectTreeGraphToolbox::UpdateItemSource()
```

AST · строки 220–225

```
222 Вызывает ItemSource.Reset()
223 Вызывает GraphConfig.GetConnectableClasses(ItemSource, true)
224 Вызывает ItemSource.Sort([](UClass& A, UClass& B) { return A.GetFName().Compare(B.GetFName()) < 0; })
```

<a id="sym-109830"></a>

## SObjectTreeGraphToolbox::UpdateItemSource::__anonc227d7350102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 224 · function

```
SObjectTreeGraphToolbox::UpdateItemSource::__anonc227d7350102(UClass& A, UClass& B)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — []
224 Возвращает A.GetFName().Compare(B.GetFName()) < 0
```

<a id="sym-109831"></a>

## SObjectTreeGraphToolbox::UpdateFilteredItemSource

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 227 · function

```
void SObjectTreeGraphToolbox::UpdateFilteredItemSource()
```

AST · строки 227–245

```
229 Вызывает FilteredItemSource.Reset()
231 Если (!SearchTextFilter->GetRawFilterText().IsEmpty())
233   Перебор — for (UClass* Item : ItemSource)
235     Если (SearchTextFilter->PassesFilter(Item))
237       Вызывает FilteredItemSource.Add(Item)
241 Иначе
243   Записывает в FilteredItemSource значение ItemSource
```

<a id="sym-109832"></a>

## SObjectTreeGraphToolbox::OnGenerateItemRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 247 · function

```
TSharedRef<ITableRow> SObjectTreeGraphToolbox::OnGenerateItemRow(UClass * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 247–256

```
249 Возвращает SNew(STableRow<UClass*>, OwnerTable) [ SNew(SObjectTreeGraphToolboxEntry) .ObjectClass(Item) .GraphConfig(&GraphConfig) .HighlightText(this, &SObjectTreeGraphToolbox::GetHighlightText) ]
```

<a id="sym-109833"></a>

## SObjectTreeGraphToolbox::OnSearchTextChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 258 · function

```
void SObjectTreeGraphToolbox::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 258–264

```
260 Вызывает SearchTextFilter->SetRawFilterText(InFilterText)
261 Вызывает SearchBox->SetError(SearchTextFilter->GetFilterErrorText())
263 Записывает в bUpdateFilteredItemSource значение true
```

<a id="sym-109834"></a>

## SObjectTreeGraphToolbox::OnSearchTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 266 · function

```
void SObjectTreeGraphToolbox::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

Передаёт управление OnSearchTextChanged с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает OnSearchTextChanged(InFilterText)
```

<a id="sym-109835"></a>

## SObjectTreeGraphToolbox::GetHighlightText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Editors/SObjectTreeGraphToolbox.cpp, строка 271 · function

```
FText SObjectTreeGraphToolbox::GetHighlightText() const
```

Возвращает результат SearchTextFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает SearchTextFilter->GetRawFilterText()
```

<a id="sym-109836"></a>

## UCameraAssetFactory::UCameraAssetFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraAssetFactory.cpp, строка 13 · function

```
UCameraAssetFactory::UCameraAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в SupportedClass значение UCameraAsset::StaticClass()
```

<a id="sym-109837"></a>

## UCameraAssetFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraAssetFactory.cpp, строка 21 · function

```
UObject * UCameraAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 21–36

```
23 Объявляет — UCameraAsset* NewCameraAsset = NewObject<UCameraAsset>(Parent, Class, Name, Flags | RF_Transactional);
25 Если (CameraDirectorClass)
27   Объявляет — UCameraDirector* NewCameraDirector = NewObject<UCameraDirector>(NewCameraAsset, CameraDirectorClass, NAME_None, RF_Transactional);
28   Вызывает NewCameraAsset->SetCameraDirector(NewCameraDirector)
31   Объявляет — FCameraDirectorFactoryCreateParams CreateParams;
32   Вызывает NewCameraDirector->FactoryCreateAsset(CreateParams)
35 Возвращает NewCameraAsset
```

<a id="sym-109838"></a>

## UCameraAssetFactory::ConfigureProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraAssetFactory.cpp, строка 38 · function

```
bool UCameraAssetFactory::ConfigureProperties()
```

AST · строки 38–52

```
40 Объявляет — using namespace UE::Cameras;
42 Объявляет — FCameraDirectorClassPicker Picker;
44 Записывает в CameraDirectorClass значение nullptr
45 Объявляет — TSubclassOf<UCameraDirector> ChosenClass;
46 Объявляет — const bool bPressedOk = Picker.PickCameraDirectorClass(ChosenClass);
47 Если (bPressedOk)
49   Записывает в CameraDirectorClass значение ChosenClass
51 Возвращает bPressedOk
```

<a id="sym-109839"></a>

## UCameraAssetFactory::ShouldShowInNewMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraAssetFactory.cpp, строка 54 · function

```
bool UCameraAssetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-109840"></a>

## UCameraAssetFactory::UCameraAssetFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraAssetFactory.h, строка 22 · prototype

```
UCameraAssetFactory::UCameraAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0110.md#sym-109836)

<a id="sym-109841"></a>

## UCameraAssetFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraAssetFactory.h, строка 25 · prototype

```
UObject * UCameraAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0110.md#sym-109837)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-109842"></a>

## UCameraAssetFactory::ConfigureProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraAssetFactory.h, строка 26 · prototype

```
bool UCameraAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0110.md#sym-109838)

<a id="sym-109843"></a>

## UCameraAssetFactory::ShouldShowInNewMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraAssetFactory.h, строка 27 · prototype

```
bool UCameraAssetFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109839)

<a id="sym-109844"></a>

## UCameraRigAssetFactory::UCameraRigAssetFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigAssetFactory.cpp, строка 11 · function

```
UCameraRigAssetFactory::UCameraRigAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
16 Записывает в SupportedClass значение UCameraRigAsset::StaticClass()
```

<a id="sym-109845"></a>

## UCameraRigAssetFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigAssetFactory.cpp, строка 19 · function

```
UObject * UCameraRigAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–23

```
21 Объявляет — UCameraRigAsset* NewCameraRig = NewObject<UCameraRigAsset>(Parent, Class, Name, Flags | RF_Transactional);
22 Возвращает NewCameraRig
```

<a id="sym-109846"></a>

## UCameraRigAssetFactory::ConfigureProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigAssetFactory.cpp, строка 25 · function

```
bool UCameraRigAssetFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-109847"></a>

## UCameraRigAssetFactory::ShouldShowInNewMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigAssetFactory.cpp, строка 30 · function

```
bool UCameraRigAssetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-109848"></a>

## UCameraRigAssetFactory::UCameraRigAssetFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigAssetFactory.h, строка 19 · prototype

```
UCameraRigAssetFactory::UCameraRigAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0110.md#sym-109844)

<a id="sym-109849"></a>

## UCameraRigAssetFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigAssetFactory.h, строка 22 · prototype

```
UObject * UCameraRigAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0110.md#sym-109845)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-109850"></a>

## UCameraRigAssetFactory::ConfigureProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigAssetFactory.h, строка 23 · prototype

```
bool UCameraRigAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0110.md#sym-109846)

<a id="sym-109851"></a>

## UCameraRigAssetFactory::ShouldShowInNewMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigAssetFactory.h, строка 24 · prototype

```
bool UCameraRigAssetFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109847)

<a id="sym-109852"></a>

## UCameraRigProxyAssetFactory::UCameraRigProxyAssetFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigProxyAssetFactory.cpp, строка 11 · function

```
UCameraRigProxyAssetFactory::UCameraRigProxyAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
16 Записывает в SupportedClass значение UCameraRigProxyAsset::StaticClass()
```

<a id="sym-109853"></a>

## UCameraRigProxyAssetFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigProxyAssetFactory.cpp, строка 19 · function

```
UObject * UCameraRigProxyAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–23

```
21 Объявляет — UCameraRigProxyAsset* NewCameraRig = NewObject<UCameraRigProxyAsset>(Parent, Class, Name, Flags | RF_Transactional);
22 Возвращает NewCameraRig
```

<a id="sym-109854"></a>

## UCameraRigProxyAssetFactory::ConfigureProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigProxyAssetFactory.cpp, строка 25 · function

```
bool UCameraRigProxyAssetFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-109855"></a>

## UCameraRigProxyAssetFactory::ShouldShowInNewMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigProxyAssetFactory.cpp, строка 30 · function

```
bool UCameraRigProxyAssetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-109856"></a>

## UCameraRigProxyAssetFactory::UCameraRigProxyAssetFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigProxyAssetFactory.h, строка 19 · prototype

```
UCameraRigProxyAssetFactory::UCameraRigProxyAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0110.md#sym-109852)

<a id="sym-109857"></a>

## UCameraRigProxyAssetFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigProxyAssetFactory.h, строка 22 · prototype

```
UObject * UCameraRigProxyAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0110.md#sym-109853)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-109858"></a>

## UCameraRigProxyAssetFactory::ConfigureProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigProxyAssetFactory.h, строка 23 · prototype

```
bool UCameraRigProxyAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0110.md#sym-109854)

<a id="sym-109859"></a>

## UCameraRigProxyAssetFactory::ShouldShowInNewMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraRigProxyAssetFactory.h, строка 24 · prototype

```
bool UCameraRigProxyAssetFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109855)

<a id="sym-109860"></a>

## UCameraShakeAssetFactory::UCameraShakeAssetFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraShakeAssetFactory.cpp, строка 11 · function

```
UCameraShakeAssetFactory::UCameraShakeAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
16 Записывает в SupportedClass значение UCameraShakeAsset::StaticClass()
```

<a id="sym-109861"></a>

## UCameraShakeAssetFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraShakeAssetFactory.cpp, строка 19 · function

```
UObject * UCameraShakeAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–23

```
21 Объявляет — UCameraShakeAsset* NewCameraShake = NewObject<UCameraShakeAsset>(Parent, Class, Name, Flags | RF_Transactional);
22 Возвращает NewCameraShake
```

<a id="sym-109862"></a>

## UCameraShakeAssetFactory::ConfigureProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraShakeAssetFactory.cpp, строка 25 · function

```
bool UCameraShakeAssetFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-109863"></a>

## UCameraShakeAssetFactory::ShouldShowInNewMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraShakeAssetFactory.cpp, строка 30 · function

```
bool UCameraShakeAssetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-109864"></a>

## UCameraShakeAssetFactory::UCameraShakeAssetFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraShakeAssetFactory.h, строка 19 · prototype

```
UCameraShakeAssetFactory::UCameraShakeAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0110.md#sym-109860)

<a id="sym-109865"></a>

## UCameraShakeAssetFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraShakeAssetFactory.h, строка 22 · prototype

```
UObject * UCameraShakeAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0110.md#sym-109861)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-109866"></a>

## UCameraShakeAssetFactory::ConfigureProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraShakeAssetFactory.h, строка 23 · prototype

```
bool UCameraShakeAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0110.md#sym-109862)

<a id="sym-109867"></a>

## UCameraShakeAssetFactory::ShouldShowInNewMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraShakeAssetFactory.h, строка 24 · prototype

```
bool UCameraShakeAssetFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109863)

<a id="sym-109868"></a>

## UCameraVariableCollectionFactory::UCameraVariableCollectionFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraVariableCollectionFactory.cpp, строка 11 · function

```
UCameraVariableCollectionFactory::UCameraVariableCollectionFactory(const FObjectInitializer & ObjectInit)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInit)
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
16 Записывает в SupportedClass значение UCameraVariableCollection::StaticClass()
```

<a id="sym-109869"></a>

## UCameraVariableCollectionFactory::GetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraVariableCollectionFactory.cpp, строка 19 · function

```
FText UCameraVariableCollectionFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Camera Variable Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("DisplayName", "Camera Variable Collection")
```

<a id="sym-109870"></a>

## UCameraVariableCollectionFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraVariableCollectionFactory.cpp, строка 24 · function

```
UObject * UCameraVariableCollectionFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–28

```
26 Объявляет — UCameraVariableCollection* NewVariableCollection = NewObject<UCameraVariableCollection>(Parent, Class, Name, Flags | RF_Transactional);
27 Возвращает NewVariableCollection
```

<a id="sym-109871"></a>

## UCameraVariableCollectionFactory::UCameraVariableCollectionFactory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraVariableCollectionFactory.h, строка 21 · prototype

```
UCameraVariableCollectionFactory::UCameraVariableCollectionFactory(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109868)

<a id="sym-109872"></a>

## UCameraVariableCollectionFactory::GetDisplayName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraVariableCollectionFactory.h, строка 24 · prototype

```
FText UCameraVariableCollectionFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109869)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-109873"></a>

## UCameraVariableCollectionFactory::FactoryCreateNew

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Factories/CameraVariableCollectionFactory.h, строка 25 · prototype

```
UObject * UCameraVariableCollectionFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0110.md#sym-109870)

<a id="sym-109874"></a>

## UE::Cameras::FCameraAssetFamily::FCameraAssetFamily

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.cpp, строка 16 · function

```
UE::Cameras::FCameraAssetFamily::FCameraAssetFamily(UCameraAsset * InRootAsset)
```

AST · строки 16–20

```
17 Инициализирует — : RootAsset(InRootAsset)
19 Вызывает ensure(InRootAsset)
```

<a id="sym-109875"></a>

## UE::Cameras::FCameraAssetFamily::GetRootAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.cpp, строка 22 · function

```
UObject * UE::Cameras::FCameraAssetFamily::GetRootAsset() const
```

AST · строки 22–25

```
24 Возвращает RootAsset
```

<a id="sym-109876"></a>

## UE::Cameras::FCameraAssetFamily::GetAssetTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.cpp, строка 27 · function

```
void UE::Cameras::FCameraAssetFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

AST · строки 27–33

```
29 Вызывает OutAssetTypes.Add(UCameraAsset::StaticClass())
30 Вызывает OutAssetTypes.Add(UCameraDirector::StaticClass())
31 Вызывает OutAssetTypes.Add(UCameraRigAsset::StaticClass())
32 Вызывает OutAssetTypes.Add(UCameraRigProxyAsset::StaticClass())
```

<a id="sym-109877"></a>

## UE::Cameras::FCameraAssetFamily::FindAssetsOfType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.cpp, строка 35 · function

```
void UE::Cameras::FCameraAssetFamily::FindAssetsOfType(UClass * InAssetType,TArray<FAssetData> & OutAssets) const
```

AST · строки 35–100

```
37 Если (!RootAsset)
39   Завершает вызов без значения
42 Если (InAssetType == UCameraAsset::StaticClass())
44   Вызывает OutAssets.Add(RootAsset)
45   Завершает вызов без значения
48 Объявляет — UCameraDirector* CameraDirector = RootAsset->GetCameraDirector();
49 Если (!CameraDirector)
51   Завершает вызов без значения
54 Если (InAssetType == UCameraDirector::StaticClass())
56   Объявляет — TArray<FAssetData> ThisAsset{ FAssetData(RootAsset) };
57   Объявляет — TArray<FAssetData> ExternalCameraDirectors;
58   Вызывает FGameplayCamerasFamilyHelper::GetExternalCameraDirectorAssets(ThisAsset, OutAssets)
59   Завершает вызов без значения
62 Объявляет — TSet<UCameraRigAsset*> AllCameraRigs;
63 Объявляет — TSet<UCameraRigProxyAsset*> AllCameraRigProxies;
67 Объявляет — FCameraDirectorRigUsageInfo UsageInfo;
68 Вызывает CameraDirector->GatherRigUsageInfo(UsageInfo)
70 Вызывает AllCameraRigs.Append(UsageInfo.CameraRigs)
71 Вызывает AllCameraRigProxies.Append(UsageInfo.CameraRigProxies)
74 Перебор — for (const FCameraRigProxyRedirectTableEntry& Entry : CameraDirector->CameraRigProxyRedirectTable.Entries)
76   Если (Entry.CameraRigProxy)
78     Вызывает AllCameraRigProxies.Add(Entry.CameraRigProxy)
80   Если (Entry.CameraRig)
82     Вызывает AllCameraRigs.Add(Entry.CameraRig)
86 Если (InAssetType == UCameraRigAsset::StaticClass())
88   Перебор — for (UCameraRigAsset* CameraRig : AllCameraRigs)
90     Вызывает OutAssets.Add(FAssetData(CameraRig))
93 Иначе
93   Если (InAssetType == UCameraRigProxyAsset::StaticClass())
95     Перебор — for (UCameraRigProxyAsset* CameraRigProxy : AllCameraRigProxies)
97       Вызывает OutAssets.Add(FAssetData(CameraRigProxy))
```

<a id="sym-109878"></a>

## UE::Cameras::FCameraAssetFamily::GetAssetTypeTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.cpp, строка 102 · function

```
FText UE::Cameras::FCameraAssetFamily::GetAssetTypeTooltip(UClass * InAssetType) const
```

AST · строки 102–113

```
104 Если (InAssetType == UCameraRigAsset::StaticClass())
106   Возвращает LOCTEXT("CameraRigAssetTypeTooltip", "Open camera rigs referenced by this asset.")
108 Иначе
108   Если (InAssetType == UCameraRigProxyAsset::StaticClass())
110     Возвращает LOCTEXT("CameraRigProxyAssetTypeTooltip", "Open camera rig proxies referenced by this asset.")
112 Возвращает FText()
```

<a id="sym-109879"></a>

## UE::Cameras::FCameraAssetFamily::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.cpp, строка 115 · function

```
const FSlateBrush * UE::Cameras::FCameraAssetFamily::GetAssetIcon(UClass * InAssetType) const
```

Возвращает результат FGameplayCamerasFamilyHelper::GetAssetIcon с аргументами InAssetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FGameplayCamerasFamilyHelper::GetAssetIcon(InAssetType)
```

<a id="sym-109880"></a>

## UE::Cameras::FCameraAssetFamily::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.cpp, строка 120 · function

```
FSlateColor UE::Cameras::FCameraAssetFamily::GetAssetTint(UClass * InAssetType) const
```

Возвращает результат FGameplayCamerasFamilyHelper::GetAssetTint с аргументами InAssetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FGameplayCamerasFamilyHelper::GetAssetTint(InAssetType)
```

<a id="sym-109881"></a>

## UE::Cameras::FCameraAssetFamily::FCameraAssetFamily

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.h, строка 16 · prototype

```
UE::Cameras::FCameraAssetFamily::FCameraAssetFamily(UCameraAsset * InRootAsset)
```

[Разбор связанной реализации](symbols-0110.md#sym-109874)

<a id="sym-109882"></a>

## UE::Cameras::FCameraAssetFamily::GetRootAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.h, строка 19 · prototype

```
UObject * UE::Cameras::FCameraAssetFamily::GetRootAsset() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109875)

Комментарий исходника

```
IGameplayCamerasFamily interface.
```

<a id="sym-109883"></a>

## UE::Cameras::FCameraAssetFamily::GetAssetTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.h, строка 20 · prototype

```
void UE::Cameras::FCameraAssetFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109876)

<a id="sym-109884"></a>

## UE::Cameras::FCameraAssetFamily::FindAssetsOfType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.h, строка 21 · prototype

```
void UE::Cameras::FCameraAssetFamily::FindAssetsOfType(UClass * InAssetType,TArray<FAssetData> & OutAssets) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109877)

<a id="sym-109885"></a>

## UE::Cameras::FCameraAssetFamily::GetAssetTypeTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.h, строка 22 · prototype

```
FText UE::Cameras::FCameraAssetFamily::GetAssetTypeTooltip(UClass * InAssetType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109878)

<a id="sym-109886"></a>

## UE::Cameras::FCameraAssetFamily::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.h, строка 23 · prototype

```
const FSlateBrush * UE::Cameras::FCameraAssetFamily::GetAssetIcon(UClass * InAssetType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109879)

<a id="sym-109887"></a>

## UE::Cameras::FCameraAssetFamily::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraAssetFamily.h, строка 24 · prototype

```
FSlateColor UE::Cameras::FCameraAssetFamily::GetAssetTint(UClass * InAssetType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109880)

<a id="sym-109888"></a>

## UE::Cameras::FCameraRigAssetFamily::FCameraRigAssetFamily

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.cpp, строка 17 · function

```
UE::Cameras::FCameraRigAssetFamily::FCameraRigAssetFamily(UCameraRigAsset * InRootAsset)
```

AST · строки 17–21

```
18 Инициализирует — : RootAsset(InRootAsset)
20 Вызывает ensure(InRootAsset)
```

<a id="sym-109889"></a>

## UE::Cameras::FCameraRigAssetFamily::GetRootAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.cpp, строка 23 · function

```
UObject * UE::Cameras::FCameraRigAssetFamily::GetRootAsset() const
```

AST · строки 23–26

```
25 Возвращает RootAsset
```

<a id="sym-109890"></a>

## UE::Cameras::FCameraRigAssetFamily::GetAssetTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.cpp, строка 28 · function

```
void UE::Cameras::FCameraRigAssetFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

AST · строки 28–33

```
30 Вызывает OutAssetTypes.Add(UCameraAsset::StaticClass())
31 Вызывает OutAssetTypes.Add(UCameraDirector::StaticClass())
32 Вызывает OutAssetTypes.Add(UCameraRigAsset::StaticClass())
```

<a id="sym-109891"></a>

## UE::Cameras::FCameraRigAssetFamily::FindAssetsOfType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.cpp, строка 35 · function

```
void UE::Cameras::FCameraRigAssetFamily::FindAssetsOfType(UClass * InAssetType,TArray<FAssetData> & OutAssets) const
```

AST · строки 35–56

```
37 Если (!RootAsset)
39   Завершает вызов без значения
42 Если (InAssetType == UCameraRigAsset::StaticClass())
44   Вызывает OutAssets.Add(RootAsset)
46 Иначе
46   Если (InAssetType == UCameraAsset::StaticClass())
48     Вызывает FGameplayCamerasFamilyHelper::FindRelatedCameraAssets(RootAsset, OutAssets)
50   Иначе
50     Если (InAssetType == UCameraDirector::StaticClass())
52       Объявляет — TArray<FAssetData> CameraAssets;
53       Вызывает FGameplayCamerasFamilyHelper::FindRelatedCameraAssets(RootAsset, CameraAssets)
54       Вызывает FGameplayCamerasFamilyHelper::GetExternalCameraDirectorAssets(CameraAssets, OutAssets)
```

<a id="sym-109892"></a>

## UE::Cameras::FCameraRigAssetFamily::GetAssetTypeTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.cpp, строка 58 · function

```
FText UE::Cameras::FCameraRigAssetFamily::GetAssetTypeTooltip(UClass * InAssetType) const
```

AST · строки 58–65

```
60 Если (InAssetType == UCameraAsset::StaticClass())
62   Возвращает LOCTEXT("CameraAssetTypeTooltip", "Open camera assets referencing this asset.")
64 Возвращает FText()
```

<a id="sym-109893"></a>

## UE::Cameras::FCameraRigAssetFamily::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.cpp, строка 67 · function

```
const FSlateBrush * UE::Cameras::FCameraRigAssetFamily::GetAssetIcon(UClass * InAssetType) const
```

Возвращает результат FGameplayCamerasFamilyHelper::GetAssetIcon с аргументами InAssetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает FGameplayCamerasFamilyHelper::GetAssetIcon(InAssetType)
```

<a id="sym-109894"></a>

## UE::Cameras::FCameraRigAssetFamily::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.cpp, строка 72 · function

```
FSlateColor UE::Cameras::FCameraRigAssetFamily::GetAssetTint(UClass * InAssetType) const
```

Возвращает результат FGameplayCamerasFamilyHelper::GetAssetTint с аргументами InAssetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FGameplayCamerasFamilyHelper::GetAssetTint(InAssetType)
```

<a id="sym-109895"></a>

## UE::Cameras::FCameraRigAssetFamily::FCameraRigAssetFamily

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.h, строка 16 · prototype

```
UE::Cameras::FCameraRigAssetFamily::FCameraRigAssetFamily(UCameraRigAsset * InRootAsset)
```

[Разбор связанной реализации](symbols-0110.md#sym-109888)

<a id="sym-109896"></a>

## UE::Cameras::FCameraRigAssetFamily::GetRootAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.h, строка 19 · prototype

```
UObject * UE::Cameras::FCameraRigAssetFamily::GetRootAsset() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109889)

Комментарий исходника

```
IGameplayCamerasFamily interface.
```

<a id="sym-109897"></a>

## UE::Cameras::FCameraRigAssetFamily::GetAssetTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.h, строка 20 · prototype

```
void UE::Cameras::FCameraRigAssetFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109890)

<a id="sym-109898"></a>

## UE::Cameras::FCameraRigAssetFamily::FindAssetsOfType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.h, строка 21 · prototype

```
void UE::Cameras::FCameraRigAssetFamily::FindAssetsOfType(UClass * InAssetType,TArray<FAssetData> & OutAssets) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109891)

<a id="sym-109899"></a>

## UE::Cameras::FCameraRigAssetFamily::GetAssetTypeTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.h, строка 22 · prototype

```
FText UE::Cameras::FCameraRigAssetFamily::GetAssetTypeTooltip(UClass * InAssetType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109892)

<a id="sym-109900"></a>

## UE::Cameras::FCameraRigAssetFamily::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.h, строка 23 · prototype

```
const FSlateBrush * UE::Cameras::FCameraRigAssetFamily::GetAssetIcon(UClass * InAssetType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109893)

<a id="sym-109901"></a>

## UE::Cameras::FCameraRigAssetFamily::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigAssetFamily.h, строка 24 · prototype

```
FSlateColor UE::Cameras::FCameraRigAssetFamily::GetAssetTint(UClass * InAssetType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109894)

<a id="sym-109902"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::FCameraRigProxyAssetFamily

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.cpp, строка 16 · function

```
UE::Cameras::FCameraRigProxyAssetFamily::FCameraRigProxyAssetFamily(UCameraRigProxyAsset * InRootAsset)
```

AST · строки 16–20

```
17 Инициализирует — : RootAsset(InRootAsset)
19 Вызывает ensure(InRootAsset)
```

<a id="sym-109903"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetRootAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.cpp, строка 22 · function

```
UObject * UE::Cameras::FCameraRigProxyAssetFamily::GetRootAsset() const
```

AST · строки 22–25

```
24 Возвращает RootAsset
```

<a id="sym-109904"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.cpp, строка 27 · function

```
void UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

AST · строки 27–32

```
29 Вызывает OutAssetTypes.Add(UCameraAsset::StaticClass())
30 Вызывает OutAssetTypes.Add(UCameraDirector::StaticClass())
31 Вызывает OutAssetTypes.Add(UCameraRigProxyAsset::StaticClass())
```

<a id="sym-109905"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::FindAssetsOfType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.cpp, строка 34 · function

```
void UE::Cameras::FCameraRigProxyAssetFamily::FindAssetsOfType(UClass * InAssetType,TArray<FAssetData> & OutAssets) const
```

AST · строки 34–55

```
36 Если (!RootAsset)
38   Завершает вызов без значения
41 Если (InAssetType == UCameraRigProxyAsset::StaticClass())
43   Вызывает OutAssets.Add(RootAsset)
45 Иначе
45   Если (InAssetType == UCameraAsset::StaticClass())
47     Вызывает FGameplayCamerasFamilyHelper::FindRelatedCameraAssets(RootAsset, OutAssets)
49   Иначе
49     Если (InAssetType == UCameraDirector::StaticClass())
51       Объявляет — TArray<FAssetData> CameraAssets;
52       Вызывает FGameplayCamerasFamilyHelper::FindRelatedCameraAssets(RootAsset, CameraAssets)
53       Вызывает FGameplayCamerasFamilyHelper::GetExternalCameraDirectorAssets(CameraAssets, OutAssets)
```

<a id="sym-109906"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTypeTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.cpp, строка 57 · function

```
FText UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTypeTooltip(UClass * InAssetType) const
```

AST · строки 57–64

```
59 Если (InAssetType == UCameraAsset::StaticClass())
61   Возвращает LOCTEXT("CameraRigAssetTypeTooltip", "Open camera assets referencing this asset.")
63 Возвращает FText()
```

<a id="sym-109907"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.cpp, строка 66 · function

```
const FSlateBrush * UE::Cameras::FCameraRigProxyAssetFamily::GetAssetIcon(UClass * InAssetType) const
```

Возвращает результат FGameplayCamerasFamilyHelper::GetAssetIcon с аргументами InAssetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FGameplayCamerasFamilyHelper::GetAssetIcon(InAssetType)
```

<a id="sym-109908"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.cpp, строка 71 · function

```
FSlateColor UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTint(UClass * InAssetType) const
```

Возвращает результат FGameplayCamerasFamilyHelper::GetAssetTint с аргументами InAssetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FGameplayCamerasFamilyHelper::GetAssetTint(InAssetType)
```

<a id="sym-109909"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::FCameraRigProxyAssetFamily

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.h, строка 16 · prototype

```
UE::Cameras::FCameraRigProxyAssetFamily::FCameraRigProxyAssetFamily(UCameraRigProxyAsset * InRootAsset)
```

[Разбор связанной реализации](symbols-0110.md#sym-109902)

<a id="sym-109910"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetRootAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.h, строка 19 · prototype

```
UObject * UE::Cameras::FCameraRigProxyAssetFamily::GetRootAsset() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109903)

Комментарий исходника

```
IGameplayCamerasFamily interface.
```

<a id="sym-109911"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.h, строка 20 · prototype

```
void UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109904)

<a id="sym-109912"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::FindAssetsOfType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.h, строка 21 · prototype

```
void UE::Cameras::FCameraRigProxyAssetFamily::FindAssetsOfType(UClass * InAssetType,TArray<FAssetData> & OutAssets) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109905)

<a id="sym-109913"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTypeTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.h, строка 22 · prototype

```
FText UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTypeTooltip(UClass * InAssetType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109906)

<a id="sym-109914"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.h, строка 23 · prototype

```
const FSlateBrush * UE::Cameras::FCameraRigProxyAssetFamily::GetAssetIcon(UClass * InAssetType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109907)

<a id="sym-109915"></a>

## UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/CameraRigProxyAssetFamily.h, строка 24 · prototype

```
FSlateColor UE::Cameras::FCameraRigProxyAssetFamily::GetAssetTint(UClass * InAssetType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109908)

<a id="sym-109916"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.cpp, строка 17 · function

```
const FSlateBrush * UE::Cameras::FGameplayCamerasFamilyHelper::GetAssetIcon(UClass * InAssetType)
```

AST · строки 17–36

```
19 Если (InAssetType == UCameraAsset::StaticClass())
21   Возвращает FGameplayCamerasEditorStyle::Get()->GetBrush("Family.CameraAsset")
23 Иначе
23   Если (InAssetType == UCameraDirector::StaticClass())
25     Возвращает FGameplayCamerasEditorStyle::Get()->GetBrush("Family.CameraDirector")
27   Иначе
27     Если (InAssetType == UCameraRigAsset::StaticClass())
29       Возвращает FGameplayCamerasEditorStyle::Get()->GetBrush("Family.CameraRigAsset")
31     Иначе
31       Если (InAssetType == UCameraRigProxyAsset::StaticClass())
33         Возвращает FGameplayCamerasEditorStyle::Get()->GetBrush("Family.CameraRigProxyAsset")
35 Возвращает nullptr
```

<a id="sym-109917"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.cpp, строка 38 · function

```
FSlateColor UE::Cameras::FGameplayCamerasFamilyHelper::GetAssetTint(UClass * InAssetType)
```

AST · строки 38–62

```
40 Объявляет — static const FColor Teal(23, 126, 137);
41 Объявляет — static const FColor MidnightGreen(8, 76, 97);
42 Объявляет — static const FColor Poppy(219, 58, 52);
43 Объявляет — static const FColor Sunglow(255, 200, 87);
45 Если (InAssetType == UCameraAsset::StaticClass())
47   Возвращает FSlateColor(Sunglow)
49 Иначе
49   Если (InAssetType == UCameraDirector::StaticClass())
51     Возвращает FSlateColor(Poppy)
53   Иначе
53     Если (InAssetType == UCameraRigAsset::StaticClass())
55       Возвращает FSlateColor(Teal)
57     Иначе
57       Если (InAssetType == UCameraRigProxyAsset::StaticClass())
59         Возвращает FSlateColor(MidnightGreen)
61 Возвращает FSlateColor()
```

<a id="sym-109918"></a>

## UE::Cameras::Internal::FindRelatedCameraAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.cpp, строка 67 · function

```
void UE::Cameras::Internal::FindRelatedCameraAssets(UObject * Object,FName TagName,TFunctionRef<bool (const FCameraDirectorRigUsageInfo &)> ContainsPredicate,TArray<FAssetData> & OutCameraAssets)
```

AST · строки 67–115

```
69 Объявляет — const FName RootPackageName = Object->GetPackage()->GetFName();
71 Объявляет — TArray<FAssetData> AllCameraAssets;
72 Объявляет — IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
73 Вызывает AssetRegistry.GetAssetsByClass(UCameraAsset::StaticClass()->GetClassPathName(), AllCameraAssets)
74 Перебор — for (const FAssetData& CameraAsset : AllCameraAssets)
81   Объявляет — bool bUseObjectDirectly = (CameraAsset.IsAssetLoaded());
82   Если (!bUseObjectDirectly)
84     Объявляет — FString UsedReferencesTag = CameraAsset.GetTagValueRef<FString>(TagName);
85     Если (!UsedReferencesTag.IsEmpty())
87       Объявляет — TArray<FString> UsedReferences;
88       Вызывает UsedReferencesTag.ParseIntoArrayLines(UsedReferences)
89       Если (UsedReferences.Contains(RootPackageName))
91         Вызывает OutCameraAssets.Add(CameraAsset)
94     Иначе
94       Если (!CameraAsset.FindTag(TagName))
96         Записывает в bUseObjectDirectly значение true
99   Если (bUseObjectDirectly)
101     Если (UCameraAsset* LoadedCameraAsset = Cast<UCameraAsset>(CameraAsset.GetAsset()))
103       Если (UCameraDirector* LoadedCameraDirector = LoadedCameraAsset->GetCameraDirector())
105         Объявляет — FCameraDirectorRigUsageInfo UsageInfo;
106         Вызывает LoadedCameraDirector->GatherRigUsageInfo(UsageInfo)
107         Если (ContainsPredicate(UsageInfo))
109           Вызывает OutCameraAssets.Add(CameraAsset)
```

<a id="sym-109919"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.cpp, строка 119 · function

```
void UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets(UCameraRigAsset * CameraRig,TArray<FAssetData> & OutCameraAssets)
```

AST · строки 119–126

```
121 Вызывает Internal::FindRelatedCameraAssets( CameraRig, TEXT("UsedCameraRigs"), [CameraRig](const FCameraDirectorRigUsageInfo& UsageInfo) { return UsageInfo.CameraRigs.Contains(CameraRig); }, OutCameraAssets)
```

<a id="sym-109920"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets::__anon3639a9d80102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.cpp, строка 124 · function

```
UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets::__anon3639a9d80102(const FCameraDirectorRigUsageInfo& UsageInfo)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [CameraRig]
124 Возвращает UsageInfo.CameraRigs.Contains(CameraRig)
```

<a id="sym-109921"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.cpp, строка 128 · function

```
void UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets(UCameraRigProxyAsset * CameraRigProxy,TArray<FAssetData> & OutCameraAssets)
```

AST · строки 128–135

```
130 Вызывает Internal::FindRelatedCameraAssets( CameraRigProxy, TEXT("UsedCameraRigProxies"), [CameraRigProxy](const FCameraDirectorRigUsageInfo& UsageInfo) { return UsageInfo.CameraRigProxies.Contains(CameraRigProxy); }, OutCameraAssets)
```

<a id="sym-109922"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets::__anon3639a9d80202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.cpp, строка 133 · function

```
UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets::__anon3639a9d80202(const FCameraDirectorRigUsageInfo& UsageInfo)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [CameraRigProxy]
133 Возвращает UsageInfo.CameraRigProxies.Contains(CameraRigProxy)
```

<a id="sym-109923"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::GetExternalCameraDirectorAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.cpp, строка 137 · function

```
void UE::Cameras::FGameplayCamerasFamilyHelper::GetExternalCameraDirectorAssets(TArrayView<FAssetData> CameraAssets,TArray<FAssetData> & OutExternalCameraDirectors)
```

AST · строки 137–168

```
139 Объявляет — IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
141 Перебор — for (const FAssetData& CameraAsset : CameraAssets)
143   Объявляет — FString ExternalDirectorName = CameraAsset.GetTagValueRef<FString>(TEXT("ExternalDirector"));
144   Если (CameraAsset.IsAssetLoaded())
147     Если (UCameraAsset* LoadedCameraAsset = Cast<UCameraAsset>(CameraAsset.GetAsset()))
149       Если (UCameraDirector* CameraDirector = LoadedCameraAsset->GetCameraDirector())
151         Объявляет — FAssetRegistryTagsContextData ContextData(LoadedCameraAsset);
152         Объявляет — FAssetRegistryTagsContext Context(ContextData);
153         Вызывает CameraDirector->ExtendAssetRegistryTags(Context)
155         Если (UObject::FAssetRegistryTag* NewTag = Context.FindTag(TEXT("ExternalDirector")))
157           Записывает в ExternalDirectorName значение NewTag->Value
162   Если (!ExternalDirectorName.IsEmpty())
164     Объявляет — FAssetData ExternalDirectorAsset = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(ExternalDirectorName));
165     Вызывает OutExternalCameraDirectors.Add(ExternalDirectorAsset)
```

<a id="sym-109924"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.h, строка 22 · prototype

```
const FSlateBrush * UE::Cameras::FGameplayCamerasFamilyHelper::GetAssetIcon(UClass * InAssetType)
```

[Разбор связанной реализации](symbols-0110.md#sym-109916)

<a id="sym-109925"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.h, строка 24 · prototype

```
FSlateColor UE::Cameras::FGameplayCamerasFamilyHelper::GetAssetTint(UClass * InAssetType)
```

[Разбор связанной реализации](symbols-0110.md#sym-109917)

<a id="sym-109926"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.h, строка 26 · prototype

```
void UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets(UCameraRigAsset * CameraRig,TArray<FAssetData> & OutCameraAssets)
```

[Разбор связанной реализации](symbols-0110.md#sym-109919)

<a id="sym-109927"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.h, строка 27 · prototype

```
void UE::Cameras::FGameplayCamerasFamilyHelper::FindRelatedCameraAssets(UCameraRigProxyAsset * CameraRigProxy,TArray<FAssetData> & OutCameraAssets)
```

[Разбор связанной реализации](symbols-0110.md#sym-109921)

<a id="sym-109928"></a>

## UE::Cameras::FGameplayCamerasFamilyHelper::GetExternalCameraDirectorAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Family/GameplayCamerasFamilyHelper.h, строка 28 · prototype

```
void UE::Cameras::FGameplayCamerasFamilyHelper::GetExternalCameraDirectorAssets(TArrayView<FAssetData> CameraAssets,TArray<FAssetData> & OutExternalCameraDirectors)
```

[Разбор связанной реализации](symbols-0110.md#sym-109923)

<a id="sym-109929"></a>

## DEFINE_LOG_CATEGORY

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 74 · prototype

```
DEFINE_LOG_CATEGORY(LogCameraSystemEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-109930"></a>

## IGameplayCamerasEditorModule::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 79 · function

```
IGameplayCamerasEditorModule & IGameplayCamerasEditorModule::Get()
```

Границы Ctags · строки 79–82

```
81 Возвращает FModuleManager::LoadModuleChecked<IGameplayCamerasEditorModule>("GameplayCamerasEditor")
```

<a id="sym-109931"></a>

## FGameplayCamerasEditorModule::FGameplayCamerasEditorModule

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 90 · function

```
FGameplayCamerasEditorModule::FGameplayCamerasEditorModule()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-109932"></a>

## FGameplayCamerasEditorModule::StartupModule

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 94 · function

```
void FGameplayCamerasEditorModule::StartupModule()
```

AST · строки 94–121

```
96 Если (GEditor)
98   Вызывает OnPostEngineInit()
100 Иначе
102   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FGameplayCamerasEditorModule::OnPostEngineInit)
105 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FGameplayCamerasEditorModule::OnPreExit)
107 Вызывает FEditorDelegates::OnPreForceDeleteObjects.AddRaw(this, &FGameplayCamerasEditorModule::OnPreForceDeleteObjects)
109 Вызывает RegisterCameraDirectorEditors()
110 Вызывает RegisterCoreDebugCategories()
111 Вызывает RegisterRewindDebuggerFeatures()
112 Вызывает RegisterDetailsCustomizations()
113 Вызывает RegisterEdGraphUtilities()
114 Вызывает RegisterComponentVisualizers()
115 Вызывает RegisterSequencerTracks()
117 Вызывает InitializeLiveEditManager()
119 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw( this, &FGameplayCamerasEditorModule::RegisterMenus))
```

<a id="sym-109933"></a>

## FGameplayCamerasEditorModule::ShutdownModule

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 123 · function

```
void FGameplayCamerasEditorModule::ShutdownModule()
```

AST · строки 123–151

```
125 Объявляет — using namespace UE::Cameras;
127 Вызывает UToolMenus::UnRegisterStartupCallback(this)
129 Вызывает FCameraAssetEditorCommands::Unregister()
130 Вызывает FCameraRigAssetEditorCommands::Unregister()
131 Вызывает FCameraRigTransitionEditorCommands::Unregister()
132 Вызывает FCameraShakeAssetEditorCommands::Unregister()
133 Вызывает FCameraVariableCollectionEditorCommands::Unregister()
134 Вызывает FGameplayCamerasDebuggerCommands::Unregister()
135 Вызывает FObjectTreeGraphEditorCommands::Unregister()
137 Вызывает UnregisterCameraDirectorEditors()
138 Вызывает UnregisterCoreDebugCategories()
139 Вызывает UnregisterRewindDebuggerFeatures()
140 Вызывает UnregisterDetailsCustomizations()
141 Вызывает UnregisterEdGraphUtilities()
142 Вызывает UnregisterComponentVisualizers()
143 Вызывает UnregisterSequencerTracks()
145 Вызывает TeardownLiveEditManager()
147 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
148 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
150 Вызывает FEditorDelegates::OnPreForceDeleteObjects.RemoveAll(this)
```

<a id="sym-109934"></a>

## FGameplayCamerasEditorModule::CreateCameraAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 153 · function

```
UCameraAssetEditor * FGameplayCamerasEditorModule::CreateCameraAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraAsset * CameraAsset)
```

AST · строки 153–159

```
155 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
156 Объявляет — UCameraAssetEditor* AssetEditor = NewObject<UCameraAssetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
157 Вызывает AssetEditor->Initialize(CameraAsset)
158 Возвращает AssetEditor
```

<a id="sym-109935"></a>

## FGameplayCamerasEditorModule::CreateCameraRigEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 161 · function

```
UCameraRigAssetEditor * FGameplayCamerasEditorModule::CreateCameraRigEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraRigAsset * CameraRig)
```

AST · строки 161–167

```
163 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
164 Объявляет — UCameraRigAssetEditor* AssetEditor = NewObject<UCameraRigAssetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
165 Вызывает AssetEditor->Initialize(CameraRig)
166 Возвращает AssetEditor
```

<a id="sym-109936"></a>

## FGameplayCamerasEditorModule::CreateCameraRigProxyEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 169 · function

```
UCameraRigProxyAssetEditor * FGameplayCamerasEditorModule::CreateCameraRigProxyEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraRigProxyAsset * CameraRigProxy)
```

AST · строки 169–175

```
171 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
172 Объявляет — UCameraRigProxyAssetEditor* AssetEditor = NewObject<UCameraRigProxyAssetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
173 Вызывает AssetEditor->Initialize(CameraRigProxy)
174 Возвращает AssetEditor
```

<a id="sym-109937"></a>

## FGameplayCamerasEditorModule::CreateCameraShakeEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 177 · function

```
UCameraShakeAssetEditor * FGameplayCamerasEditorModule::CreateCameraShakeEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraShakeAsset * CameraShake)
```

AST · строки 177–183

```
179 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
180 Объявляет — UCameraShakeAssetEditor* AssetEditor = NewObject<UCameraShakeAssetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
181 Вызывает AssetEditor->Initialize(CameraShake)
182 Возвращает AssetEditor
```

<a id="sym-109938"></a>

## FGameplayCamerasEditorModule::CreateCameraVariableCollectionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 185 · function

```
UCameraVariableCollectionEditor * FGameplayCamerasEditorModule::CreateCameraVariableCollectionEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraVariableCollection * VariableCollection)
```

AST · строки 185–191

```
187 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
188 Объявляет — UCameraVariableCollectionEditor* AssetEditor = NewObject<UCameraVariableCollectionEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
189 Вызывает AssetEditor->Initialize(VariableCollection)
190 Возвращает AssetEditor
```

<a id="sym-109939"></a>

## FGameplayCamerasEditorModule::CreateCameraVariablePicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 193 · function

```
TSharedRef<SWidget> FGameplayCamerasEditorModule::CreateCameraVariablePicker(const FCameraVariablePickerConfig & InPickerConfig)
```

AST · строки 193–199

```
195 Объявляет — using namespace UE::Cameras;
197 Возвращает SNew(SCameraVariablePicker) .CameraVariablePickerConfig(InPickerConfig)
```

<a id="sym-109940"></a>

## FGameplayCamerasEditorModule::RegisterCameraDirectorEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 201 · function

```
FDelegateHandle FGameplayCamerasEditorModule::RegisterCameraDirectorEditor(FOnCreateCameraDirectorAssetEditorMode InOnCreateEditor)
```

AST · строки 201–205

```
203 Вызывает CameraDirectorEditorCreators.Add(InOnCreateEditor)
204 Возвращает CameraDirectorEditorCreators.Last().GetHandle()
```

<a id="sym-109941"></a>

## FGameplayCamerasEditorModule::GetCameraDirectorEditorCreators

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 207 · function

```
TArrayView<const FOnCreateCameraDirectorAssetEditorMode> FGameplayCamerasEditorModule::GetCameraDirectorEditorCreators() const
```

AST · строки 207–210

```
209 Возвращает CameraDirectorEditorCreators
```

<a id="sym-109942"></a>

## FGameplayCamerasEditorModule::UnregisterCameraDirectorEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 212 · function

```
void FGameplayCamerasEditorModule::UnregisterCameraDirectorEditor(FDelegateHandle InHandle)
```

AST · строки 212–219

```
214 Вызывает CameraDirectorEditorCreators.RemoveAll( [=](const FOnCreateCameraDirectorAssetEditorMode& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-109943"></a>

## FGameplayCamerasEditorModule::UnregisterCameraDirectorEditor::__anon01f6b4520102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 216 · function

```
FGameplayCamerasEditorModule::UnregisterCameraDirectorEditor::__anon01f6b4520102(const FOnCreateCameraDirectorAssetEditorMode& Delegate)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [=]
217 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-109944"></a>

## FGameplayCamerasEditorModule::RegisterDebugCategory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 221 · function

```
void FGameplayCamerasEditorModule::RegisterDebugCategory(const UE::Cameras::FCameraDebugCategoryInfo & InCategoryInfo)
```

AST · строки 221–229

```
223 Если (!ensureMsgf(!InCategoryInfo.Name.IsEmpty(), TEXT("A debug category must at least specify a name!")))
225   Завершает вызов без значения
228 Вызывает DebugCategoryInfos.Add(InCategoryInfo.Name, InCategoryInfo)
```

<a id="sym-109945"></a>

## FGameplayCamerasEditorModule::GetRegisteredDebugCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 231 · function

```
void FGameplayCamerasEditorModule::GetRegisteredDebugCategories(TArray<UE::Cameras::FCameraDebugCategoryInfo> & OutCategoryInfos)
```

Передаёт управление DebugCategoryInfos.GenerateValueArray с аргументами OutCategoryInfos. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает DebugCategoryInfos.GenerateValueArray(OutCategoryInfos)
```

<a id="sym-109946"></a>

## FGameplayCamerasEditorModule::UnregisterDebugCategory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 236 · function

```
void FGameplayCamerasEditorModule::UnregisterDebugCategory(const FString & InCategoryName)
```

Передаёт управление DebugCategoryInfos.Remove с аргументами InCategoryName. Сам вызов записан как отдельная инструкция.

AST · строки 236–240

```
238 Вызывает DebugCategoryInfos.Remove(InCategoryName)
```

<a id="sym-109947"></a>

## FGameplayCamerasEditorModule::RegisterDebugCategoryPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 242 · function

```
void FGameplayCamerasEditorModule::RegisterDebugCategoryPanel(const FString & InDebugCategory,FOnCreateDebugCategoryPanel OnCreatePanel)
```

AST · строки 242–253

```
244 Если (!DebugCategoryPanelCreators.Contains(InDebugCategory))
246   Вызывает DebugCategoryPanelCreators.Add(InDebugCategory, OnCreatePanel)
248 Иначе
251   Записывает в DebugCategoryPanelCreators[InDebugCategory] значение OnCreatePanel
```

<a id="sym-109948"></a>

## FGameplayCamerasEditorModule::CreateDebugCategoryPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 255 · function

```
TSharedPtr<SWidget> FGameplayCamerasEditorModule::CreateDebugCategoryPanel(const FString & InDebugCategory)
```

AST · строки 255–262

```
257 Если (FOnCreateDebugCategoryPanel* PanelCreator = DebugCategoryPanelCreators.Find(InDebugCategory))
259   Возвращает PanelCreator->Execute(InDebugCategory).ToSharedPtr()
261 Возвращает nullptr
```

<a id="sym-109949"></a>

## FGameplayCamerasEditorModule::UnregisterDebugCategoryPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 264 · function

```
void FGameplayCamerasEditorModule::UnregisterDebugCategoryPanel(const FString & InDebugCategory)
```

Передаёт управление DebugCategoryPanelCreators.Remove с аргументами InDebugCategory. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает DebugCategoryPanelCreators.Remove(InDebugCategory)
```

<a id="sym-109950"></a>

## FGameplayCamerasEditorModule::OnPostEngineInit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 271 · function

```
void FGameplayCamerasEditorModule::OnPostEngineInit()
```

AST · строки 271–286

```
273 Объявляет — using namespace UE::Cameras;
275 Вызывает SGameplayCamerasDebugger::RegisterTabSpawners()
277 Вызывает GameplayCameraActorFactory.Reset(NewObject<UGameplayCameraActorFactory>())
278 Вызывает GameplayCameraRigActorFactory.Reset(NewObject<UGameplayCameraRigActorFactory>())
279 Вызывает GEditor->ActorFactories.Add(GameplayCameraActorFactory.Get())
280 Вызывает GEditor->ActorFactories.Add(GameplayCameraRigActorFactory.Get())
281 Если (UPlacementSubsystem* PlacementSubsystem = GEditor->GetEditorSubsystem<UPlacementSubsystem>())
283   Вызывает PlacementSubsystem->RegisterAssetFactory(GameplayCameraActorFactory.Get())
284   Вызывает PlacementSubsystem->RegisterAssetFactory(GameplayCameraRigActorFactory.Get())
```

<a id="sym-109951"></a>

## FGameplayCamerasEditorModule::OnPreExit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 288 · function

```
void FGameplayCamerasEditorModule::OnPreExit()
```

AST · строки 288–302

```
290 Объявляет — using namespace UE::Cameras;
292 Вызывает SGameplayCamerasDebugger::UnregisterTabSpawners()
294 Вызывает GEditor->ActorFactories.RemoveAll([this](const UActorFactory* ActorFactory) { return ActorFactory == GameplayCameraActorFactory.Get() || ActorFactory == GameplayCameraRigActorFactory.Get(); })
298 Если (UPlacementSubsystem* PlacementSubsystem = GEditor->GetEditorSubsystem<UPlacementSubsystem>())
300   Вызывает PlacementSubsystem->UnregisterAssetFactory(GameplayCameraActorFactory.Get())
```

<a id="sym-109952"></a>

## FGameplayCamerasEditorModule::OnPreExit::__anon01f6b4520202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 295 · function

```
FGameplayCamerasEditorModule::OnPreExit::__anon01f6b4520202(const UActorFactory* ActorFactory)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [this]
296 Возвращает ActorFactory == GameplayCameraActorFactory.Get() || ActorFactory == GameplayCameraRigActorFactory.Get()
```

<a id="sym-109953"></a>

## FGameplayCamerasEditorModule::OnPreForceDeleteObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 304 · function

```
void FGameplayCamerasEditorModule::OnPreForceDeleteObjects(const TArray<UObject * > & ObjectsToDelete)
```

AST · строки 304–332

```
306 Объявляет — TArray<UCameraVariableCollection*> VariableCollectionsToDelete;
307 Перебор — for (UObject* Object : ObjectsToDelete)
309   Если (UCameraVariableCollection* VariableCollection = Cast<UCameraVariableCollection>(Object))
311     Вызывает VariableCollectionsToDelete.Add(VariableCollection)
315 Если (VariableCollectionsToDelete.IsEmpty())
317   Завершает вызов без значения
323 Объявляет — TArray<UObject*> SubObjectsToDelete;
324 Перебор — for (UCameraVariableCollection* VariableCollection : VariableCollectionsToDelete)
326   Перебор — for (UCameraVariableAsset* Variable : VariableCollection->Variables)
328     Вызывает SubObjectsToDelete.Add(Variable)
331 Вызывает ObjectTools::ForceReplaceReferences(nullptr, SubObjectsToDelete)
```

<a id="sym-109954"></a>

## FGameplayCamerasEditorModule::RegisterCameraDirectorEditors

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 334 · function

```
void FGameplayCamerasEditorModule::RegisterCameraDirectorEditors()
```

AST · строки 334–344

```
336 Объявляет — using namespace UE::Cameras;
338 Вызывает BuiltInDirectorCreatorHandles.Add( RegisterCameraDirectorEditor(FOnCreateCameraDirectorAssetEditorMode::CreateStatic( &FSingleCameraDirectorAssetEditorMode::CreateInstance)))
341 Вызывает BuiltInDirectorCreatorHandles.Add( RegisterCameraDirectorEditor(FOnCreateCameraDirectorAssetEditorMode::CreateStatic( &FBlueprintCameraDirectorAssetEditorMode::CreateInstance)))
```

<a id="sym-109955"></a>

## FGameplayCamerasEditorModule::UnregisterCameraDirectorEditors

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 346 · function

```
void FGameplayCamerasEditorModule::UnregisterCameraDirectorEditors()
```

AST · строки 346–353

```
348 Перебор — for (FDelegateHandle Handle : BuiltInDirectorCreatorHandles)
350   Вызывает UnregisterCameraDirectorEditor(Handle)
352 Вызывает BuiltInDirectorCreatorHandles.Reset()
```

<a id="sym-109956"></a>

## FGameplayCamerasEditorModule::RegisterCoreDebugCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 355 · function

```
void FGameplayCamerasEditorModule::RegisterCoreDebugCategories()
```

AST · строки 355–415

```
357 Объявляет — using namespace UE::Cameras;
359 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> GameplayCamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
360 Объявляет — const FName& GameplayCamerasEditorStyleName = GameplayCamerasEditorStyle->GetStyleSetName();
362 Вызывает RegisterDebugCategory(FCameraDebugCategoryInfo{ FCameraDebugCategories::NodeTree, LOCTEXT("NodeTreeDebugCategory", "Node Tree"), LOCTEXT("NodeTreeDebugCategoryToolTip", "Shows the entire camrera node evaluator tree"), FSlateIcon(GameplayCamerasEditorStyleName, "DebugCategory.NodeTree.Icon") })
368 Вызывает RegisterDebugCategory(FCameraDebugCategoryInfo{ FCameraDebugCategories::DirectorTree, LOCTEXT("DirectorTreeDebugCategory", "Director Tree"), LOCTEXT("DirectorTreeDebugCategoryToolTip", "Shows the active/inactive directors, and their evaluation context"), FSlateIcon(GameplayCamerasEditorStyleName, "DebugCategory.DirectorTree.Icon") })
374 Вызывает RegisterDebugCategory(FCameraDebugCategoryInfo{ FCameraDebugCategories::BlendStacks, LOCTEXT("BlendStacksDebugCategory", "Blend Stacks"), LOCTEXT("BlendStacksDebugCategoryToolTip", "Shows a summary of the blend stacks"), FSlateIcon(GameplayCamerasEditorStyleName, "DebugCategory.BlendStacks.Icon") })
380 Вызывает RegisterDebugCategory(FCameraDebugCategoryInfo{ FCameraDebugCategories::Services, LOCTEXT("ServicesDebugCategory", "Services"), LOCTEXT("ServicesDebugCategoryToolTip", "Shows the debug information from evaluation services"), FSlateIcon(GameplayCamerasEditorStyleName, "DebugCategory.Services.Icon") })
386 Вызывает RegisterDebugCategory(FCameraDebugCategoryInfo{ FCameraDebugCategories::PoseStats, LOCTEXT("PoseStatsDebugCategory", "Pose Stats"), LOCTEXT("PoseStatsDebugCategoryToolTip", "Shows the evaluated camera pose"), FSlateIcon(GameplayCamerasEditorStyleName, "DebugCategory.PoseStats.Icon") })
392 Вызывает RegisterDebugCategory(FCameraDebugCategoryInfo{ FCameraDebugCategories::Viewfinder, LOCTEXT("ViewfinderDebugCategory", "Viewfinder"), LOCTEXT("ViewfinderDebugCategoryToolTip", "Shows an old-school viewfinder on screen"), FSlateIcon(GameplayCamerasEditorStyleName, "DebugCategory.Viewfinder.Icon") })
399 Вызывает RegisterDebugCategoryPanel(FCameraDebugCategories::NodeTree, FOnCreateDebugCategoryPanel::CreateLambda([](const FString&) { return SNew(SCameraNodeTreeDebugPanel); }))
403 Вызывает RegisterDebugCategoryPanel(FCameraDebugCategories::BlendStacks, FOnCreateDebugCategoryPanel::CreateLambda([](const FString&) { return SNew(SBlendStacksDebugPanel); }))
407 Вызывает RegisterDebugCategoryPanel(FCameraDebugCategories::Services, FOnCreateDebugCategoryPanel::CreateLambda([](const FString&) { return SNew(SEvaluationServicesDebugPanel); }))
411 Вызывает RegisterDebugCategoryPanel(FCameraDebugCategories::PoseStats, FOnCreateDebugCategoryPanel::CreateLambda([](const FString&) { return SNew(SCameraPoseStatsDebugPanel); }))
```

<a id="sym-109957"></a>

## FGameplayCamerasEditorModule::RegisterCoreDebugCategories::__anon01f6b4520302

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 400 · function

```
FGameplayCamerasEditorModule::RegisterCoreDebugCategories::__anon01f6b4520302(const FString&)
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — []
401 Возвращает SNew(SCameraNodeTreeDebugPanel)
```

<a id="sym-109958"></a>

## FGameplayCamerasEditorModule::RegisterCoreDebugCategories::__anon01f6b4520402

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 404 · function

```
FGameplayCamerasEditorModule::RegisterCoreDebugCategories::__anon01f6b4520402(const FString&)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — []
405 Возвращает SNew(SBlendStacksDebugPanel)
```

<a id="sym-109959"></a>

## FGameplayCamerasEditorModule::RegisterCoreDebugCategories::__anon01f6b4520502

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 408 · function

```
FGameplayCamerasEditorModule::RegisterCoreDebugCategories::__anon01f6b4520502(const FString&)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — []
409 Возвращает SNew(SEvaluationServicesDebugPanel)
```

<a id="sym-109960"></a>

## FGameplayCamerasEditorModule::RegisterCoreDebugCategories::__anon01f6b4520602

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 412 · function

```
FGameplayCamerasEditorModule::RegisterCoreDebugCategories::__anon01f6b4520602(const FString&)
```

Лямбда AST · строки 412–414

```
411 Захват лямбды — []
413 Возвращает SNew(SCameraPoseStatsDebugPanel)
```

<a id="sym-109961"></a>

## FGameplayCamerasEditorModule::UnregisterCoreDebugCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 417 · function

```
void FGameplayCamerasEditorModule::UnregisterCoreDebugCategories()
```

AST · строки 417–423

```
419 Объявляет — using namespace UE::Cameras;
421 Вызывает UnregisterDebugCategoryPanel(FCameraDebugCategories::BlendStacks)
422 Вызывает UnregisterDebugCategoryPanel(FCameraDebugCategories::NodeTree)
```

<a id="sym-109962"></a>

## FGameplayCamerasEditorModule::RegisterMenus

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 425 · function

```
void FGameplayCamerasEditorModule::RegisterMenus()
```

AST · строки 425–436

```
427 Объявляет — using namespace UE::Cameras;
429 Вызывает FCameraAssetEditorCommands::Register()
430 Вызывает FCameraRigAssetEditorCommands::Register()
431 Вызывает FCameraRigTransitionEditorCommands::Register()
432 Вызывает FCameraShakeAssetEditorCommands::Register()
433 Вызывает FCameraVariableCollectionEditorCommands::Register()
434 Вызывает FGameplayCamerasDebuggerCommands::Register()
435 Вызывает FObjectTreeGraphEditorCommands::Register()
```

<a id="sym-109963"></a>

## FGameplayCamerasEditorModule::RegisterRewindDebuggerFeatures

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 438 · function

```
void FGameplayCamerasEditorModule::RegisterRewindDebuggerFeatures()
```

AST · строки 438–452

```
440 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_TRACE
441   Объявляет — using namespace UE::Cameras;
443   Записывает в TraceModule значение MakeShared<UE::Cameras::FCameraSystemTraceModule>()
444   Записывает в RewindDebuggerExtension значение MakeShared<FCameraSystemRewindDebuggerExtension>()
445   Записывает в RewindDebuggerTrackCreator значение MakeShared<FCameraSystemRewindDebuggerTrackCreator>()
447   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
448   Вызывает ModularFeatures.RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, RewindDebuggerExtension.Get())
449   Вызывает ModularFeatures.RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, RewindDebuggerTrackCreator.Get())
450   Вызывает ModularFeatures.RegisterModularFeature(TraceServices::ModuleFeatureName, TraceModule.Get())
```

<a id="sym-109964"></a>

## FGameplayCamerasEditorModule::UnregisterRewindDebuggerFeatures

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 454 · function

```
void FGameplayCamerasEditorModule::UnregisterRewindDebuggerFeatures()
```

AST · строки 454–462

```
456 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_TRACE
457   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
458   Вызывает ModularFeatures.UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, RewindDebuggerExtension.Get())
459   Вызывает ModularFeatures.UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, RewindDebuggerTrackCreator.Get())
460   Вызывает ModularFeatures.UnregisterModularFeature(TraceServices::ModuleFeatureName, TraceModule.Get())
```

<a id="sym-109965"></a>

## FGameplayCamerasEditorModule::RegisterDetailsCustomizations

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 464 · function

```
void FGameplayCamerasEditorModule::RegisterDetailsCustomizations()
```

AST · строки 464–500

```
466 Объявляет — using namespace UE::Cameras;
468 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
470 Вызывает FCameraParameterDetailsCustomization::Register(PropertyEditorModule)
471 Вызывает FCameraVariableReferenceDetailsCustomization::Register(PropertyEditorModule)
472 Вызывает FRichCurveDetailsCustomization::Register(PropertyEditorModule)
474 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "InstancedOverridablePropertyBag", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FPropertyBagDetails::MakeInstance))
479 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "CameraAssetReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FCameraAssetReferenceDetailsCustomization::MakeInstance))
483 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "CameraRigAssetReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FCameraRigAssetReferenceDetailsCustomization::MakeInstance))
487 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "CameraShakeAssetReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FCameraShakeAssetReferenceDetailsCustomization::MakeInstance))
492 Вызывает PropertyEditorModule.RegisterCustomClassLayout( "FilmbackCameraNode", FOnGetDetailCustomizationInstance::CreateStatic( &FFilmbackCameraNodeDetailsCustomization::MakeInstance))
496 Вызывает PropertyEditorModule.RegisterCustomClassLayout( "CameraObjectInterfaceParameterBase", FOnGetDetailCustomizationInstance::CreateStatic( &FCameraObjectInterfaceParameterDetailsCustomization::MakeInstance))
```

<a id="sym-109966"></a>

## FGameplayCamerasEditorModule::UnregisterDetailsCustomizations

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 502 · function

```
void FGameplayCamerasEditorModule::UnregisterDetailsCustomizations()
```

AST · строки 502–523

```
504 Объявляет — using namespace UE::Cameras;
506 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
508 Если (PropertyEditorModule)
510   Вызывает FCameraParameterDetailsCustomization::Unregister(*PropertyEditorModule)
511   Вызывает FCameraVariableReferenceDetailsCustomization::Unregister(*PropertyEditorModule)
512   Вызывает FRichCurveDetailsCustomization::Unregister(*PropertyEditorModule)
514   Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout("InstancedOverridablePropertyBag")
516   Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout("CameraAssetReference")
517   Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout("CameraRigAssetReference")
518   Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout("CameraShakeAssetReference")
520   Вызывает PropertyEditorModule->UnregisterCustomClassLayout("FilmbackCameraNode")
521   Вызывает PropertyEditorModule->UnregisterCustomClassLayout("CameraObjectInterfaceParameterBase")
```

<a id="sym-109967"></a>

## FGameplayCamerasEditorModule::RegisterEdGraphUtilities

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 525 · function

```
void FGameplayCamerasEditorModule::RegisterEdGraphUtilities()
```

AST · строки 525–555

```
527 Объявляет — using namespace UE::Cameras;
529 Записывает в GraphPanelPinFactory значение MakeShared<FGameplayCamerasGraphPanelPinFactory>()
530 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GraphPanelPinFactory)
532 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent( this, UBlueprintCameraDirectorEvaluator::StaticClass(), GET_FUNCTION_NAME_CHECKED(UBlueprintCameraDirectorEvaluator, RunCameraDirector))
536 Вызывает FKismetEditorUtilities::RegisterOnBlueprintCreatedCallback( this, UBlueprintCameraDirectorEvaluator::StaticClass(), FKismetEditorUtilities::FOnBlueprintCreated::CreateRaw( this, &FGameplayCamerasEditorModule::OnNewBlueprintCameraDirectorEvaluatorCreated))
542 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent( this, UBlueprintCameraNodeEvaluator::StaticClass(), GET_FUNCTION_NAME_CHECKED(UBlueprintCameraNodeEvaluator, InitializeCameraNode))
546 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent( this, UBlueprintCameraNodeEvaluator::StaticClass(), GET_FUNCTION_NAME_CHECKED(UBlueprintCameraNodeEvaluator, TickCameraNode))
550 Вызывает FKismetEditorUtilities::RegisterOnBlueprintCreatedCallback( this, UBlueprintCameraNodeEvaluator::StaticClass(), FKismetEditorUtilities::FOnBlueprintCreated::CreateRaw( this, &FGameplayCamerasEditorModule::OnNewBlueprintCameraNodeEvaluatorCreated))
```

<a id="sym-109968"></a>

## FGameplayCamerasEditorModule::FindEventNodeInEventGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 557 · function

```
UK2Node_Event * FGameplayCamerasEditorModule::FindEventNodeInEventGraph(UBlueprint * InBlueprint,const FName InEventName)
```

AST · строки 557–589

```
559 Если (InBlueprint->BlueprintType != BPTYPE_Normal)
561   Возвращает nullptr
563 Объявляет — TObjectPtr<UEdGraph>* FoundItem = InBlueprint->UbergraphPages.FindByPredicate( [](UEdGraph* Item) { return Item->GetFName() == TEXT("EventGraph"); });
565 Если (!FoundItem)
567   Возвращает nullptr
570 Объявляет — TObjectPtr<UEdGraph> EventGraph(*FoundItem);
572 Объявляет — TArray<UK2Node_Event*> EventNodes;
573 Вызывает EventGraph->GetNodesOfClass(EventNodes)
574 Если (EventNodes.IsEmpty())
576   Возвращает nullptr
579 Объявляет — UK2Node_Event** FoundEventNode = EventNodes.FindByPredicate( [&InEventName](UK2Node_Event* Item) { return Item->EventReference.GetMemberName() == InEventName; });
584 Если (FoundEventNode)
586   Возвращает *FoundEventNode
588 Возвращает nullptr
```

<a id="sym-109969"></a>

## FGameplayCamerasEditorModule::FindEventNodeInEventGraph::__anon01f6b4520702

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 564 · function

```
FGameplayCamerasEditorModule::FindEventNodeInEventGraph::__anon01f6b4520702(UEdGraph* Item)
```

Лямбда AST · строки 564–564

```
564 Захват лямбды — []
564 Возвращает Item->GetFName() == TEXT("EventGraph")
```

<a id="sym-109970"></a>

## FGameplayCamerasEditorModule::FindEventNodeInEventGraph::__anon01f6b4520802

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 581 · function

```
FGameplayCamerasEditorModule::FindEventNodeInEventGraph::__anon01f6b4520802(UK2Node_Event* Item)
```

Лямбда AST · строки 581–583

```
580 Захват лямбды — [&InEventName]
582 Возвращает Item->EventReference.GetMemberName() == InEventName
```

<a id="sym-109971"></a>

## FGameplayCamerasEditorModule::OnNewBlueprintCameraDirectorEvaluatorCreated

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 591 · function

```
void FGameplayCamerasEditorModule::OnNewBlueprintCameraDirectorEvaluatorCreated(UBlueprint * InBlueprint)
```

AST · строки 591–604

```
593 Объявляет — const FName EventName = GET_FUNCTION_NAME_CHECKED(UBlueprintCameraDirectorEvaluator, RunCameraDirector);
594 Если (UK2Node_Event* RunEventNode = FindEventNodeInEventGraph(InBlueprint, EventName))
596   Объявляет — const FText RunEventNodeCommentText = LOCTEXT( "BlueprintCameraDirector_RunEventComment", "Implement your camera director logic starting from here.\n" "This node is currently disabled, but start dragging off pins to enable it.\n" "Call ActivateCameraRig at least once to declare which camera rig(s) should be active this frame.");
601   Записывает в RunEventNode->NodeComment значение RunEventNodeCommentText.ToString()
602   Записывает в RunEventNode->bCommentBubbleVisible значение true
```

<a id="sym-109972"></a>

## FGameplayCamerasEditorModule::OnNewBlueprintCameraNodeEvaluatorCreated

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 606 · function

```
void FGameplayCamerasEditorModule::OnNewBlueprintCameraNodeEvaluatorCreated(UBlueprint * InBlueprint)
```

AST · строки 606–620

```
608 Объявляет — const FName EventName = GET_FUNCTION_NAME_CHECKED(UBlueprintCameraNodeEvaluator, TickCameraNode);
609 Если (UK2Node_Event* RunEventNode = FindEventNodeInEventGraph(InBlueprint, EventName))
611   Объявляет — const FText RunEventNodeCommentText = LOCTEXT( "BlueprintCameraNode_TickEventComment", "Implement your camera node logic starting from here.\n" "This node is currently disabled, but start dragging off pins to enable it.\n" "Use the CameraPose and CameraData variables to affect the camera and its parameters. Other useful variables " "and functions are available in the 'Evaluation' category.");
617   Записывает в RunEventNode->NodeComment значение RunEventNodeCommentText.ToString()
618   Записывает в RunEventNode->bCommentBubbleVisible значение true
```

<a id="sym-109973"></a>

## FGameplayCamerasEditorModule::UnregisterEdGraphUtilities

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 622 · function

```
void FGameplayCamerasEditorModule::UnregisterEdGraphUtilities()
```

AST · строки 622–630

```
624 Если (GraphPanelPinFactory)
626   Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(GraphPanelPinFactory)
629 Вызывает FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation(this)
```

<a id="sym-109974"></a>

## FGameplayCamerasEditorModule::RegisterComponentVisualizers

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 632 · function

```
void FGameplayCamerasEditorModule::RegisterComponentVisualizers()
```

AST · строки 632–640

```
634 Объявляет — using namespace UE::Cameras;
636 Если (GUnrealEd)
638   Вызывает GUnrealEd->RegisterComponentVisualizer(UGameplayCameraComponentBase::StaticClass()->GetFName(), MakeShared<FGameplayCameraComponentVisualizer>())
```

<a id="sym-109975"></a>

## FGameplayCamerasEditorModule::UnregisterComponentVisualizers

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 642 · function

```
void FGameplayCamerasEditorModule::UnregisterComponentVisualizers()
```

AST · строки 642–648

```
644 Если (GUnrealEd)
646   Вызывает GUnrealEd->UnregisterComponentVisualizer(UGameplayCameraComponentBase::StaticClass()->GetFName())
```

<a id="sym-109976"></a>

## FGameplayCamerasEditorModule::RegisterSequencerTracks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 650 · function

```
void FGameplayCamerasEditorModule::RegisterSequencerTracks()
```

AST · строки 650–659

```
652 Объявляет — using namespace UE::Cameras;
654 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
655   Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
656   Записывает в GameplayCameraComponentTrackCreateEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FGameplayCameraComponentTrackEditor::CreateTrackEditor))
657   Записывает в CameraFramingZoneTrackCreateEditorHandle значение SequencerModule.RegisterPropertyTrackEditor<FCameraFramingZoneTrackEditor>()
```

<a id="sym-109977"></a>

## FGameplayCamerasEditorModule::UnregisterSequencerTracks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 661 · function

```
void FGameplayCamerasEditorModule::UnregisterSequencerTracks()
```

AST · строки 661–668

```
663 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
664   Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
665   Вызывает SequencerModule.UnRegisterTrackEditor(GameplayCameraComponentTrackCreateEditorHandle)
666   Вызывает SequencerModule.UnRegisterTrackEditor(CameraFramingZoneTrackCreateEditorHandle)
```

<a id="sym-109978"></a>

## FGameplayCamerasEditorModule::InitializeLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 670 · function

```
void FGameplayCamerasEditorModule::InitializeLiveEditManager()
```

AST · строки 670–678

```
672 Объявляет — using namespace UE::Cameras;
674 Записывает в LiveEditManager значение MakeShared<FGameplayCamerasLiveEditManager>()
676 Объявляет — IGameplayCamerasModule& CamerasModule = FModuleManager::LoadModuleChecked<IGameplayCamerasModule>("GameplayCameras");
677 Вызывает CamerasModule.SetLiveEditManager(LiveEditManager)
```

<a id="sym-109979"></a>

## FGameplayCamerasEditorModule::TeardownLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 680 · function

```
void FGameplayCamerasEditorModule::TeardownLiveEditManager()
```

AST · строки 680–688

```
682 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
684 Объявляет — IGameplayCamerasModule& CamerasModule = FModuleManager::LoadModuleChecked<IGameplayCamerasModule>("GameplayCameras");
685 Вызывает CamerasModule.SetLiveEditManager(nullptr)
687 Вызывает LiveEditManager.Reset()
```

<a id="sym-109980"></a>

## IMPLEMENT_MODULE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorModule.cpp, строка 715 · prototype

```
IMPLEMENT_MODULE(FGameplayCamerasEditorModule,GameplayCamerasEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-109981"></a>

## UGameplayCamerasEditorSettings::UGameplayCamerasEditorSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasEditorSettings.cpp, строка 7 · function

```
UGameplayCamerasEditorSettings::UGameplayCamerasEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–19

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в CategoryName значение TEXT("Plugins")
12 Записывает в CameraNodeTitleColor значение FLinearColor(0.190525f, 0.583898f, 1.0f, 1.0f)
13 Записывает в CameraAssetTitleColor значение FLinearColor(1.0f, 0.170000f, 0.0f, 1.0f)
14 Записывает в CameraRigAssetTitleColor значение FLinearColor(1.0f, 0.170000f, 0.0f, 1.0f)
15 Записывает в CameraShakeAssetTitleColor значение FLinearColor(1.0f, 0.170000f, 0.0f, 1.0f)
16 Записывает в CameraRigTransitionTitleColor значение FLinearColor(1.0f, 0.65f, 0.4f, 1.0f)
17 Записывает в CameraRigTransitionConditionTitleColor значение FLinearColor(0.8f, 0.4f, 0.4f, 1.0f)
18 Записывает в CameraBlendNodeTitleColor значение FLinearColor(0.6f, 0.0f, 1.0f, 1.0f)
```

<a id="sym-109982"></a>

## UE::Cameras::Internal::AddListenerImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 32 · function

```
void UE::Cameras::Internal::AddListenerImpl(TMap<TWeakObjectPtr<const ObjectType>,FListenerArray> & ListenerMap,const ObjectType * Object,IGameplayCamerasLiveEditListener * Listener)
```

AST · строки 32–42

```
37 Если (ensure(Object && Listener))
39   Объявляет — FListenerArray& Listeners = ListenerMap.FindOrAdd(Object);
40   Вызывает Listeners.Add(Listener)
```

<a id="sym-109983"></a>

## UE::Cameras::Internal::RemoveListenerImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 45 · function

```
void UE::Cameras::Internal::RemoveListenerImpl(TMap<TWeakObjectPtr<const ObjectType>,FListenerArray> & ListenerMap,const ObjectType * Object,IGameplayCamerasLiveEditListener * Listener)
```

AST · строки 45–63

```
50 Если (ensure(Object && Listener))
52   Объявляет — FListenerArray* Listeners = ListenerMap.Find(Object);
53   Если (ensure(Listeners))
55     Объявляет — const int32 NumRemoved = Listeners->RemoveSwap(Listener);
56     Вызывает ensure(NumRemoved == 1)
57     Если (Listeners->IsEmpty())
59       Вызывает ListenerMap.Remove(Object)
```

<a id="sym-109984"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::FGameplayCamerasLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 67 · function

```
UE::Cameras::FGameplayCamerasLiveEditManager::FGameplayCamerasLiveEditManager()
```

AST · строки 67–71

```
69 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FGameplayCamerasLiveEditManager::OnPostGarbageCollection)
70 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FGameplayCamerasLiveEditManager::OnBeginPIE)
```

<a id="sym-109985"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::~FGameplayCamerasLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 73 · function

```
UE::Cameras::FGameplayCamerasLiveEditManager::~FGameplayCamerasLiveEditManager()
```

AST · строки 73–77

```
75 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
76 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
```

<a id="sym-109986"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::CanRunInEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 79 · function

```
bool UE::Cameras::FGameplayCamerasLiveEditManager::CanRunInEditor() const
```

AST · строки 79–83

```
81 Объявляет — const UGameplayCamerasEditorSettings* Settings = GetDefault<UGameplayCamerasEditorSettings>();
82 Возвращает Settings->bEnableRunInEditor
```

<a id="sym-109987"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::NotifyPostBuildAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 85 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::NotifyPostBuildAsset(const UPackage * InAssetPackage) const
```

AST · строки 85–97

```
87 Если (const FListenerArray* Listeners = PackageListenerMap.Find(InAssetPackage))
89   Объявляет — FGameplayCameraAssetBuildEvent BuildEvent;
90   Записывает в BuildEvent.AssetPackage значение InAssetPackage
92   Перебор — for (IGameplayCamerasLiveEditListener* Listener : *Listeners)
94     Вызывает Listener->PostBuildAsset(BuildEvent)
```

<a id="sym-109988"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::AddListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 99 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::AddListener(const UPackage * InAssetPackage,IGameplayCamerasLiveEditListener * Listener)
```

Передаёт управление Internal::AddListenerImpl с аргументами PackageListenerMap, InAssetPackage, Listener. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Internal::AddListenerImpl(PackageListenerMap, InAssetPackage, Listener)
```

<a id="sym-109989"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 104 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener(const UPackage * InAssetPackage,IGameplayCamerasLiveEditListener * Listener)
```

Передаёт управление Internal::RemoveListenerImpl с аргументами PackageListenerMap, InAssetPackage, Listener. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Internal::RemoveListenerImpl(PackageListenerMap, InAssetPackage, Listener)
```

<a id="sym-109990"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::NotifyPostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 109 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::NotifyPostEditChangeProperty(const UCameraNode * InCameraNode,const FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 109–118

```
111 Если (const FListenerArray* Listeners = NodeListenerMap.Find(InCameraNode))
113   Перебор — for (IGameplayCamerasLiveEditListener* Listener : *Listeners)
115     Вызывает Listener->PostEditChangeProperty(InCameraNode, PropertyChangedEvent)
```

<a id="sym-109991"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::AddListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 120 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::AddListener(const UCameraNode * InCameraNode,IGameplayCamerasLiveEditListener * Listener)
```

Передаёт управление Internal::AddListenerImpl с аргументами NodeListenerMap, InCameraNode, Listener. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает Internal::AddListenerImpl(NodeListenerMap, InCameraNode, Listener)
```

<a id="sym-109992"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 125 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener(const UCameraNode * InCameraNode,IGameplayCamerasLiveEditListener * Listener)
```

Передаёт управление Internal::RemoveListenerImpl с аргументами NodeListenerMap, InCameraNode, Listener. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает Internal::RemoveListenerImpl(NodeListenerMap, InCameraNode, Listener)
```

<a id="sym-109993"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 130 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener(IGameplayCamerasLiveEditListener * Listener)
```

AST · строки 130–151

```
132 Если (ensure(Listener))
134   Цикл — for (auto It = PackageListenerMap.CreateIterator(); It; ++It)
136     Вызывает It.Value().Remove(Listener)
137     Если (It.Value().IsEmpty())
139       Вызывает It.RemoveCurrent()
142   Цикл — for (auto It = NodeListenerMap.CreateIterator(); It; ++It)
144     Вызывает It.Value().Remove(Listener)
145     Если (It.Value().IsEmpty())
147       Вызывает It.RemoveCurrent()
```

<a id="sym-109994"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::OnPostGarbageCollection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 153 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::OnPostGarbageCollection()
```

Передаёт управление RemoveGarbage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает RemoveGarbage()
```

<a id="sym-109995"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::RemoveGarbage

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 158 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::RemoveGarbage()
```

AST · строки 158–174

```
160 Цикл — for (auto It = PackageListenerMap.CreateIterator(); It; ++It)
162   Если (!It.Key().IsValid())
164     Вызывает It.RemoveCurrent()
167 Цикл — for (auto It = NodeListenerMap.CreateIterator(); It; ++It)
169   Если (!It.Key().IsValid())
171     Вызывает It.RemoveCurrent()
```

<a id="sym-109996"></a>

## UE::Cameras::Internal::TCameraObjectBuilderTraits::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 185 · function

```
void UE::Cameras::Internal::TCameraObjectBuilderTraits::Build(UCameraAsset * InObject,FCameraBuildContext & InBuildContext)
```

AST · строки 185–190

```
187 Объявляет — const bool bBuildReferencedAssets = false;
188 Объявляет — FCameraAssetBuilder Builder(InBuildContext);
189 Вызывает Builder.BuildCamera(InObject, bBuildReferencedAssets)
```

<a id="sym-109997"></a>

## UE::Cameras::Internal::TCameraObjectBuilderTraits::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 196 · function

```
void UE::Cameras::Internal::TCameraObjectBuilderTraits::Build(UCameraRigAsset * InObject,FCameraBuildContext & InBuildContext)
```

AST · строки 196–200

```
198 Объявляет — FCameraRigAssetBuilder Builder(InBuildContext);
199 Вызывает Builder.BuildCameraRig(InObject)
```

<a id="sym-109998"></a>

## UE::Cameras::Internal::TCameraObjectBuilderTraits::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 206 · function

```
void UE::Cameras::Internal::TCameraObjectBuilderTraits::Build(UCameraShakeAsset * InObject,FCameraBuildContext & InBuildContext)
```

AST · строки 206–210

```
208 Объявляет — FCameraShakeAssetBuilder Builder(InBuildContext);
209 Вызывает Builder.BuildCameraShake(InObject)
```

<a id="sym-109999"></a>

## UE::Cameras::Internal::TCameraObjectBuilderUtil::Gather

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 216 · function

```
int32 UE::Cameras::Internal::TCameraObjectBuilderUtil::Gather(TArray<CameraObjectType * > & OutCameraObjectsToBuild)
```

AST · строки 216–233

```
218 Объявляет — int32 TotalCameraObjects = 0;
219 Цикл — for (TObjectIterator<CameraObjectType> It; It; ++It)
221   Операция — CameraObjectType* Obj(*It)
222   Операция — ++TotalCameraObjects
224   Объявляет — const ECameraBuildStatus BuildStatus = Obj->GetBuildStatus();
225   Если (BuildStatus == ECameraBuildStatus::Clean || BuildStatus == ECameraBuildStatus::CleanWithWarnings)
227     Переходит к следующей итерации — continue;
230   Вызывает OutCameraObjectsToBuild.Add(Obj)
232 Возвращает TotalCameraObjects
```

<a id="sym-110000"></a>

## UE::Cameras::Internal::TCameraObjectBuilderUtil::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 235 · function

```
void UE::Cameras::Internal::TCameraObjectBuilderUtil::Build(TArrayView<CameraObjectType * > InCameraObjectsToBuild)
```

AST · строки 235–248

```
237 Объявляет — FCameraBuildLog BuildLog;
238 Вызывает BuildLog.SetForwardMessagesToLogging(true)
239 Объявляет — FCameraBuildContext BuildContext(BuildLog, ECameraBuildReason::StartingPIE);
241 Перебор — for (CameraObjectType* CameraObject : InCameraObjectsToBuild)
243   Вызывает BuildLog.ResetMessages()
244   Вызывает BuildLog.SetLoggingPrefix(CameraObject->GetName())
246   Вызывает TCameraObjectBuilderTraits<CameraObjectType>::Build(CameraObject, BuildContext)
```

