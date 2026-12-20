# Записи 670001–671000

[По модулям](README.md) · [Предыдущий том](symbols-0670.md) · [Следующий том](symbols-0672.md)

<a id="sym-670001"></a>

## USkeletonEditingTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 493 · function

```
void USkeletonEditingTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 493–548

```
495 Вызывает SkeletonTreeNotifierBindScope.Reset()
497 Если (ShutdownType == EToolShutdownType::Accept)
499   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SkeletonEditingTool", "Commit Skeleton Editing"))
500   Объявляет — ISkeletonCommitter* SkeletonCommitter = CastChecked<ISkeletonCommitter>(Target);
501   Вызывает SkeletonCommitter->CommitSkeletonModifier(Modifier)
502   Вызывает GetToolManager()->EndUndoTransaction()
505   Если (NeedsNotification())
507     Вызывает GetNotifier()->Notify({}, ESkeletalMeshNotifyType::BonesAdded)
511 Вызывает Super::Shutdown(ShutdownType)
513 Если (SelectionMechanic)
515   Вызывает SelectionMechanic->Properties->SaveProperties(this)
516   Вызывает SelectionMechanic->Shutdown()
517   Записывает в SelectionMechanic значение nullptr
521 Если (PreviewMesh != nullptr)
523   Вызывает PreviewMesh->SetVisible(false)
524   Вызывает PreviewMesh->Disconnect()
525   Записывает в PreviewMesh значение nullptr
529 Вызывает UE::ToolTarget::ShowSourceObject(Target)
532 Вызывает Properties->SaveProperties(this)
533 Вызывает ProjectionProperties->SaveProperties(this)
534 Вызывает MirroringProperties->SaveProperties(this)
535 Вызывает OrientingProperties->SaveProperties(this)
538 Если (GizmoWrapper)
540   Вызывает GizmoWrapper->Clear()
543 Если (EditorContext.IsValid())
545   Вызывает EditorContext->ShowSkeleton()
546   Вызывает EditorContext->UnbindFrom(this)
```

<a id="sym-670002"></a>

## USkeletonEditingTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 550 · function

```
void USkeletonEditingTool::RegisterActions(FInteractiveToolActionSet & InOutActionSet)
```

AST · строки 550–575

```
552 Вызывает Super::RegisterActions(InOutActionSet)
554 Объявляет — int32 ActionId = static_cast<int32>(EStandardToolActions::BaseClientDefinedActionID) + 400;
555 Объявляет — auto GetActionId = [&ActionId] { return ActionId++; };
560 Вызывает RegisterCreateAction(InOutActionSet, GetActionId())
561 Вызывает RegisterDeleteAction(InOutActionSet, GetActionId())
562 Вызывает RegisterSelectAction(InOutActionSet, GetActionId())
563 Вызывает RegisterParentAction(InOutActionSet, GetActionId())
564 Вызывает RegisterUnParentAction(InOutActionSet, GetActionId())
565 Вызывает RegisterCopyAction(InOutActionSet, GetActionId())
566 Вызывает RegisterPasteBonesLocalAction(InOutActionSet, GetActionId())
567 Вызывает RegisterPasteBonesGlobalAction(InOutActionSet, GetActionId())
568 Вызывает RegisterDuplicateAction(InOutActionSet, GetActionId())
569 Вызывает RegisterCopyBoneTransformsAction(InOutActionSet, GetActionId())
570 Вызывает RegisterPasteBoneTransformsLocalAction(InOutActionSet, GetActionId())
571 Вызывает RegisterPasteBoneTransformsGlobalAction(InOutActionSet, GetActionId())
572 Вызывает RegisterSelectComponentsAction(InOutActionSet, GetActionId())
573 Вызывает RegisterSelectionFilterCyclingAction(InOutActionSet, GetActionId())
574 Вызывает RegisterSnapAction(InOutActionSet, GetActionId())
```

<a id="sym-670003"></a>

## USkeletonEditingTool::RegisterActions::__anonf9e9ff760f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 556 · function

```
USkeletonEditingTool::RegisterActions::__anonf9e9ff760f02
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — [&ActionId]
557 Возвращает ActionId++
```

<a id="sym-670004"></a>

## USkeletonEditingTool::RegisterCreateAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 604 · function

```
void USkeletonEditingTool::RegisterCreateAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 604–617

```
606 Объявляет — using namespace SkeletonEditingTool::Private;
607 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::CreateNewBone, LOCTEXT("CreateNewBone", "Create New Bone"), LOCTEXT("CreateNewBoneDesc", "Create New Bone"), EModifierKey::None, EKeys::N, [this]() { Operation = EEditingOperation::Create; UpdateGizmo(); GetToolManager()->DisplayMessage(LOCTEXT("Create", "Click & Drag to place a new bone."), EToolMessageLevel::UserNotification); })
```

<a id="sym-670005"></a>

## USkeletonEditingTool::RegisterCreateAction::__anonf9e9ff761002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 612 · function

```
USkeletonEditingTool::RegisterCreateAction::__anonf9e9ff761002()
```

Лямбда AST · строки 612–616

```
611 Захват лямбды — [this]
613 Записывает в Operation значение EEditingOperation::Create
614 Вызывает UpdateGizmo()
615 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("Create", "Click & Drag to place a new bone."), EToolMessageLevel::UserNotification)
```

<a id="sym-670006"></a>

## USkeletonEditingTool::RegisterDeleteAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 619 · function

```
void USkeletonEditingTool::RegisterDeleteAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 619–630

```
621 Объявляет — using namespace SkeletonEditingTool::Private;
622 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::DeleteSelectedBones, LOCTEXT("DeleteSelectedBones", "Delete Selected Bone(s)"), LOCTEXT("DeleteSelectedBonesDesc", "Delete Selected Bone(s)"), EModifierKey::None, EKeys::Delete, [this]() { RemoveBones(); })
```

<a id="sym-670007"></a>

## USkeletonEditingTool::RegisterDeleteAction::__anonf9e9ff761102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 627 · function

```
USkeletonEditingTool::RegisterDeleteAction::__anonf9e9ff761102()
```

Лямбда AST · строки 627–629

```
626 Захват лямбды — [this]
628 Вызывает RemoveBones()
```

<a id="sym-670008"></a>

## USkeletonEditingTool::RegisterSelectAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 632 · function

```
void USkeletonEditingTool::RegisterSelectAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 632–648

```
634 Объявляет — using namespace SkeletonEditingTool::Private;
635 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::SelectBones, LOCTEXT("SelectBone", "Select Bone"), LOCTEXT("SelectDesc", "Select Bone"), EModifierKey::None, EKeys::Escape, [this]() { if (Operation != EEditingOperation::Select) { Operation = EEditingOperation::Select; UpdateGizmo(); GetToolManager()->DisplayMessage(LOCTEXT("Select", "Click on a bone to select it."), EToolMessageLevel::UserNotification); } })
```

<a id="sym-670009"></a>

## USkeletonEditingTool::RegisterSelectAction::__anonf9e9ff761202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 640 · function

```
USkeletonEditingTool::RegisterSelectAction::__anonf9e9ff761202()
```

Лямбда AST · строки 640–647

```
639 Захват лямбды — [this]
641 Если (Operation != EEditingOperation::Select)
643   Записывает в Operation значение EEditingOperation::Select
644   Вызывает UpdateGizmo()
645   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("Select", "Click on a bone to select it."), EToolMessageLevel::UserNotification)
```

<a id="sym-670010"></a>

## USkeletonEditingTool::RegisterParentAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 650 · function

```
void USkeletonEditingTool::RegisterParentAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 650–663

```
652 Объявляет — using namespace SkeletonEditingTool::Private;
653 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::ParentBones, LOCTEXT("ParentBones", "Parent Bones"), LOCTEXT("ParentBonesDesc", "Parent Bones"), EModifierKey::None, EKeys::B, // FIXME find another shortcut [this]() { Operation = EEditingOperation::Parent; UpdateGizmo(); GetToolManager()->DisplayMessage(LOCTEXT("Parent", "Click on a bone to be set as the new parent."), EToolMessageLevel::UserNotification); })
```

<a id="sym-670011"></a>

## USkeletonEditingTool::RegisterParentAction::__anonf9e9ff761302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 658 · function

```
USkeletonEditingTool::RegisterParentAction::__anonf9e9ff761302()
```

Лямбда AST · строки 658–662

```
657 Захват лямбды — [this]
659 Записывает в Operation значение EEditingOperation::Parent
660 Вызывает UpdateGizmo()
661 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("Parent", "Click on a bone to be set as the new parent."), EToolMessageLevel::UserNotification)
```

<a id="sym-670012"></a>

## USkeletonEditingTool::RegisterUnParentAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 665 · function

```
void USkeletonEditingTool::RegisterUnParentAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 665–677

```
667 Объявляет — using namespace SkeletonEditingTool::Private;
668 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::UnparentBones, LOCTEXT("UnparentBones", "Unparent Bones"), LOCTEXT("UnparentBonesDesc", "Unparent Bones"), EModifierKey::Shift, EKeys::P, [this]() { UnParentBones(); UpdateGizmo(); })
```

<a id="sym-670013"></a>

## USkeletonEditingTool::RegisterUnParentAction::__anonf9e9ff761402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 673 · function

```
USkeletonEditingTool::RegisterUnParentAction::__anonf9e9ff761402()
```

Лямбда AST · строки 673–676

```
672 Захват лямбды — [this]
674 Вызывает UnParentBones()
675 Вызывает UpdateGizmo()
```

<a id="sym-670014"></a>

## USkeletonEditingTool::RegisterCopyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 679 · function

```
void USkeletonEditingTool::RegisterCopyAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 679–695

```
681 Объявляет — using namespace SkeletonEditingTool::Private;
682 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::CopyBones, LOCTEXT("CopyBones", "Copy Bone(s)"), LOCTEXT("CopyBonesDesc", "Copy Bone(s)"), EModifierKey::Control, EKeys::C, [this]() { if (!Modifier) { return; } SkeletonClipboard::CopyBonesToClipboard(*Modifier.Get(), Selection); })
```

<a id="sym-670015"></a>

## USkeletonEditingTool::RegisterCopyAction::__anonf9e9ff761502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 687 · function

```
USkeletonEditingTool::RegisterCopyAction::__anonf9e9ff761502()
```

Лямбда AST · строки 687–694

```
686 Захват лямбды — [this]
688 Если (!Modifier)
690   Завершает вызов без значения
693 Вызывает SkeletonClipboard::CopyBonesToClipboard(*Modifier.Get(), Selection)
```

<a id="sym-670016"></a>

## USkeletonEditingTool::RegisterPasteBonesLocalAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 697 · function

```
void USkeletonEditingTool::RegisterPasteBonesLocalAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 697–709

```
699 Объявляет — using namespace SkeletonEditingTool::Private;
700 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::PasteBonesLocal, LOCTEXT("PasteBonesLocal", "Paste Bone(s) Local"), LOCTEXT("PasteBonesDesc", "Paste selected bone(s) using the local transform of the copied bones."), EModifierKey::Control, EKeys::V, [this]() { constexpr bool bUsingGlobalTransforms = false; PerformPasteBonesAction(bUsingGlobalTransforms); })
```

<a id="sym-670017"></a>

## USkeletonEditingTool::RegisterPasteBonesLocalAction::__anonf9e9ff761602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 705 · function

```
USkeletonEditingTool::RegisterPasteBonesLocalAction::__anonf9e9ff761602()
```

Лямбда AST · строки 705–708

```
704 Захват лямбды — [this]
706 Объявляет — constexpr bool bUsingGlobalTransforms = false;
707 Вызывает PerformPasteBonesAction(bUsingGlobalTransforms)
```

<a id="sym-670018"></a>

## USkeletonEditingTool::RegisterPasteBonesGlobalAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 711 · function

```
void USkeletonEditingTool::RegisterPasteBonesGlobalAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 711–723

```
713 Объявляет — using namespace SkeletonEditingTool::Private;
714 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::PasteBonesGlobal, LOCTEXT("PasteBonesGlobal", "Paste Bone(s) Global"), LOCTEXT("PasteBonesGlobalDesc", "Paste selected bone(s) using the global transform of the copied bones"), EModifierKey::Control | EModifierKey::Shift, EKeys::V, [this]() { constexpr bool bUsingGlobalTransforms = true; PerformPasteBonesAction(bUsingGlobalTransforms); })
```

<a id="sym-670019"></a>

## USkeletonEditingTool::RegisterPasteBonesGlobalAction::__anonf9e9ff761702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 719 · function

```
USkeletonEditingTool::RegisterPasteBonesGlobalAction::__anonf9e9ff761702()
```

Лямбда AST · строки 719–722

```
718 Захват лямбды — [this]
720 Объявляет — constexpr bool bUsingGlobalTransforms = true;
721 Вызывает PerformPasteBonesAction(bUsingGlobalTransforms)
```

<a id="sym-670020"></a>

## USkeletonEditingTool::RegisterDuplicateAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 725 · function

```
void USkeletonEditingTool::RegisterDuplicateAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 725–759

```
727 Объявляет — using namespace SkeletonEditingTool::Private;
728 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::DuplicateBones, LOCTEXT("DuplicateBones", "Duplicate Bone(s)"), LOCTEXT("DuplicateBonesDesc", "Duplicate Bone(s)"), EModifierKey::Control, EKeys::D, [this]() { if (Selection.IsEmpty()) { return; } TGuardValue OperationGuard(Operation, EEditingOperation::Create); BeginChange(); const TArray<FName> NewBones = SkeletonClipboard::ClipboardDuplicateBones(*Modifier.Get(), Selection); if (!NewBones.IsEmpty()) { Selection = NewBones; if (NeedsNotification()) { GetNotifier()->Notify(NewBones, ESkeletalMeshNotifyType::HierarchyChanged); GetNotifier()->Notify(NewBones, ESkeletalMeshNotifyType::BonesSelected); } EndChange(); return; } CancelChange(); })
```

<a id="sym-670021"></a>

## USkeletonEditingTool::RegisterDuplicateAction::__anonf9e9ff761802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 733 · function

```
USkeletonEditingTool::RegisterDuplicateAction::__anonf9e9ff761802()
```

Лямбда AST · строки 733–758

```
732 Захват лямбды — [this]
734 Если (Selection.IsEmpty())
736   Завершает вызов без значения
739 Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Create);
740 Вызывает BeginChange()
742 Объявляет — const TArray<FName> NewBones = SkeletonClipboard::ClipboardDuplicateBones(*Modifier.Get(), Selection);
743 Если (!NewBones.IsEmpty())
745   Записывает в Selection значение NewBones
747   Если (NeedsNotification())
749     Вызывает GetNotifier()->Notify(NewBones, ESkeletalMeshNotifyType::HierarchyChanged)
750     Вызывает GetNotifier()->Notify(NewBones, ESkeletalMeshNotifyType::BonesSelected)
753   Вызывает EndChange()
754   Завершает вызов без значения
757 Вызывает CancelChange()
```

<a id="sym-670022"></a>

## USkeletonEditingTool::RegisterCopyBoneTransformsAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 761 · function

```
void USkeletonEditingTool::RegisterCopyBoneTransformsAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 761–777

```
763 Объявляет — using namespace SkeletonEditingTool::Private;
764 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::CopyBoneTransforms, LOCTEXT("CopyBoneTransforms", "Copy Bone Transforms(s)"), LOCTEXT("CopyBonesTransformsDesc", "Copy Bone Transforms(s)"), EModifierKey::Control | EModifierKey::Shift, EKeys::C, [this]() { if (!Modifier) { return; } SkeletonClipboard::CopyBoneTransformsToClipboard(*Modifier.Get(), Selection); })
```

<a id="sym-670023"></a>

## USkeletonEditingTool::RegisterCopyBoneTransformsAction::__anonf9e9ff761902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 769 · function

```
USkeletonEditingTool::RegisterCopyBoneTransformsAction::__anonf9e9ff761902()
```

Лямбда AST · строки 769–776

```
768 Захват лямбды — [this]
770 Если (!Modifier)
772   Завершает вызов без значения
775 Вызывает SkeletonClipboard::CopyBoneTransformsToClipboard(*Modifier.Get(), Selection)
```

<a id="sym-670024"></a>

## USkeletonEditingTool::RegisterPasteBoneTransformsLocalAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 779 · function

```
void USkeletonEditingTool::RegisterPasteBoneTransformsLocalAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 779–791

```
781 Объявляет — using namespace SkeletonEditingTool::Private;
782 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::PasteBoneTransformsLocal, LOCTEXT("PasteBoneTransformsLocal", "Paste Bone Transform(s) Local"), LOCTEXT("PasteBoneTransformsLocalDesc", "Paste local bone transforms(s) to the selected bones"), EModifierKey::Control | EModifierKey::Alt, EKeys::V, [this]() { constexpr bool bUsingGlobalTransforms = false; PerformPasteBoneTransformsAction(bUsingGlobalTransforms); })
```

<a id="sym-670025"></a>

## USkeletonEditingTool::RegisterPasteBoneTransformsLocalAction::__anonf9e9ff761a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 787 · function

```
USkeletonEditingTool::RegisterPasteBoneTransformsLocalAction::__anonf9e9ff761a02()
```

Лямбда AST · строки 787–790

```
786 Захват лямбды — [this]
788 Объявляет — constexpr bool bUsingGlobalTransforms = false;
789 Вызывает PerformPasteBoneTransformsAction(bUsingGlobalTransforms)
```

<a id="sym-670026"></a>

## USkeletonEditingTool::RegisterPasteBoneTransformsGlobalAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 793 · function

```
void USkeletonEditingTool::RegisterPasteBoneTransformsGlobalAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 793–805

```
795 Объявляет — using namespace SkeletonEditingTool::Private;
796 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::PasteBoneTransformsGlobal, LOCTEXT("PasteBoneTransformsGlobal", "Paste Bone Transform(s) Global"), LOCTEXT("PasteBoneTransformsGlobalDesc", "Paste global bone transfroms(s) to the selected bones"), EModifierKey::Control | EModifierKey::Shift | EModifierKey::Alt, EKeys::V, [this]() { constexpr bool bUsingGlobalTransforms = true; PerformPasteBoneTransformsAction(bUsingGlobalTransforms); })
```

<a id="sym-670027"></a>

## USkeletonEditingTool::RegisterPasteBoneTransformsGlobalAction::__anonf9e9ff761b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 801 · function

```
USkeletonEditingTool::RegisterPasteBoneTransformsGlobalAction::__anonf9e9ff761b02()
```

Лямбда AST · строки 801–804

```
800 Захват лямбды — [this]
802 Объявляет — constexpr bool bUsingGlobalTransforms = true;
803 Вызывает PerformPasteBoneTransformsAction(bUsingGlobalTransforms)
```

<a id="sym-670028"></a>

## USkeletonEditingTool::RegisterSelectComponentsAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 807 · function

```
void USkeletonEditingTool::RegisterSelectComponentsAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 807–821

```
809 Объявляет — using namespace SkeletonEditingTool::Private;
810 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::SelectComponents, LOCTEXT("SelectComponents", "Select Components"), LOCTEXT("SelectComponentsDesc", "Select Components"), EModifierKey::None, EKeys::T, [this]() { Properties->bEnableComponentSelection = !Properties->bEnableComponentSelection; PreviewMesh->FastNotifySecondaryTrianglesChanged(); UpdateGizmo(); })
```

<a id="sym-670029"></a>

## USkeletonEditingTool::RegisterSelectComponentsAction::__anonf9e9ff761c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 816 · function

```
USkeletonEditingTool::RegisterSelectComponentsAction::__anonf9e9ff761c02()
```

Лямбда AST · строки 816–820

```
815 Захват лямбды — [this]
817 Записывает в Properties->bEnableComponentSelection значение !Properties->bEnableComponentSelection
818 Вызывает PreviewMesh->FastNotifySecondaryTrianglesChanged()
819 Вызывает UpdateGizmo()
```

<a id="sym-670030"></a>

## USkeletonEditingTool::RegisterSelectionFilterCyclingAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 823 · function

```
void USkeletonEditingTool::RegisterSelectionFilterCyclingAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 823–865

```
825 Объявляет — using namespace SkeletonEditingTool::Private;
826 Объявляет — auto UpdateSelect = [this](bool bSelectVertices, bool bSelectEdges, bool bSelectFaces) { const bool bChangingFace = SelectionMechanic->Properties->bSelectFaces != bSelectFaces; SelectionMechanic->Properties->bSelectVertices = bSelectVertices; SelectionMechanic->Properties->bSelectEdges = bSelectEdges; SelectionMechanic->Properties->bSelectFaces = bSelectFaces; SelectionMechanic->SetShowSelectableCorners(bSelectVertices); if (bChangingFace) { PreviewMesh->FastNotifySecondaryTrianglesChanged(); } };
841 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::ComponentCycling, LOCTEXT("ComponentCycling", "Cycle Selection Filter"), LOCTEXT("ComponentCyclingDesc", "Cycle between vertex, edge, face selection"), EModifierKey::None, EKeys::Y, [this, UpdateSelect]() { if (SelectionMechanic->Properties->bSelectVertices) { return UpdateSelect(false, true, false); } if (SelectionMechanic->Properties->bSelectEdges) { return UpdateSelect(false, false, true); } if (SelectionMechanic->Properties->bSelectFaces) { return UpdateSelect(true, false, false); } UpdateSelect(true, false, false); })
```

<a id="sym-670031"></a>

## USkeletonEditingTool::RegisterSelectionFilterCyclingAction::__anonf9e9ff761d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 827 · function

```
USkeletonEditingTool::RegisterSelectionFilterCyclingAction::__anonf9e9ff761d02(bool bSelectVertices, bool bSelectEdges, bool bSelectFaces)
```

Лямбда AST · строки 827–839

```
826 Захват лямбды — [this]
828 Объявляет — const bool bChangingFace = SelectionMechanic->Properties->bSelectFaces != bSelectFaces;
830 Записывает в SelectionMechanic->Properties->bSelectVertices значение bSelectVertices
831 Записывает в SelectionMechanic->Properties->bSelectEdges значение bSelectEdges
832 Записывает в SelectionMechanic->Properties->bSelectFaces значение bSelectFaces
833 Вызывает SelectionMechanic->SetShowSelectableCorners(bSelectVertices)
835 Если (bChangingFace)
837   Вызывает PreviewMesh->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-670032"></a>

## USkeletonEditingTool::RegisterSelectionFilterCyclingAction::__anonf9e9ff761e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 847 · function

```
USkeletonEditingTool::RegisterSelectionFilterCyclingAction::__anonf9e9ff761e02()
```

Лямбда AST · строки 847–864

```
846 Захват лямбды — [this, UpdateSelect]
848 Если (SelectionMechanic->Properties->bSelectVertices)
850   Возвращает UpdateSelect(false, true, false)
853 Если (SelectionMechanic->Properties->bSelectEdges)
855   Возвращает UpdateSelect(false, false, true)
858 Если (SelectionMechanic->Properties->bSelectFaces)
860   Возвращает UpdateSelect(true, false, false)
863 Вызывает UpdateSelect(true, false, false)
```

<a id="sym-670033"></a>

## USkeletonEditingTool::RegisterSnapAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 867 · function

```
void USkeletonEditingTool::RegisterSnapAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

AST · строки 867–882

```
869 Объявляет — using namespace SkeletonEditingTool::Private;
870 Вызывает InOutActionSet.RegisterAction(this, InActionId, Commands::SnapBone, LOCTEXT("SnapBone", "Snap Bone"), LOCTEXT("SnapBoneBonesDesc", "Snap Bone"), EModifierKey::None, EKeys::V, [this]() { if (Properties->bEnableComponentSelection) { SnapBoneToComponentSelection(Operation == EEditingOperation::Create); UpdateGizmo(); } })
```

<a id="sym-670034"></a>

## USkeletonEditingTool::RegisterSnapAction::__anonf9e9ff761f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 875 · function

```
USkeletonEditingTool::RegisterSnapAction::__anonf9e9ff761f02()
```

Лямбда AST · строки 875–881

```
874 Захват лямбды — [this]
876 Если (Properties->bEnableComponentSelection)
878   Вызывает SnapBoneToComponentSelection(Operation == EEditingOperation::Create)
879   Вызывает UpdateGizmo()
```

<a id="sym-670035"></a>

## USkeletonEditingTool::PerformPasteBonesAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 884 · function

```
void USkeletonEditingTool::PerformPasteBonesAction(const bool bUsingGlobalTransforms)
```

AST · строки 884–911

```
886 Если (!Modifier || !SkeletonClipboard::IsBoneClipboardValid())
889   Завершает вызов без значения
892 Объявляет — const TGuardValue OperationGuard(Operation, EEditingOperation::Create);
893 Вызывает BeginChange()
895 Объявляет — const FName DefaultParent = Selection.IsEmpty() ? NAME_None : Selection[0];
896 Объявляет — const TArray<FName> NewBones = SkeletonClipboard::PasteBonesFromClipboard(*Modifier.Get(), DefaultParent, bUsingGlobalTransforms);
897 Если (!NewBones.IsEmpty())
899   Записывает в Selection значение NewBones
901   Если (NeedsNotification())
903     Вызывает GetNotifier()->Notify(NewBones, ESkeletalMeshNotifyType::HierarchyChanged)
904     Вызывает GetNotifier()->Notify(NewBones, ESkeletalMeshNotifyType::BonesSelected)
907   Вызывает EndChange()
910 Вызывает CancelChange()
```

<a id="sym-670036"></a>

## USkeletonEditingTool::PerformPasteBoneTransformsAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 913 · function

```
void USkeletonEditingTool::PerformPasteBoneTransformsAction(const bool bUsingGlobalTransforms)
```

AST · строки 913–952

```
915 Если (!Modifier || !SkeletonClipboard::IsBoneTransformClipboardValid())
918   Завершает вызов без значения
921 Объявляет — const SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags PasteFlags = [bUsingGlobalTransforms, this]() { SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags Flags = SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::None; if (bUsingGlobalTransforms) { EnumAddFlags(Flags, SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::UsingGlobalTransforms); } if (Properties && Properties->bUpdateChildren) { EnumAddFlags(Flags, SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::UpdateChildren); } return Flags; }();
936 Объявляет — const TGuardValue OperationGuard(Operation, EEditingOperation::Create);
937 Вызывает BeginChange()
939 Объявляет — const TArray<FName> AffectedBones = SkeletonClipboard::PasteBoneTransformsFromClipboard(*Modifier.Get(), Selection, PasteFlags);
940 Если (!AffectedBones.IsEmpty())
942   Если (NeedsNotification())
944     Вызывает GetNotifier()->Notify(AffectedBones, ESkeletalMeshNotifyType::HierarchyChanged)
945     Вызывает GetNotifier()->Notify(AffectedBones, ESkeletalMeshNotifyType::BonesMoved)
948   Вызывает EndChange()
951 Вызывает CancelChange()
```

<a id="sym-670037"></a>

## USkeletonEditingTool::PerformPasteBoneTransformsAction::__anonf9e9ff762002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 923 · function

```
USkeletonEditingTool::PerformPasteBoneTransformsAction::__anonf9e9ff762002()
```

Лямбда AST · строки 923–934

```
922 Захват лямбды — [bUsingGlobalTransforms, this]
924 Объявляет — SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags Flags = SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::None;
925 Если (bUsingGlobalTransforms)
927   Вызывает EnumAddFlags(Flags, SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::UsingGlobalTransforms)
929 Если (Properties && Properties->bUpdateChildren)
931   Вызывает EnumAddFlags(Flags, SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::UpdateChildren)
933 Возвращает Flags
```

<a id="sym-670038"></a>

## USkeletonEditingTool::GetSelectedComponents

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 954 · function

```
TArray<int32> USkeletonEditingTool::GetSelectedComponents() const
```

AST · строки 954–985

```
956 Объявляет — TArray<int32> IDs;
958 Вызывает PreviewMesh->ProcessMesh([this, &IDs](const FDynamicMesh3& Mesh) { const FGroupTopologySelection& TopologySelection = SelectionMechanic->GetActiveSelection(); if (SelectionMechanic->Properties->bSelectVertices) { Algo::CopyIf(TopologySelection.SelectedCornerIDs, IDs, [&Mesh](int ID) { return Mesh.IsVertex(ID); }); } else if (SelectionMechanic->Properties->bSelectEdges) { Algo::CopyIf(TopologySelection.SelectedEdgeIDs, IDs, [&Mesh](int ID) { return Mesh.IsEdge(ID); }); } else if (SelectionMechanic->Properties->bSelectFaces) { Algo::CopyIf(TopologySelection.SelectedGroupIDs, IDs, [&Mesh](int ID) { return Mesh.IsTriangle(ID); }); } })
984 Возвращает MoveTemp(IDs)
```

<a id="sym-670039"></a>

## USkeletonEditingTool::GetSelectedComponents::__anonf9e9ff762102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 959 · function

```
USkeletonEditingTool::GetSelectedComponents::__anonf9e9ff762102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 959–982

```
958 Захват лямбды — [this, &IDs]
960 Объявляет — const FGroupTopologySelection& TopologySelection = SelectionMechanic->GetActiveSelection();
961 Если (SelectionMechanic->Properties->bSelectVertices)
963   Вызывает Algo::CopyIf(TopologySelection.SelectedCornerIDs, IDs, [&Mesh](int ID) { return Mesh.IsVertex(ID); })
968 Иначе
968   Если (SelectionMechanic->Properties->bSelectEdges)
970     Вызывает Algo::CopyIf(TopologySelection.SelectedEdgeIDs, IDs, [&Mesh](int ID) { return Mesh.IsEdge(ID); })
975   Иначе
975     Если (SelectionMechanic->Properties->bSelectFaces)
977       Вызывает Algo::CopyIf(TopologySelection.SelectedGroupIDs, IDs, [&Mesh](int ID) { return Mesh.IsTriangle(ID); })
```

<a id="sym-670040"></a>

## USkeletonEditingTool::GetSelectedComponents::__anonf9e9ff762102::__anonf9e9ff762202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 964 · function

```
USkeletonEditingTool::GetSelectedComponents::__anonf9e9ff762102::__anonf9e9ff762202(int ID)
```

Лямбда AST · строки 964–966

```
963 Захват лямбды — [&Mesh]
965 Возвращает Mesh.IsVertex(ID)
```

<a id="sym-670041"></a>

## USkeletonEditingTool::GetSelectedComponents::__anonf9e9ff762102::__anonf9e9ff762302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 971 · function

```
USkeletonEditingTool::GetSelectedComponents::__anonf9e9ff762102::__anonf9e9ff762302(int ID)
```

Лямбда AST · строки 971–973

```
970 Захват лямбды — [&Mesh]
972 Возвращает Mesh.IsEdge(ID)
```

<a id="sym-670042"></a>

## USkeletonEditingTool::GetSelectedComponents::__anonf9e9ff762102::__anonf9e9ff762402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 978 · function

```
USkeletonEditingTool::GetSelectedComponents::__anonf9e9ff762102::__anonf9e9ff762402(int ID)
```

Лямбда AST · строки 978–980

```
977 Захват лямбды — [&Mesh]
979 Возвращает Mesh.IsTriangle(ID)
```

<a id="sym-670043"></a>

## USkeletonEditingTool::CreateNewBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 987 · function

```
void USkeletonEditingTool::CreateNewBone()
```

AST · строки 987–1014

```
989 Если (Operation != EEditingOperation::Create)
991   Завершает вызов без значения
994 Вызывает BeginChange()
996 Объявляет — static const FName DefaultName("joint");
997 Объявляет — const FName BoneName = Modifier->GetUniqueName(DefaultName);
998 Объявляет — const FName ParentName = Selection.IsEmpty() ? NAME_None : Selection.Last();
999 Объявляет — const bool bBoneAdded = Modifier->AddBone(BoneName, ParentName, Properties->Transform);
1000 Если (bBoneAdded)
1002   Если (NeedsNotification())
1004     Вызывает GetNotifier()->Notify({BoneName}, ESkeletalMeshNotifyType::BonesAdded)
1007   Записывает в Selection значение {BoneName}
1008   Записывает в Properties->Name значение BoneName
1010   Завершает вызов без значения
1013 Вызывает CancelChange()
```

<a id="sym-670044"></a>

## USkeletonEditingTool::MirrorBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1016 · function

```
void USkeletonEditingTool::MirrorBones()
```

AST · строки 1016–1034

```
1018 Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Mirror);
1019 Вызывает BeginChange()
1021 Объявляет — const bool bBonesMirrored = Modifier->MirrorBones(GetSelection(), MirroringProperties->Options);
1022 Если (bBonesMirrored)
1024   Если (NeedsNotification())
1026     Вызывает GetNotifier()->Notify({}, ESkeletalMeshNotifyType::HierarchyChanged)
1029   Вызывает EndChange()
1030   Завершает вызов без значения
1033 Вызывает CancelChange()
```

<a id="sym-670045"></a>

## USkeletonEditingTool::RemoveBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1036 · function

```
void USkeletonEditingTool::RemoveBones()
```

AST · строки 1036–1061

```
1038 Объявляет — const TArray<FName> BonesToRemove = GetSelection();
1040 Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Remove);
1041 Вызывает BeginChange()
1043 Объявляет — const bool bBonesRemoved = Modifier->RemoveBones(BonesToRemove, true);
1044 Если (bBonesRemoved)
1046   Вызывает Selection.RemoveAll([&](const FName& BoneName) { return BonesToRemove.Contains(BoneName); })
1051   Если (NeedsNotification())
1053     Вызывает GetNotifier()->Notify(BonesToRemove, ESkeletalMeshNotifyType::BonesRemoved)
1056   Вызывает EndChange()
1057   Завершает вызов без значения
1060 Вызывает CancelChange()
```

<a id="sym-670046"></a>

## USkeletonEditingTool::RemoveBones::__anonf9e9ff762502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1047 · function

```
USkeletonEditingTool::RemoveBones::__anonf9e9ff762502(const FName& BoneName)
```

Лямбда AST · строки 1047–1049

```
1046 Захват лямбды — [&]
1048 Возвращает BonesToRemove.Contains(BoneName)
```

<a id="sym-670047"></a>

## USkeletonEditingTool::UnParentBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1063 · function

```
void USkeletonEditingTool::UnParentBones()
```

AST · строки 1063–1085

```
1065 Объявляет — static const TArray<FName> Dummy;
1067 Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Parent);
1068 Вызывает BeginChange()
1070 Объявляет — const bool bBonesUnParented = Modifier->ParentBones(GetSelection(), Dummy);
1071 Если (bBonesUnParented)
1073   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("Unparent", "Selected bones have been unparented."), EToolMessageLevel::UserNotification)
1075   Если (NeedsNotification())
1077     Вызывает GetNotifier()->Notify({}, ESkeletalMeshNotifyType::HierarchyChanged)
1080   Вызывает EndChange()
1081   Завершает вызов без значения
1084 Вызывает CancelChange()
```

<a id="sym-670048"></a>

## USkeletonEditingTool::SnapBoneToComponentSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1087 · function

```
void USkeletonEditingTool::SnapBoneToComponentSelection(const bool bCreate)
```

AST · строки 1087–1162

```
1089 Объявляет — const TArray<int32> IDs = GetSelectedComponents();
1090 Если (IDs.IsEmpty())
1092   Завершает вызов без значения
1095 Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
1096 Объявляет — const TArray<FName> Bones = GetSelection();
1098 Если (!bCreate)
1100   Объявляет — const bool bHasValidBone = Bones.ContainsByPredicate([&](const FName& InBoneName) { return RefSkeleton.FindRawBoneIndex(InBoneName) > INDEX_NONE; });
1105   Если (!bHasValidBone)
1107     Завершает вызов без значения
1111 Объявляет — const int32 BoneIndex = RefSkeleton.FindRawBoneIndex(GetCurrentBone());
1112 Объявляет — const int32 ParentBoneIndex = bCreate ? BoneIndex : RefSkeleton.GetRawParentIndex(BoneIndex);
1114 Объявляет — FTransform NewTransform = ComputeTransformFromComponents(IDs);
1115 Объявляет — const FTransform& ParentGlobal = Modifier->GetTransform(ParentBoneIndex, true);
1116 Записывает в NewTransform значение NewTransform.GetRelativeTransform(ParentGlobal)
1118 Объявляет — bool bSuccess = false;
1119 Если (bCreate)
1121   Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Create);
1122   Вызывает BeginChange()
1124   Объявляет — static const FName DefaultName("joint");
1125   Объявляет — const FName BoneName = Modifier->GetUniqueName(DefaultName);
1126   Объявляет — const FName ParentName = Selection.IsEmpty() ? NAME_None : Selection.Last();
1127   Записывает в bSuccess значение Modifier->AddBone(BoneName, ParentName, NewTransform)
1128   Если (bSuccess)
1130     Если (NeedsNotification())
1132       Вызывает GetNotifier()->Notify({BoneName}, ESkeletalMeshNotifyType::BonesAdded)
1135     Записывает в Selection значение {BoneName}
1136     Записывает в Properties->Name значение BoneName
1137     Вызывает EndChange()
1140 Иначе
1142   Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Transform);
1143   Вызывает BeginChange()
1145   Записывает в bSuccess значение Modifier->SetBoneTransform(GetCurrentBone(), NewTransform, Properties->bUpdateChildren)
1146   Если (bSuccess)
1148     Вызывает EndChange()
1152 Если (bSuccess)
1154   Записывает в Properties->Transform значение NewTransform
1155   Вызывает SelectionMechanic->ClearSelection()
1156   Вызывает UpdateGizmo()
1158 Иначе
1160   Вызывает CancelChange()
```

<a id="sym-670049"></a>

## USkeletonEditingTool::SnapBoneToComponentSelection::__anonf9e9ff762602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1101 · function

```
USkeletonEditingTool::SnapBoneToComponentSelection::__anonf9e9ff762602(const FName& InBoneName)
```

Лямбда AST · строки 1101–1103

```
1100 Захват лямбды — [&]
1102 Возвращает RefSkeleton.FindRawBoneIndex(InBoneName) > INDEX_NONE
```

<a id="sym-670050"></a>

## USkeletonEditingTool::ParentBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1164 · function

```
void USkeletonEditingTool::ParentBones(const FName & InParentName)
```

AST · строки 1164–1187

```
1166 Если (Operation != EEditingOperation::Parent)
1168   Завершает вызов без значения
1171 Вызывает BeginChange()
1172 Объявляет — const bool bBonesParented = Modifier->ParentBones(GetSelection(), {InParentName});
1173 Если (bBonesParented)
1175   Если (NeedsNotification())
1177     Вызывает GetNotifier()->Notify({}, ESkeletalMeshNotifyType::HierarchyChanged)
1180   Вызывает EndChange()
1182 Иначе
1184   Вызывает CancelChange()
1186 Записывает в Operation значение EEditingOperation::Select
```

<a id="sym-670051"></a>

## USkeletonEditingTool::GetBoneName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1189 · function

```
TOptional<FName> USkeletonEditingTool::GetBoneName(HHitProxy * InHitProxy)
```

AST · строки 1189–1196

```
1191 Если (const HBoneHitProxy* BoneProxy = HitProxyCast<HBoneHitProxy>(InHitProxy))
1193   Возвращает BoneProxy->BoneName
1195 Возвращает {}
```

<a id="sym-670052"></a>

## USkeletonEditingTool::MoveBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1198 · function

```
void USkeletonEditingTool::MoveBones()
```

AST · строки 1198–1229

```
1200 Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
1202 Объявляет — const TArray<FName> Bones = GetSelection();
1203 Объявляет — const bool bHasValidBone = Bones.ContainsByPredicate([&](const FName& InBoneName) { return RefSkeleton.FindRawBoneIndex(InBoneName) > INDEX_NONE; });
1208 Если (!bHasValidBone)
1210   Завершает вызов без значения
1213 Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Transform);
1214 Вызывает BeginChange()
1216 Объявляет — const bool bBonesMoved = Modifier->SetBoneTransform(Bones[0], Properties->Transform, Properties->bUpdateChildren);
1217 Если (bBonesMoved)
1224   Вызывает EndChange()
1225   Завершает вызов без значения
1228 Вызывает CancelChange()
```

<a id="sym-670053"></a>

## USkeletonEditingTool::MoveBones::__anonf9e9ff762702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1204 · function

```
USkeletonEditingTool::MoveBones::__anonf9e9ff762702(const FName& InBoneName)
```

Лямбда AST · строки 1204–1206

```
1203 Захват лямбды — [&]
1205 Возвращает RefSkeleton.FindRawBoneIndex(InBoneName) > INDEX_NONE
```

<a id="sym-670054"></a>

## USkeletonEditingTool::RenameBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1231 · function

```
void USkeletonEditingTool::RenameBones()
```

AST · строки 1231–1280

```
1233 Объявляет — const TArray<int32> BoneIndices = GetSelectedBoneIndexes();
1234 Если (BoneIndices.IsEmpty() || Properties->Name == NAME_None)
1236   Завершает вызов без значения
1239 Объявляет — const FName CurrentBone = GetCurrentBone();
1240 Если (BoneIndices.Num() == 1 && CurrentBone == Properties->Name)
1242   Завершает вызов без значения
1245 Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Rename);
1246 Вызывает BeginChange()
1248 Объявляет — TArray<FName> ReversedSelection = Selection;
1249 Вызывает Algo::Reverse(ReversedSelection)
1251 Объявляет — TArray<FName> NewNames;
1252 Вызывает NewNames.Init(Properties->Name, Selection.Num())
1254 Объявляет — const bool bBoneRenamed = Modifier->RenameBones(ReversedSelection, NewNames);
1255 Если (bBoneRenamed)
1258   Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = Modifier->GetReferenceSkeleton().GetRawRefBoneInfo();
1259   Цикл — for (int32 Index = 0; Index < BoneIndices.Num(); Index++)
1261     Если (BoneIndices[Index] != INDEX_NONE)
1263       Записывает в Selection[Index] значение BoneInfos[BoneIndices[Index]].Name
1267   Объявляет — const FName NewName = GetCurrentBone();
1268   Записывает в Properties->Name значение NewName
1270   Если (NeedsNotification())
1272     Вызывает GetNotifier()->Notify( {NewName}, ESkeletalMeshNotifyType::BonesRenamed)
1275   Вызывает EndChange()
1276   Завершает вызов без значения
1279 Вызывает CancelChange()
```

<a id="sym-670055"></a>

## SkeletonEditingTool::FTransformFromMesh::FTransformFromMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1292 · prototype

```
SkeletonEditingTool::FTransformFromMesh::FTransformFromMesh()
```

Явное объявление · строки 1292–1292

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-670056"></a>

## SkeletonEditingTool::FTransformFromMesh::FTransformFromMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1293 · function

```
SkeletonEditingTool::FTransformFromMesh::FTransformFromMesh(const FDynamicMesh3 & InMesh)
```

AST · строки 1293–1295

```
1294 Инициализирует — : Mesh(InMesh)
1295 Пустое тело функции.
```

<a id="sym-670057"></a>

## SkeletonEditingTool::FTransformFromMesh::GetVertexTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1297 · function

```
FTransform SkeletonEditingTool::FTransformFromMesh::GetVertexTransform(const int32 InId) const
```

AST · строки 1297–1303

```
1299 Объявляет — static constexpr bool bFrameNormalY = false;
1300 Объявляет — FVector3d Normal = FMeshNormals::ComputeVertexNormal(Mesh, InId);
1301 Объявляет — const FFrame3d VertexFrame = Mesh.GetVertexFrame(InId, bFrameNormalY, &Normal);
1302 Возвращает VertexFrame.ToFTransform()
```

<a id="sym-670058"></a>

## SkeletonEditingTool::FTransformFromMesh::GetEdgeTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1305 · function

```
FTransform SkeletonEditingTool::FTransformFromMesh::GetEdgeTransform(const int32 InId) const
```

AST · строки 1305–1319

```
1307 Объявляет — const FDynamicMesh3::FEdge& EdgeRef = Mesh.GetEdgeRef(InId);
1309 Объявляет — const FVector3d& V0 = Mesh.GetVertexRef(EdgeRef.Vert[0]);
1310 Объявляет — const FVector3d& V1 = Mesh.GetVertexRef(EdgeRef.Vert[1]);
1311 Объявляет — const FVector3d Centroid = (V0 + V1) * 0.5;
1313 Объявляет — const FVector3d Normal = Mesh.GetEdgeNormal(InId);
1314 Объявляет — const FVector3d X = (V1 - V0).GetSafeNormal();
1315 Объявляет — const FVector3d Y = Normal.Cross(X);
1316 Объявляет — const FQuat Rotation = FRotationMatrix::MakeFromXY(X, Y).ToQuat();
1318 Возвращает FTransform(Rotation, Centroid)
```

<a id="sym-670059"></a>

## SkeletonEditingTool::FTransformFromMesh::GetTriangleTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1321 · function

```
FTransform SkeletonEditingTool::FTransformFromMesh::GetTriangleTransform(const int32 InId) const
```

AST · строки 1321–1324

```
1323 Возвращает Mesh.GetTriFrame(InId, 0).ToFTransform()
```

<a id="sym-670060"></a>

## SkeletonEditingTool::FTransformFromMesh::GetTwoVerticesTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1326 · function

```
FTransform SkeletonEditingTool::FTransformFromMesh::GetTwoVerticesTransform(const int32 InId0,const int32 InId1) const
```

AST · строки 1326–1361

```
1329 Объявляет — auto GetEdgeId = [this, InId0, InId1]() -> int32 { for (const int32 EdgeId : Mesh.EdgeIndicesItr()) { const FDynamicMesh3::FEdge& EdgeRef = Mesh.GetEdgeRef(EdgeId); if (EdgeRef.Vert.Contains(InId0) && EdgeRef.Vert.Contains(InId1)) { return EdgeId; } } return INDEX_NONE; };
1342 Объявляет — const int32 EdgeId = GetEdgeId();
1343 Если (EdgeId != INDEX_NONE)
1345   Возвращает GetEdgeTransform(EdgeId)
1348 Объявляет — const FVector3d& V0 = Mesh.GetVertexRef(InId0);
1349 Объявляет — const FVector3d& V1 = Mesh.GetVertexRef(InId1);
1350 Объявляет — const FVector3d Centroid = (V0 + V1) * 0.5;
1352 Объявляет — const FVector3d N0 = FMeshNormals::ComputeVertexNormal(Mesh, InId0);
1353 Объявляет — const FVector3d N1 = FMeshNormals::ComputeVertexNormal(Mesh, InId1);
1354 Объявляет — const FVector3d Normal = ((N0 + N1) * 0.5).GetSafeNormal();
1356 Объявляет — const FVector3d X = (V1 - V0).GetSafeNormal();
1357 Объявляет — const FVector3d Y = Normal.Cross(X);
1358 Объявляет — const FQuat Rotation = FRotationMatrix::MakeFromXY(X, Y).ToQuat();
1360 Возвращает FTransform(Rotation, Centroid)
1360 Операция — ;
```

<a id="sym-670061"></a>

## SkeletonEditingTool::FTransformFromMesh::GetTwoVerticesTransform::__anonf9e9ff762802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1330 · function

```
int32 SkeletonEditingTool::FTransformFromMesh::GetTwoVerticesTransform::__anonf9e9ff762802()
```

Лямбда AST · строки 1330–1340

```
1329 Захват лямбды — [this, InId0, InId1]
1331 Перебор — for (const int32 EdgeId : Mesh.EdgeIndicesItr())
1333   Объявляет — const FDynamicMesh3::FEdge& EdgeRef = Mesh.GetEdgeRef(EdgeId);
1334   Если (EdgeRef.Vert.Contains(InId0) && EdgeRef.Vert.Contains(InId1))
1336     Возвращает EdgeId
1339 Возвращает INDEX_NONE
```

<a id="sym-670062"></a>

## SkeletonEditingTool::FTransformFromMesh::GetThreeVerticesTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1363 · function

```
FTransform SkeletonEditingTool::FTransformFromMesh::GetThreeVerticesTransform(const int32 InId0,const int32 InId1,const int32 InId2) const
```

AST · строки 1363–1396

```
1366 Объявляет — auto GetTriangleId = [this, InId0, InId1, InId2]() -> int32 { for (const int32 TriangleID : Mesh.TriangleIndicesItr()) { const FIndex3i& TriRef = Mesh.GetTriangleRef(TriangleID); if (TriRef.Contains(InId0) && TriRef.Contains(InId1) && TriRef.Contains(InId2)) { return TriangleID; } } return INDEX_NONE; };
1379 Объявляет — const int32 TriangleID = GetTriangleId();
1380 Если (TriangleID != INDEX_NONE)
1382   Возвращает GetTriangleTransform(TriangleID)
1385 Объявляет — const FVector3d& V0 = Mesh.GetVertexRef(InId0);
1386 Объявляет — const FVector3d& V1 = Mesh.GetVertexRef(InId1);
1387 Объявляет — const FVector3d& V2 = Mesh.GetVertexRef(InId2);
1388 Объявляет — const FVector3d Centroid = (V0 + V1 + V2) / 3.0;
1390 Объявляет — const FVector3d Normal = VectorUtil::Normal(V0, V1, V2);
1391 Объявляет — const FVector3d X = (V1 - V0).GetSafeNormal();
1392 Объявляет — const FVector3d Y = Normal.Cross(X);
1393 Объявляет — const FQuat Rotation = FRotationMatrix::MakeFromXY(X, Y).ToQuat();
1395 Возвращает FTransform(Rotation, Centroid)
```

<a id="sym-670063"></a>

## SkeletonEditingTool::FTransformFromMesh::GetThreeVerticesTransform::__anonf9e9ff762902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1367 · function

```
int32 SkeletonEditingTool::FTransformFromMesh::GetThreeVerticesTransform::__anonf9e9ff762902()
```

Лямбда AST · строки 1367–1377

```
1366 Захват лямбды — [this, InId0, InId1, InId2]
1368 Перебор — for (const int32 TriangleID : Mesh.TriangleIndicesItr())
1370   Объявляет — const FIndex3i& TriRef = Mesh.GetTriangleRef(TriangleID);
1371   Если (TriRef.Contains(InId0) && TriRef.Contains(InId1) && TriRef.Contains(InId2))
1373     Возвращает TriangleID
1376 Возвращает INDEX_NONE
```

<a id="sym-670064"></a>

## SkeletonEditingTool::FTransformFromMesh::GetVerticesTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1398 · function

```
FTransform SkeletonEditingTool::FTransformFromMesh::GetVerticesTransform(const TArray<int32> & InVertexIDs) const
```

AST · строки 1398–1446

```
1400 Объявляет — const int32 NumVertices = InVertexIDs.Num();
1401 Выбор ветви — switch(NumVertices)
1403   Ветка 0
1404     Возвращает FTransform::Identity
1405   Ветка 1
1406     Возвращает GetVertexTransform(InVertexIDs[0])
1407   Ветка 2
1408     Возвращает GetTwoVerticesTransform(InVertexIDs[0], InVertexIDs[1])
1409   Ветка 3
1410     Возвращает GetThreeVerticesTransform(InVertexIDs[0], InVertexIDs[1], InVertexIDs[2])
1411   Ветка default
1412     Выходит из ближайшего цикла или switch — break;
1416 Объявляет — FVector Centroid(0.0), Normal(0.0);
1417 Перебор — for (const int32 VertexID: InVertexIDs)
1419   Обновляет Centroid операцией += с Mesh.GetVertexRef(VertexID)
1420   Обновляет Normal операцией += с FMeshNormals::ComputeVertexNormal(Mesh, VertexID)
1423 Объявляет — const double InvNumVertices = 1.0 / static_cast<double>(NumVertices);
1424 Обновляет Centroid операцией *= с InvNumVertices
1425 Обновляет Normal операцией *= с InvNumVertices
1427 Объявляет — const FVector3d& V0 = Mesh.GetVertexRef(InVertexIDs[0]);
1428 Объявляет — FVector3d X = (Centroid - V0).GetSafeNormal();
1429 Если (X.IsNearlyZero())
1431   Цикл — for (int32 VertexID = 0; VertexID < NumVertices && X.IsNearlyZero(); VertexID++)
1433     Записывает в X значение (Centroid - Mesh.GetVertexRef(InVertexIDs[VertexID])).GetSafeNormal()
1437 Объявляет — FQuat Rotation = FQuat::Identity;
1438 Объявляет — const bool bParallel = FMath::IsNearlyEqual(FMath::Abs(FVector::DotProduct(Normal, X)), 1.0);
1439 Если (!bParallel)
1441   Объявляет — const FVector3d Y = Normal.Cross(X);
1442   Записывает в Rotation значение FRotationMatrix::MakeFromXY(X, Y).ToQuat()
1445 Возвращает FTransform(Rotation, Centroid)
```

<a id="sym-670065"></a>

## SkeletonEditingTool::FTransformFromMesh::GetEdgesTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1448 · function

```
FTransform SkeletonEditingTool::FTransformFromMesh::GetEdgesTransform(const TArray<int32> & InEdgeIDs) const
```

AST · строки 1448–1481

```
1450 Выбор ветви — switch (InEdgeIDs.Num())
1452   Ветка 0
1453     Возвращает FTransform::Identity
1454   Ветка 1
1455     Возвращает GetEdgeTransform(InEdgeIDs[0])
1456   Ветка default
1457     Выходит из ближайшего цикла или switch — break;
1460 Объявляет — FVector Centroid(0.0), Normal(0.0);
1461 Перебор — for (const int32 EdgeID: InEdgeIDs)
1463   Объявляет — const FDynamicMesh3::FEdge& EdgeRef = Mesh.GetEdgeRef(EdgeID);
1464   Объявляет — const FVector3d& V0 = Mesh.GetVertexRef(EdgeRef.Vert[0]);
1465   Объявляет — const FVector3d& V1 = Mesh.GetVertexRef(EdgeRef.Vert[1]);
1466   Обновляет Centroid операцией += с ((V0 + V1) * 0.5)
1467   Обновляет Normal операцией += с Mesh.GetEdgeNormal(EdgeID)
1470 Обновляет Centroid операцией /= с static_cast<double>(InEdgeIDs.Num())
1471 Вызывает Normalize(Normal)
1473 Объявляет — const FDynamicMesh3::FEdge& EdgeRef = Mesh.GetEdgeRef(InEdgeIDs[0]);
1474 Объявляет — const FVector3d& V0 = Mesh.GetVertexRef(EdgeRef.Vert[0]);
1475 Объявляет — const FVector3d& V1 = Mesh.GetVertexRef(EdgeRef.Vert[1]);
1476 Объявляет — const FVector3d X = (((V0 + V1) * 0.5) - Centroid).GetSafeNormal();
1477 Объявляет — const FVector3d Y = Normal.Cross(X);
1478 Объявляет — const FQuat Rotation = FRotationMatrix::MakeFromXY(X, Y).ToQuat();
1480 Возвращает FTransform(Rotation, Centroid)
```

<a id="sym-670066"></a>

## SkeletonEditingTool::FTransformFromMesh::GetFacesTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1483 · function

```
FTransform SkeletonEditingTool::FTransformFromMesh::GetFacesTransform(const TArray<int32> & InTriIDs) const
```

AST · строки 1483–1510

```
1485 Выбор ветви — switch (InTriIDs.Num())
1487   Ветка 0
1488     Возвращает FTransform::Identity
1489   Ветка 1
1490     Возвращает GetTriangleTransform(InTriIDs[0])
1491   Ветка default
1492     Выходит из ближайшего цикла или switch — break;
1495 Объявляет — FVector Centroid(0.0), Normal(0.0);
1496 Перебор — for (const int32 TriID: InTriIDs)
1498   Обновляет Centroid операцией += с Mesh.GetTriCentroid(TriID)
1499   Обновляет Normal операцией += с Mesh.GetTriNormal(TriID)
1502 Обновляет Centroid операцией /= с static_cast<double>(InTriIDs.Num())
1503 Вызывает Normalize(Normal)
1505 Объявляет — const FVector3d X = (Mesh.GetTriCentroid(InTriIDs[0]) - Centroid).GetSafeNormal();
1506 Объявляет — const FVector3d Y = Normal.Cross(X);
1507 Объявляет — const FQuat Rotation = FRotationMatrix::MakeFromXY(X, Y).ToQuat();
1509 Возвращает FTransform(Rotation, Centroid)
```

<a id="sym-670067"></a>

## USkeletonEditingTool::ComputeTransformFromComponents

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1517 · function

```
FTransform USkeletonEditingTool::ComputeTransformFromComponents(const TArray<int32> & InIDs) const
```

AST · строки 1517–1548

```
1519 Объявляет — const int32 NumComponents = InIDs.Num();
1520 Если (NumComponents == 0)
1522   Возвращает FTransform::Identity
1525 Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetMesh();
1526 Если (!ensure(Mesh))
1528   Возвращает FTransform::Identity
1531 Объявляет — const SkeletonEditingTool::FTransformFromMesh TransformFromMesh(*Mesh);
1532 Если (SelectionMechanic->Properties->bSelectVertices)
1534   Возвращает TransformFromMesh.GetVerticesTransform(InIDs)
1537 Если (SelectionMechanic->Properties->bSelectEdges)
1539   Возвращает TransformFromMesh.GetEdgesTransform(InIDs)
1542 Если (SelectionMechanic->Properties->bSelectFaces)
1544   Возвращает TransformFromMesh.GetFacesTransform(InIDs)
1547 Возвращает FTransform::Identity
```

<a id="sym-670068"></a>

## USkeletonEditingTool::OnClickPress

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1550 · function

```
void USkeletonEditingTool::OnClickPress(const FInputDeviceRay & InPressPos)
```

AST · строки 1550–1569

```
1552 Если (PendingClickFunction)
1554   Если (bDeferUntilFocused)
1556     Записывает в DeferredFocusFunction значение PendingClickFunction
1557     Вызывает PendingClickFunction.Reset()
1559   Иначе
1561     Вызывает PendingClickFunction()
1562     Вызывает PendingClickFunction.Reset()
1565 Иначе
1567   Вызывает BeginChange()
```

<a id="sym-670069"></a>

## USkeletonEditingTool::OnClickDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1571 · function

```
void USkeletonEditingTool::OnClickDrag(const FInputDeviceRay & InDragPos)
```

AST · строки 1571–1610

```
1573 Если (bDeferUntilFocused)
1575   Завершает вызов без значения
1578 Если (Operation != EEditingOperation::Create)
1580   Завершает вызов без значения
1583 Объявляет — FVector HitPoint;
1584 Если (ProjectionProperties->GetProjectionPoint(InDragPos, HitPoint))
1586   Объявляет — const FTransform& ParentGlobal = Modifier->GetTransform(ParentIndex, true);
1587   Вызывает Properties->Transform.SetLocation(ParentGlobal.InverseTransformPosition(HitPoint))
1589   Если (!ActiveChange)
1591     Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Transform);
1592     Вызывает BeginChange()
1595   Объявляет — const bool bBoneMoved = Modifier->SetBoneTransform(GetCurrentBone(), Properties->Transform, Properties->bUpdateChildren);
1596   Если (!bBoneMoved)
1598     Вызывает CancelChange()
1599     Завершает вызов без значения
1602   Объявляет — const bool bOrient = Operation == EEditingOperation::Create && OrientingProperties->bAutoOrient;
1603   Если (bOrient && ParentIndex != INDEX_NONE)
1605     Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
1606     Объявляет — const FName ParentName = RefSkeleton.GetRawRefBoneInfo()[ParentIndex].Name;
1607     Вызывает Modifier->OrientBone(ParentName, OrientingProperties->Options)
```

<a id="sym-670070"></a>

## USkeletonEditingTool::OrientBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1612 · function

```
void USkeletonEditingTool::OrientBones()
```

AST · строки 1612–1644

```
1614 Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
1616 Объявляет — const TArray<FName> Bones = GetSelection();
1617 Объявляет — const bool bHasValidBone = Bones.ContainsByPredicate([&](const FName& InBoneName) { return RefSkeleton.FindRawBoneIndex(InBoneName) > INDEX_NONE; });
1622 Если (!bHasValidBone)
1624   Завершает вызов без значения
1627 Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Transform);
1628 Вызывает BeginChange()
1630 Объявляет — const bool bBoneOriented = Modifier->OrientBones(Bones, OrientingProperties->Options);
1631 Если (bBoneOriented)
1633   Вызывает UpdateGizmo()
1639   Вызывает EndChange()
1640   Завершает вызов без значения
1643 Вызывает CancelChange()
```

<a id="sym-670071"></a>

## USkeletonEditingTool::OrientBones::__anonf9e9ff762a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1618 · function

```
USkeletonEditingTool::OrientBones::__anonf9e9ff762a02(const FName& InBoneName)
```

Лямбда AST · строки 1618–1620

```
1617 Захват лямбды — [&]
1619 Возвращает RefSkeleton.FindRawBoneIndex(InBoneName) > INDEX_NONE
```

<a id="sym-670072"></a>

## USkeletonEditingTool::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1646 · function

```
void USkeletonEditingTool::OnUpdateModifierState(int InModifierID,bool bIsOn)
```

AST · строки 1646–1668

```
1648 Объявляет — auto UpdateFlag = [this, bIsOn](EBoneSelectionMode InFlag) { if (bIsOn) { EnumAddFlags(SelectionMode, InFlag); } else { EnumRemoveFlags(SelectionMode, InFlag); } };
1660 Если (InModifierID == AddToSelectionModifier)
1662   Вызывает UpdateFlag(EBoneSelectionMode::Additive)
1664 Иначе
1664   Если (InModifierID == ToggleSelectionModifier)
1666     Вызывает UpdateFlag(EBoneSelectionMode::Toggle)
```

<a id="sym-670073"></a>

## USkeletonEditingTool::OnUpdateModifierState::__anonf9e9ff762b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1649 · function

```
USkeletonEditingTool::OnUpdateModifierState::__anonf9e9ff762b02(EBoneSelectionMode InFlag)
```

Лямбда AST · строки 1649–1658

```
1648 Захват лямбды — [this, bIsOn]
1650 Если (bIsOn)
1652   Вызывает EnumAddFlags(SelectionMode, InFlag)
1654 Иначе
1656   Вызывает EnumRemoveFlags(SelectionMode, InFlag)
```

<a id="sym-670074"></a>

## USkeletonEditingTool::CanModifySkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1670 · function

```
bool USkeletonEditingTool::CanModifySkeleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1670–1673

```
1672 Возвращает true
```

<a id="sym-670075"></a>

## USkeletonEditingTool::GetCustomSkeletonTreeWidget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1675 · function

```
TSharedPtr<SWidget> USkeletonEditingTool::GetCustomSkeletonTreeWidget(TSharedPtr<ISkeletalMeshEditorBinding> EditorBinding)
```

AST · строки 1675–1737

```
1677 Объявляет — FRefSkeletonTreeDelegates SkeletonTreeDelegates;
1679 Вызывает SkeletonTreeDelegates.OnExtendCommandList.BindLambda( [this](TSharedPtr<FUICommandList> InOutCommandList) { const FSkeletonEditingToolCommands& Commands = FSkeletonEditingToolCommands::Get(); InOutCommandList->MapAction(Commands.CopyBoneTransforms, FExecuteAction::CreateUObject(this, &USkeletonEditingTool::HandleCopyBoneTransforms), FCanExecuteAction::CreateUObject(this, &USkeletonEditingTool::CanCopyBoneTransforms)); constexpr bool bPasteUsingGlobalTransforms = true; InOutCommandList->MapAction(Commands.PasteBoneTransformsLocal, FExecuteAction::CreateUObject(this, &USkeletonEditingTool::HandlePasteBoneTransforms, !bPasteUsingGlobalTransforms), FCanExecuteAction::CreateUObject(this, &USkeletonEditingTool::CanPasteBoneTransforms)); InOutCommandList->MapAction(Commands.PasteBoneTransformsGlobal, FExecuteAction::CreateUObject(this, &USkeletonEditingTool::HandlePasteBoneTransforms, bPasteUsingGlobalTransforms), FCanExecuteAction::CreateUObject(this, &USkeletonEditingTool::CanPasteBoneTransforms)); InOutCommandList->MapAction(Commands.ImportBonesFromAssignedSkeleton, FExecuteAction::CreateUObject(this, &USkeletonEditingTool::HandleImportBonesFromAssignedSkeleton), FCanExecuteAction::CreateUObject(this, &USkeletonEditingTool::CanImportBonesFromAssignedSkeleton)); })
1702 Вызывает SkeletonTreeDelegates.OnExtendContextMenu.BindLambda([](FMenuBuilder& MenuBuilder) { // The transform section is added here as it relies on this tool's bUpdateChildren setting const FSkeletonEditingToolCommands& Commands = FSkeletonEditingToolCommands::Get(); MenuBuilder.BeginSection("CopyPasteTransforms", LOCTEXT("CopyPasteTransformsSection", "Copy & Paste Transforms")); { MenuBuilder.AddMenuEntry(Commands.CopyBoneTransforms); MenuBuilder.AddMenuEntry(Commands.PasteBoneTransformsLocal); MenuBuilder.AddMenuEntry(Commands.PasteBoneTransformsGlobal); } MenuBuilder.EndSection(); MenuBuilder.BeginSection("ImportSkeleton", LOCTEXT("ImportSkeletonSection", "Import")); { MenuBuilder.AddMenuEntry(Commands.ImportBonesFromAssignedSkeleton); } MenuBuilder.EndSection(); return true; })
1724 Вызывает SAssignNew(SkeletonTree, SReferenceSkeletonTree) .Modifier(Modifier) .Delegates(SkeletonTreeDelegates)
1728 Вызывает SkeletonTreeNotifierBindScope.Reset( new FSkeletalMeshNotifierBindScope( EditorBinding->GetNotifier(), SkeletonTree->GetNotifier()))
1733 Объявляет — TArray<FName> SelectedBones = EditorBinding->GetSelectedBones();
1734 Вызывает SkeletonTree->GetNotifier()->HandleNotification(SelectedBones, ESkeletalMeshNotifyType::BonesSelected)
1736 Возвращает SkeletonTree
```

<a id="sym-670076"></a>

## USkeletonEditingTool::GetCustomSkeletonTreeWidget::__anonf9e9ff762c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1681 · function

```
USkeletonEditingTool::GetCustomSkeletonTreeWidget::__anonf9e9ff762c02(TSharedPtr<FUICommandList> InOutCommandList)
```

Лямбда AST · строки 1681–1700

```
1680 Захват лямбды — [this]
1682 Объявляет — const FSkeletonEditingToolCommands& Commands = FSkeletonEditingToolCommands::Get();
1684 Вызывает InOutCommandList->MapAction(Commands.CopyBoneTransforms, FExecuteAction::CreateUObject(this, &USkeletonEditingTool::HandleCopyBoneTransforms), FCanExecuteAction::CreateUObject(this, &USkeletonEditingTool::CanCopyBoneTransforms))
1688 Объявляет — constexpr bool bPasteUsingGlobalTransforms = true;
1689 Вызывает InOutCommandList->MapAction(Commands.PasteBoneTransformsLocal, FExecuteAction::CreateUObject(this, &USkeletonEditingTool::HandlePasteBoneTransforms, !bPasteUsingGlobalTransforms), FCanExecuteAction::CreateUObject(this, &USkeletonEditingTool::CanPasteBoneTransforms))
1693 Вызывает InOutCommandList->MapAction(Commands.PasteBoneTransformsGlobal, FExecuteAction::CreateUObject(this, &USkeletonEditingTool::HandlePasteBoneTransforms, bPasteUsingGlobalTransforms), FCanExecuteAction::CreateUObject(this, &USkeletonEditingTool::CanPasteBoneTransforms))
1697 Вызывает InOutCommandList->MapAction(Commands.ImportBonesFromAssignedSkeleton, FExecuteAction::CreateUObject(this, &USkeletonEditingTool::HandleImportBonesFromAssignedSkeleton), FCanExecuteAction::CreateUObject(this, &USkeletonEditingTool::CanImportBonesFromAssignedSkeleton))
```

<a id="sym-670077"></a>

## USkeletonEditingTool::GetCustomSkeletonTreeWidget::__anonf9e9ff762d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1703 · function

```
USkeletonEditingTool::GetCustomSkeletonTreeWidget::__anonf9e9ff762d02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 1703–1722

```
1702 Захват лямбды — []
1705 Объявляет — const FSkeletonEditingToolCommands& Commands = FSkeletonEditingToolCommands::Get();
1707 Вызывает MenuBuilder.BeginSection("CopyPasteTransforms", LOCTEXT("CopyPasteTransformsSection", "Copy & Paste Transforms"))
1709 Вызывает MenuBuilder.AddMenuEntry(Commands.CopyBoneTransforms)
1710 Вызывает MenuBuilder.AddMenuEntry(Commands.PasteBoneTransformsLocal)
1711 Вызывает MenuBuilder.AddMenuEntry(Commands.PasteBoneTransformsGlobal)
1713 Вызывает MenuBuilder.EndSection()
1715 Вызывает MenuBuilder.BeginSection("ImportSkeleton", LOCTEXT("ImportSkeletonSection", "Import"))
1717 Вызывает MenuBuilder.AddMenuEntry(Commands.ImportBonesFromAssignedSkeleton)
1719 Вызывает MenuBuilder.EndSection()
1721 Возвращает true
```

<a id="sym-670078"></a>

## USkeletonEditingTool::GetOperation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1739 · function

```
EEditingOperation USkeletonEditingTool::GetOperation() const
```

AST · строки 1739–1742

```
1741 Возвращает Operation
```

<a id="sym-670079"></a>

## USkeletonEditingTool::SetOperation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1744 · function

```
void USkeletonEditingTool::SetOperation(const EEditingOperation InOperation,const bool bUpdateGizmo)
```

AST · строки 1744–1752

```
1746 Записывает в Operation значение InOperation
1748 Если (bUpdateGizmo)
1750   Вызывает UpdateGizmo()
```

<a id="sym-670080"></a>

## USkeletonEditingTool::HasSelectedComponent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1754 · function

```
bool USkeletonEditingTool::HasSelectedComponent() const
```

AST · строки 1754–1757

```
1756 Возвращает !SelectionMechanic->GetActiveSelection().IsEmpty()
```

<a id="sym-670081"></a>

## USkeletonEditingTool::IsInputIsolationValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1759 · function

```
bool USkeletonEditingTool::IsInputIsolationValidOnOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1759–1762

```
1761 Возвращает true
```

<a id="sym-670082"></a>

## USkeletonEditingTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1764 · function

```
bool USkeletonEditingTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1764–1767

```
1766 Возвращает true
```

<a id="sym-670083"></a>

## USkeletonEditingTool::GetHotkeyHints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1769 · function

```
void USkeletonEditingTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

AST · строки 1769–1775

```
1771 Перебор — for (const TCHAR* CommandName : SkeletonEditingTool::Private::HotkeyHintCommands)
1773   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ActionCommandsContextName, CommandName)
```

<a id="sym-670084"></a>

## USkeletonEditingTool::SelectBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1777 · function

```
void USkeletonEditingTool::SelectBone(const FName & InBoneName)
```

AST · строки 1777–1811

```
1779 Объявляет — TArray<FName> NewSelection = Selection;
1781 Если (EnumHasAnyFlags(SelectionMode, EBoneSelectionMode::Additive))
1783   Если (InBoneName != NAME_None)
1785     Вызывает NewSelection.AddUnique(InBoneName)
1788 Иначе
1788   Если (EnumHasAnyFlags(SelectionMode, EBoneSelectionMode::Toggle))
1790     Объявляет — const bool bSelected = NewSelection.Contains(InBoneName);
1791     Если (bSelected)
1793       Вызывает NewSelection.Remove(InBoneName)
1795     Иначе
1797       Вызывает NewSelection.Add(InBoneName)
1800   Иначе
1802     Вызывает NewSelection.Empty()
1803     Если (InBoneName != NAME_None)
1805       Вызывает NewSelection.Add(InBoneName)
1809 Записывает в Selection значение MoveTemp(NewSelection)
1810 Вызывает NormalizeSelection()
```

<a id="sym-670085"></a>

## USkeletonEditingTool::NormalizeSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1813 · function

```
void USkeletonEditingTool::NormalizeSelection()
```

AST · строки 1813–1865

```
1815 Если (Selection.Num() < 2)
1817   Завершает вызов без значения
1820 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton();
1823 Объявляет — TArray<int32> Indexes;
1824 Перебор — for (const FName& BoneName: Selection)
1826   Объявляет — const int32 BoneIndex = ReferenceSkeleton.FindRawBoneIndex(BoneName);
1827   Если (BoneIndex != INDEX_NONE)
1829     Вызывает Indexes.AddUnique(BoneIndex)
1833 Если (Indexes.IsEmpty())
1835   Вызывает Selection.Reset()
1836   Завершает вызов без значения
1840 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton.GetRawRefBoneInfo();
1841 Вызывает Indexes.StableSort([&](const int32 Index0, const int32 Index1) { int32 P0 = BoneInfos[Index0].ParentIndex; while (P0 != INDEX_NONE) { if (P0 == Index1) { // Index1 is a parent return true; } if (Indexes.Contains(P0)) { // parent is selected return true; } P0 = BoneInfos[P0].ParentIndex; } return false; })
1860 Вызывает Selection.Reset()
1861 Вызывает Algo::Transform(Indexes, Selection, [&](const int32 Index) { return BoneInfos[Index].Name; })
```

<a id="sym-670086"></a>

## USkeletonEditingTool::NormalizeSelection::__anonf9e9ff762e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1842 · function

```
USkeletonEditingTool::NormalizeSelection::__anonf9e9ff762e02(const int32 Index0, const int32 Index1)
```

Лямбда AST · строки 1842–1857

```
1841 Захват лямбды — [&]
1843 Объявляет — int32 P0 = BoneInfos[Index0].ParentIndex;
1844 Цикл с условием — while (P0 != INDEX_NONE)
1846   Если (P0 == Index1)
1848     Возвращает true
1850   Если (Indexes.Contains(P0))
1852     Возвращает true
1854   Записывает в P0 значение BoneInfos[P0].ParentIndex
1856 Возвращает false
```

<a id="sym-670087"></a>

## USkeletonEditingTool::NormalizeSelection::__anonf9e9ff762f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1862 · function

```
USkeletonEditingTool::NormalizeSelection::__anonf9e9ff762f02(const int32 Index)
```

Лямбда AST · строки 1862–1864

```
1861 Захват лямбды — [&]
1863 Возвращает BoneInfos[Index].Name
```

<a id="sym-670088"></a>

## USkeletonEditingTool::OnClickRelease

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1867 · function

```
void USkeletonEditingTool::OnClickRelease(const FInputDeviceRay & InReleasePos)
```

AST · строки 1867–1883

```
1869 Если (PendingReleaseFunction)
1871   Вызывает PendingReleaseFunction()
1872   Вызывает PendingReleaseFunction.Reset()
1873   Завершает вызов без значения
1876 Если (Operation == EEditingOperation::Create)
1878   Возвращает EndChange()
1881 Объявляет — TGuardValue OperationGuard(Operation, EEditingOperation::Transform);
1882 Вызывает EndChange()
```

<a id="sym-670089"></a>

## USkeletonEditingTool::OnTerminateDragSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1885 · function

```
void USkeletonEditingTool::OnTerminateDragSequence()
```

AST · строки 1885–1886

```
1886 Пустое тело функции.
```

<a id="sym-670090"></a>

## USkeletonEditingTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1887 · function

```
void USkeletonEditingTool::OnTick(float DeltaTime)
```

AST · строки 1887–1904

```
1889 Объявляет — const FViewport* Viewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
1890 Записывает в bDeferUntilFocused значение Viewport && !Viewport->HasFocus()
1892 Если (!bDeferUntilFocused && DeferredFocusFunction)
1894   Вызывает DeferredFocusFunction()
1895   Вызывает DeferredFocusFunction.Reset()
1898 Вызывает SelectionWatcher.CheckAndUpdate()
1899 Вызывает CoordinateSystemWatcher.CheckAndUpdate()
1901 Вызывает PreviewMesh->EnableWireframe(Properties->bEnableComponentSelection)
1902 Вызывает SelectionMechanic->SetIsEnabled(Properties->bEnableComponentSelection)
1903 Вызывает SelectionMechanic->Tick(DeltaTime)
```

<a id="sym-670091"></a>

## USkeletonEditingTool::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1906 · function

```
FInputRayHit USkeletonEditingTool::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 1906–2026

```
1908 Объявляет — static const FInputRayHit InvalidRayHit;
1910 Если (Properties->bEnableComponentSelection)
1912   Возвращает InvalidRayHit
1915 Вызывает PendingClickFunction.Reset()
1916 Вызывает PendingReleaseFunction.Reset()
1917 Вызывает DeferredFocusFunction.Reset()
1918 Записывает в ParentIndex значение INDEX_NONE
1920 Объявляет — FViewport* Viewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
1921 Если (!Viewport)
1923   Возвращает InvalidRayHit
1926 Записывает в bDeferUntilFocused значение !Viewport->HasFocus()
1928 Если (GizmoWrapper && GizmoWrapper->IsGizmoHit(InPressPos))
1930   Возвращает InvalidRayHit
1933 Объявляет — auto PickBone = [&]() -> int32 { if (HHitProxy* HitProxy = Viewport->GetHitProxy(InPressPos.ScreenPosition.X, InPressPos.ScreenPosition.Y)) { if (TOptional<FName> OptBoneName = GetBoneName(HitProxy)) { const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton(); return ReferenceSkeleton.FindRawBoneIndex(*OptBoneName); } } return INDEX_NONE; };
1947 Объявляет — const int32 BoneIndex = PickBone();
1950 Объявляет — const FVector GlobalPosition = Modifier->GetTransform(BoneIndex, true).GetTranslation();
1951 Вызывает ProjectionProperties->UpdatePlane(*ViewContext, GlobalPosition)
1952 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(ProjectionProperties->CameraState)
1955 Если (BoneIndex > INDEX_NONE)
1958   Если (Operation == EEditingOperation::Parent)
1960     Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton();
1961     Вызывает ParentBones(ReferenceSkeleton.GetBoneName(BoneIndex))
1962     Возвращает InvalidRayHit
1966   Объявляет — TFunction<void()> SelectFunction = [this, BoneIndex] { const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton(); SelectBone(ReferenceSkeleton.GetBoneName(BoneIndex)); Properties->Name = GetCurrentBone(); Properties->Transform = ReferenceSkeleton.GetRefBonePose()[BoneIndex]; ParentIndex = ReferenceSkeleton.GetParentIndex(BoneIndex); };
1976   Если (Operation == EEditingOperation::Select)
1979     Записывает в PendingClickFunction значение []{}
1980     Записывает в PendingReleaseFunction значение SelectFunction
1982   Иначе
1984     Записывает в PendingClickFunction значение SelectFunction
1987   Возвращает FInputRayHit(0.0)
1991 Если (Operation == EEditingOperation::Select)
1993   Записывает в PendingClickFunction значение []{ }
1994   Записывает в PendingReleaseFunction значение [this] { Selection.Empty(); Properties->Name = GetCurrentBone(); }
2000   Возвращает FInputRayHit(0.0)
2004 Если (Operation == EEditingOperation::Create)
2006   Объявляет — FVector HitPoint;
2007   Если (ProjectionProperties->GetProjectionPoint(InPressPos, HitPoint))
2010     Записывает в PendingClickFunction значение [this, HitPoint] { const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton(); ParentIndex = ReferenceSkeleton.FindRawBoneIndex(GetCurrentBone()); const FTransform& ParentGlobalTransform = Modifier->GetTransform(ParentIndex, true); // Create the new bone under mouse Properties->Transform.SetLocation(ParentGlobalTransform.InverseTransformPosition(HitPoint)); CreateNewBone(); }
2021     Возвращает FInputRayHit(0.0)
2025 Возвращает InvalidRayHit
```

<a id="sym-670092"></a>

## USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1934 · function

```
int32 USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763002()
```

Лямбда AST · строки 1934–1944

```
1933 Захват лямбды — [&]
1935 Если (HHitProxy* HitProxy = Viewport->GetHitProxy(InPressPos.ScreenPosition.X, InPressPos.ScreenPosition.Y))
1937   Если (TOptional<FName> OptBoneName = GetBoneName(HitProxy))
1939     Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton();
1940     Возвращает ReferenceSkeleton.FindRawBoneIndex(*OptBoneName)
1943 Возвращает INDEX_NONE
```

<a id="sym-670093"></a>

## USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1967 · function

```
USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763102
```

Лямбда AST · строки 1967–1974

```
1966 Захват лямбды — [this, BoneIndex]
1968 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton();
1969 Вызывает SelectBone(ReferenceSkeleton.GetBoneName(BoneIndex))
1971 Записывает в Properties->Name значение GetCurrentBone()
1972 Записывает в Properties->Transform значение ReferenceSkeleton.GetRefBonePose()[BoneIndex]
1973 Записывает в ParentIndex значение ReferenceSkeleton.GetParentIndex(BoneIndex)
```

<a id="sym-670094"></a>

## USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1979 · function

```
USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763202
```

Лямбда AST · строки 1979–1979

```
1979 Захват лямбды — []
1979 Пустое тело функции.
```

<a id="sym-670095"></a>

## USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1993 · function

```
USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763302
```

Лямбда AST · строки 1993–1993

```
1993 Захват лямбды — []
1993 Пустое тело функции.
```

<a id="sym-670096"></a>

## USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 1995 · function

```
USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763402
```

Лямбда AST · строки 1995–1998

```
1994 Захват лямбды — [this]
1996 Вызывает Selection.Empty()
1997 Записывает в Properties->Name значение GetCurrentBone()
```

<a id="sym-670097"></a>

## USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2011 · function

```
USkeletonEditingTool::CanBeginClickDragSequence::__anonf9e9ff763502
```

Лямбда AST · строки 2011–2019

```
2010 Захват лямбды — [this, HitPoint]
2012 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton();
2013 Записывает в ParentIndex значение ReferenceSkeleton.FindRawBoneIndex(GetCurrentBone())
2014 Объявляет — const FTransform& ParentGlobalTransform = Modifier->GetTransform(ParentIndex, true);
2017 Вызывает Properties->Transform.SetLocation(ParentGlobalTransform.InverseTransformPosition(HitPoint))
2018 Вызывает CreateNewBone()
```

<a id="sym-670098"></a>

## USkeletonEditingTool::HandleSkeletalMeshModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2028 · function

```
void USkeletonEditingTool::HandleSkeletalMeshModified(const TArray<FName> & InBoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 2028–2072

```
2030 Если (GetNotifier()->Notifying())
2032   Завершает вызов без значения
2035 Объявляет — TArray<FName> BoneNames(InBoneNames);
2036 Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
2037 Вызывает BoneNames.RemoveAll([&RefSkeleton](const FName& BoneName) { return RefSkeleton.FindRawBoneIndex(BoneName) == INDEX_NONE; })
2042 Выбор ветви — switch (InNotifyType)
2044   Ветка ESkeletalMeshNotifyType::BonesAdded
2045     Записывает в Selection значение BoneNames
2046     Выходит из ближайшего цикла или switch — break;
2047   Ветка ESkeletalMeshNotifyType::BonesRemoved
2048     Вызывает Selection.RemoveAll([&InBoneNames](const FName& BoneName) { return InBoneNames.Contains(BoneName); })
2052     Выходит из ближайшего цикла или switch — break;
2053   Ветка ESkeletalMeshNotifyType::BonesMoved
2054     Выходит из ближайшего цикла или switch — break;
2055   Ветка ESkeletalMeshNotifyType::BonesSelected
2056     Вызывает Selection.Reset()
2057     Записывает в Selection значение BoneNames
2058     Выходит из ближайшего цикла или switch — break;
2059   Ветка ESkeletalMeshNotifyType::BonesRenamed
2060     Записывает в Selection значение BoneNames
2061     Выходит из ближайшего цикла или switch — break;
2062   Ветка ESkeletalMeshNotifyType::HierarchyChanged
2063     Вызывает UpdateGizmo()
2064     Выходит из ближайшего цикла или switch — break;
2065   Ветка default
2066     Выходит из ближайшего цикла или switch — break;
2069 Вызывает NormalizeSelection()
2071 Записывает в Properties->Name значение GetCurrentBone()
```

<a id="sym-670099"></a>

## USkeletonEditingTool::HandleSkeletalMeshModified::__anonf9e9ff763602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2038 · function

```
USkeletonEditingTool::HandleSkeletalMeshModified::__anonf9e9ff763602(const FName& BoneName)
```

Лямбда AST · строки 2038–2040

```
2037 Захват лямбды — [&RefSkeleton]
2039 Возвращает RefSkeleton.FindRawBoneIndex(BoneName) == INDEX_NONE
```

<a id="sym-670100"></a>

## USkeletonEditingTool::HandleSkeletalMeshModified::__anonf9e9ff763702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2049 · function

```
USkeletonEditingTool::HandleSkeletalMeshModified::__anonf9e9ff763702(const FName& BoneName)
```

Лямбда AST · строки 2049–2051

```
2048 Захват лямбды — [&InBoneNames]
2050 Возвращает InBoneNames.Contains(BoneName)
```

<a id="sym-670101"></a>

## USkeletonEditingTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2074 · function

```
void USkeletonEditingTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 2074–2082

```
2076 Вызывает Super::DrawHUD(Canvas, RenderAPI)
2078 Если (SelectionMechanic && Properties->bEnableComponentSelection)
2080   Вызывает SelectionMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-670102"></a>

## USkeletonEditingTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2084 · function

```
void USkeletonEditingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 2084–2154

```
2087 Если (!Target)
2089   Завершает вызов без значения
2092 Объявляет — const UPersonaOptions* PersonaOptions = GetDefault<UPersonaOptions>();
2093 Объявляет — static FSkelDebugDrawConfig DrawConfig;
2094 Записывает в DrawConfig.BoneDrawMode значение EBoneDrawMode::Type::All
2095 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2096   Записывает в DrawConfig.BoneDrawSize значение WeakMesh.IsValid() ? WeakMesh->GetBoneDrawSize() : 1.f
2097   Ветка препроцессора — #else
2098     Записывает в DrawConfig.BoneDrawSize значение 1.f
2100 Записывает в DrawConfig.bAddHitProxy значение true
2101 Записывает в DrawConfig.bForceDraw значение false
2102 Записывает в DrawConfig.DefaultBoneColor значение PersonaOptions->DefaultBoneColor
2103 Записывает в DrawConfig.AffectedBoneColor значение PersonaOptions->AffectedBoneColor
2104 Записывает в DrawConfig.SelectedBoneColor значение PersonaOptions->SelectedBoneColor
2105 Записывает в DrawConfig.ParentOfSelectedBoneColor значение PersonaOptions->ParentOfSelectedBoneColor
2107 Если (const USkeletalMeshModelingToolsEditorSettings* const EditorSettings = GetDefault<USkeletalMeshModelingToolsEditorSettings>())
2109   Записывает в DrawConfig.AxisConfig.Length значение EditorSettings->GetLocalRotationAxisLength()
2110   Записывает в DrawConfig.AxisConfig.Thickness значение EditorSettings->GetLocalRotationAxisThickness()
2111   Записывает в DrawConfig.bDrawAllLocalRotationAxes значение EditorSettings->GetShowAllLocalRotationAxes()
2114 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
2116 Объявляет — const IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
2117 Объявляет — const FTransform ComponentTransform = TargetComponent->GetWorldTransform();
2119 Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
2121 Объявляет — const int32 NumBones = RefSkeleton.GetRawBoneNum();
2122 Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
2122 Вызывает HitProxies.Reserve(NumBones)
2123 Объявляет — TArray<FBoneIndexType> RequiredBones;
2123 Вызывает RequiredBones.AddUninitialized(NumBones)
2124 Объявляет — TArray<FTransform> WorldTransforms;
2124 Вызывает WorldTransforms.AddUninitialized(NumBones)
2125 Объявляет — TArray<FLinearColor> BoneColors;
2125 Вызывает BoneColors.AddUninitialized(NumBones)
2127 Объявляет — const bool bUseBoneColors = GetDefault<UPersonaOptions>()->bShowBoneColors;
2129 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
2131   Объявляет — const FTransform& BoneTransform = Modifier->GetTransform(Index, true);
2132   Записывает в WorldTransforms[Index] значение BoneTransform
2133   Записывает в RequiredBones[Index] значение Index
2134   Записывает в BoneColors[Index] значение bUseBoneColors ? SkeletalDebugRendering::GetSemiRandomColorForBone(Index) : DrawConfig.DefaultBoneColor
2135   Вызывает HitProxies.Add(new HBoneHitProxy(Index, RefSkeleton.GetBoneName(Index)))
2138 Вызывает SkeletalDebugRendering::DrawBones( PDI, ComponentTransform.GetLocation(), RequiredBones, RefSkeleton, WorldTransforms, GetSelectedBoneIndexes(), BoneColors, HitProxies, DrawConfig )
2150 Если (SelectionMechanic && Properties->bEnableComponentSelection)
2152   Вызывает SelectionMechanic->Render(RenderAPI)
```

<a id="sym-670103"></a>

## USkeletonEditingTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2156 · function

```
void USkeletonEditingTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 2156–2185

```
2158 Если (PropertySet == SelectionMechanic->Properties && Property)
2160   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTopologySelectionMechanicProperties, bSelectVertices))
2162     Если (SelectionMechanic->Properties->bSelectVertices)
2164       Записывает в SelectionMechanic->Properties->bSelectEdges значение SelectionMechanic->Properties->bSelectFaces = false
2167   Иначе
2167     Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTopologySelectionMechanicProperties, bSelectEdges))
2169       Если (SelectionMechanic->Properties->bSelectEdges)
2171         Записывает в SelectionMechanic->Properties->bSelectVertices значение SelectionMechanic->Properties->bSelectFaces = false
2174     Иначе
2174       Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTopologySelectionMechanicProperties, bSelectFaces))
2176         Если (SelectionMechanic->Properties->bSelectFaces)
2178           Записывает в SelectionMechanic->Properties->bSelectEdges значение SelectionMechanic->Properties->bSelectVertices = false
2181   Вызывает SelectionMechanic->SetShowSelectableCorners(SelectionMechanic->Properties->bSelectVertices)
2182   Вызывает PreviewMesh->FastNotifySecondaryTrianglesChanged()
2184 Вызывает Super::OnPropertyModified(PropertySet, Property)
```

<a id="sym-670104"></a>

## USkeletonEditingTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2187 · function

```
FBox USkeletonEditingTool::GetWorldSpaceFocusBox()
```

AST · строки 2187–2231

```
2189 Если (Properties->bEnableComponentSelection)
2191   Объявляет — const FGroupTopologySelection& ActiveSelection = SelectionMechanic->GetActiveSelection();
2192   Если (!ActiveSelection.IsEmpty())
2194     Объявляет — static constexpr bool bWorld = true;
2195     Объявляет — const FAxisAlignedBox3d Bounds = SelectionMechanic->GetSelectionBounds(bWorld);
2196     Возвращает static_cast<FBox>(Bounds)
2200 Объявляет — const TArray<int32> BoneIndexes = GetSelectedBoneIndexes();
2201 Если (!BoneIndexes.IsEmpty())
2203   Объявляет — FBox Box(EForceInit::ForceInit);
2204   Объявляет — TSet<int32> AllChildren;
2206   Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
2207   Перебор — for (const int32 BoneIndex: BoneIndexes)
2209     Обновляет Box операцией += с Modifier->GetTransform(BoneIndex, true).GetTranslation()
2212     Объявляет — TArray<int32> Children;
2213     Вызывает RefSkeleton.GetRawDirectChildBones(BoneIndex, Children)
2214     Вызывает AllChildren.Append(Children)
2217   Перебор — for (const int32 ChildIndex: AllChildren)
2219     Обновляет Box операцией += с Modifier->GetTransform(ChildIndex, true).GetTranslation()
2222   Возвращает Box
2225 Если (PreviewMesh && PreviewMesh->GetActor())
2227   Возвращает PreviewMesh->GetActor()->GetComponentsBoundingBox()
2230 Возвращает USingleSelectionTool::GetWorldSpaceFocusBox()
```

<a id="sym-670105"></a>

## USkeletonEditingTool::GetSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2233 · function

```
const TArray<FName> & USkeletonEditingTool::GetSelection() const
```

Границы Ctags · строки 2233–2236

```
2235 Возвращает Selection
```

<a id="sym-670106"></a>

## USkeletonEditingTool::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2238 · function

```
const FTransform & USkeletonEditingTool::GetTransform(const FName InBoneName,const bool bWorld) const
```

Границы Ctags · строки 2238–2246

```
2240 Если (Modifier)
2242   Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
2243   Возвращает Modifier->GetTransform(RefSkeleton.FindRawBoneIndex(InBoneName), bWorld)
2245 Возвращает FTransform::Identity
```

<a id="sym-670107"></a>

## USkeletonEditingTool::SetTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2248 · function

```
void USkeletonEditingTool::SetTransforms(const TArray<FName> & InBones,const TArray<FTransform> & InTransforms,const bool bWorld) const
```

AST · строки 2248–2283

```
2250 Объявляет — const int32 NumBonesToMove = InBones.Num();
2251 Если (NumBonesToMove == 0 || NumBonesToMove != InTransforms.Num())
2253   Завершает вызов без значения
2256 Объявляет — TArray<FTransform> NewTransforms = InTransforms;
2257 Если (bWorld)
2259   Объявляет — const FReferenceSkeleton& RefSkeleton = Modifier->GetReferenceSkeleton();
2260   Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = RefSkeleton.GetRawRefBoneInfo();
2262   Цикл — for (int32 Index = 0; Index < InBones.Num(); ++Index)
2264     Объявляет — const int32 BoneIndex = RefSkeleton.FindRawBoneIndex(InBones[Index]);
2265     Вызывает check(BoneIndex != INDEX_NONE)
2267     Объявляет — const int32 ParentBoneIndex = BoneInfos[BoneIndex].ParentIndex;
2268     Объявляет — const int32 ParentToBeSet = ParentBoneIndex != INDEX_NONE ? InBones.IndexOfByKey(BoneInfos[ParentBoneIndex].Name) : INDEX_NONE;
2271     Объявляет — const FTransform& ParentGlobal = ParentToBeSet != INDEX_NONE ? InTransforms[ParentToBeSet] : Modifier->GetTransform(ParentBoneIndex, true);
2274     Записывает в NewTransforms[Index] значение NewTransforms[Index].GetRelativeTransform(ParentGlobal)
2278 Объявляет — const bool bBonesMoved = Modifier->SetBonesTransforms(InBones, NewTransforms, Properties->bUpdateChildren);
2279 Если (bBonesMoved)
2281   Вызывает UpdateGizmo()
```

<a id="sym-670108"></a>

## USkeletonEditingTool::GetCurrentBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2285 · function

```
FName USkeletonEditingTool::GetCurrentBone() const
```

AST · строки 2285–2288

```
2287 Возвращает Selection.IsEmpty() ? NAME_None : Selection.Last()
```

<a id="sym-670109"></a>

## USkeletonEditingTool::HandleCopyBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2290 · function

```
void USkeletonEditingTool::HandleCopyBoneTransforms() const
```

AST · строки 2290–2304

```
2292 Если (!ensure(SkeletonTree.IsValid() && Modifier))
2294   Завершает вызов без значения
2297 Объявляет — TArray<FName> SelectedBones;
2298 Вызывает SkeletonTree->GetSelectedBoneNames(SelectedBones)
2300 Если (!SelectedBones.IsEmpty())
2302   Вызывает SkeletonClipboard::CopyBoneTransformsToClipboard(*Modifier.Get(), SelectedBones)
```

<a id="sym-670110"></a>

## USkeletonEditingTool::CanCopyBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2306 · function

```
bool USkeletonEditingTool::CanCopyBoneTransforms() const
```

AST · строки 2306–2316

```
2308 Если (!SkeletonTree.IsValid() || !Modifier || Modifier->IsReadOnly())
2312   Возвращает false
2315 Возвращает SkeletonTree->HasSelectedItems()
```

<a id="sym-670111"></a>

## USkeletonEditingTool::HandlePasteBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2318 · function

```
void USkeletonEditingTool::HandlePasteBoneTransforms(const bool bUsingGlobalTransforms)
```

AST · строки 2318–2361

```
2320 Если (!ensure(SkeletonTree.IsValid() && Modifier))
2322   Завершает вызов без значения
2325 Объявляет — TArray<FName> BoneNames;
2326 Вызывает SkeletonTree->GetSelectedBoneNames(BoneNames)
2328 Объявляет — const SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags PasteFlags = [bUsingGlobalTransforms, this]() { SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags Flags = SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::None; if (bUsingGlobalTransforms) { Flags |= SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::UsingGlobalTransforms; } if (Properties && Properties->bUpdateChildren) { Flags |= SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::UpdateChildren; } return Flags; }();
2344 Вызывает BeginChange()
2346 Объявляет — const TArray<FName> AffectedBones = SkeletonClipboard::PasteBoneTransformsFromClipboard(*Modifier.Get(), BoneNames, PasteFlags);
2347 Если (AffectedBones.IsEmpty())
2349   Вызывает CancelChange()
2350   Завершает вызов без значения
2353 Если (const TSharedPtr<ISkeletalMeshNotifier> MeshNotifier = GetNotifier())
2355   Вызывает MeshNotifier->Notify(AffectedBones, ESkeletalMeshNotifyType::HierarchyChanged)
2356   Вызывает MeshNotifier->Notify(AffectedBones, ESkeletalMeshNotifyType::BonesMoved)
2358 Вызывает UpdateGizmo()
2360 Вызывает EndChange()
```

<a id="sym-670112"></a>

## USkeletonEditingTool::HandlePasteBoneTransforms::__anonf9e9ff763802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2330 · function

```
USkeletonEditingTool::HandlePasteBoneTransforms::__anonf9e9ff763802()
```

Лямбда AST · строки 2330–2342

```
2329 Захват лямбды — [bUsingGlobalTransforms, this]
2331 Объявляет — SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags Flags = SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::None;
2332 Если (bUsingGlobalTransforms)
2334   Обновляет Flags операцией |= с SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::UsingGlobalTransforms
2336 Если (Properties && Properties->bUpdateChildren)
2338   Обновляет Flags операцией |= с SkeletonClipboard::EPasteBoneTransformsFromClipboardFlags::UpdateChildren
2341 Возвращает Flags
```

<a id="sym-670113"></a>

## USkeletonEditingTool::CanPasteBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2363 · function

```
bool USkeletonEditingTool::CanPasteBoneTransforms() const
```

AST · строки 2363–2372

```
2365 Если (!Modifier || Modifier->IsReadOnly())
2368   Возвращает false
2371 Возвращает SkeletonClipboard::IsBoneTransformClipboardValid()
```

<a id="sym-670114"></a>

## USkeletonEditingTool::CanImportBonesFromAssignedSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2374 · function

```
bool USkeletonEditingTool::CanImportBonesFromAssignedSkeleton() const
```

AST · строки 2374–2390

```
2376 Если (!Modifier || Modifier->IsReadOnly())
2379   Возвращает false
2382 Объявляет — const USkeletalMesh* Mesh = WeakMesh.Get();
2383 Если (!Mesh)
2385   Возвращает false
2388 Объявляет — const USkeleton* AssignedSkeleton = Mesh->GetSkeleton();
2389 Возвращает AssignedSkeleton != nullptr && AssignedSkeleton->GetReferenceSkeleton().GetRawBoneNum() > 0
```

<a id="sym-670115"></a>

## USkeletonEditingTool::HandleImportBonesFromAssignedSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2392 · function

```
void USkeletonEditingTool::HandleImportBonesFromAssignedSkeleton()
```

AST · строки 2392–2518

```
2394 Если (!ensure(Modifier && WeakMesh.IsValid()))
2396   Завершает вызов без значения
2399 Объявляет — const USkeleton* AssignedSkeleton = WeakMesh->GetSkeleton();
2400 Если (!AssignedSkeleton)
2402   Завершает вызов без значения
2405 Объявляет — const FReferenceSkeleton& SourceReferenceSkeleton = AssignedSkeleton->GetReferenceSkeleton();
2406 Объявляет — const TArray<FMeshBoneInfo>& SourceBoneInfos = SourceReferenceSkeleton.GetRawRefBoneInfo();
2407 Объявляет — const TArray<FTransform>& SourceBonePose = SourceReferenceSkeleton.GetRawRefBonePose();
2408 Если (SourceBoneInfos.IsEmpty())
2410   Завершает вызов без значения
2413 Вызывает BeginChange()
2418 Объявляет — const FName SourceRootName = SourceBoneInfos[0].Name;
2420 Объявляет — const FReferenceSkeleton& MeshReferenceSkeleton = Modifier->GetReferenceSkeleton();
2421 Объявляет — const FName MeshRootBefore = MeshReferenceSkeleton.GetRawBoneNum() > 0 ? MeshReferenceSkeleton.GetRawRefBoneInfo()[0].Name : NAME_None;
2424 Объявляет — const bool bMeshHasSourceRoot = MeshReferenceSkeleton.FindRawBoneIndex(SourceRootName) != INDEX_NONE;
2426 Если (!bMeshHasSourceRoot)
2428   Вызывает Modifier->AddBone(SourceRootName, NAME_None, SourceBonePose[0])
2429   Если (MeshRootBefore != NAME_None && MeshRootBefore != SourceRootName)
2431     Вызывает Modifier->ParentBone(MeshRootBefore, SourceRootName)
2438 Объявляет — TArray<FName> NamesToAdd;
2439 Объявляет — TArray<FName> ParentsToAdd;
2440 Объявляет — TArray<FTransform> LocalsToAdd;
2441 Вызывает NamesToAdd.Reserve(SourceBoneInfos.Num())
2442 Вызывает ParentsToAdd.Reserve(SourceBoneInfos.Num())
2443 Вызывает LocalsToAdd.Reserve(SourceBoneInfos.Num())
2445 Цикл — for (int32 SourceIndex = 0; SourceIndex < SourceBoneInfos.Num(); ++SourceIndex)
2447   Объявляет — const FName BoneName = SourceBoneInfos[SourceIndex].Name;
2448   Если (Modifier->GetReferenceSkeleton().FindRawBoneIndex(BoneName) != INDEX_NONE)
2450     Переходит к следующей итерации — continue;
2453   Объявляет — const int32 SourceParentIndex = SourceReferenceSkeleton.GetRawParentIndex(SourceIndex);
2454   Объявляет — const FName SourceParentName = SourceParentIndex == INDEX_NONE ? NAME_None : SourceBoneInfos[SourceParentIndex].Name;
2458   Вызывает NamesToAdd.Add(BoneName)
2459   Вызывает ParentsToAdd.Add(SourceParentName)
2460   Вызывает LocalsToAdd.Add(SourceBonePose[SourceIndex])
2462 Если (!NamesToAdd.IsEmpty())
2464   Вызывает Modifier->AddBones(NamesToAdd, ParentsToAdd, LocalsToAdd)
2468 Объявляет — TArray<FName> ReparentNames;
2469 Объявляет — TArray<FName> ReparentParents;
2470 Вызывает ReparentNames.Reserve(SourceBoneInfos.Num())
2471 Вызывает ReparentParents.Reserve(SourceBoneInfos.Num())
2473 Объявляет — const FReferenceSkeleton& MeshReferenceSkeletonAfter = Modifier->GetReferenceSkeleton();
2474 Цикл — for (int32 SourceIndex = 0; SourceIndex < SourceBoneInfos.Num(); ++SourceIndex)
2476   Объявляет — const FName BoneName = SourceBoneInfos[SourceIndex].Name;
2477   Объявляет — const int32 MeshIndex = MeshReferenceSkeletonAfter.FindRawBoneIndex(BoneName);
2478   Если (MeshIndex == INDEX_NONE)
2480     Переходит к следующей итерации — continue;
2483   Объявляет — const int32 SourceParentIndex = SourceReferenceSkeleton.GetRawParentIndex(SourceIndex);
2484   Объявляет — const FName SourceParentName = SourceParentIndex == INDEX_NONE ? NAME_None : SourceBoneInfos[SourceParentIndex].Name;
2488   Объявляет — const int32 MeshParentIndex = MeshReferenceSkeletonAfter.GetRawParentIndex(MeshIndex);
2489   Объявляет — const FName MeshParentName = MeshParentIndex == INDEX_NONE ? NAME_None : MeshReferenceSkeletonAfter.GetRawRefBoneInfo()[MeshParentIndex].Name;
2493   Если (SourceParentName != MeshParentName)
2495     Вызывает ReparentNames.Add(BoneName)
2496     Вызывает ReparentParents.Add(SourceParentName)
2499 Если (!ReparentNames.IsEmpty())
2501   Вызывает Modifier->ParentBones(ReparentNames, ReparentParents)
2504 Если (NamesToAdd.IsEmpty() && ReparentNames.IsEmpty())
2506   Вызывает CancelChange()
2507   Завершает вызов без значения
2510 Если (const TSharedPtr<ISkeletalMeshNotifier> MeshNotifier = GetNotifier())
2512   Объявляет — TArray<FName> AffectedBones = NamesToAdd;
2513   Вызывает AffectedBones.Append(ReparentNames)
2514   Вызывает MeshNotifier->Notify(AffectedBones, ESkeletalMeshNotifyType::HierarchyChanged)
2517 Вызывает EndChange()
```

<a id="sym-670116"></a>

## USkeletonEditingTool::GetSelectedBoneIndexes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2520 · function

```
TArray<int32> USkeletonEditingTool::GetSelectedBoneIndexes() const
```

AST · строки 2520–2531

```
2522 Объявляет — TArray<int32> Indexes;
2524 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Modifier->GetReferenceSkeleton();
2525 Вызывает Algo::Transform(Selection, Indexes, [&](const FName& BoneName) { return ReferenceSkeleton.FindRawBoneIndex(BoneName); })
2530 Возвращает Indexes
```

<a id="sym-670117"></a>

## USkeletonEditingTool::GetSelectedBoneIndexes::__anonf9e9ff763902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2526 · function

```
USkeletonEditingTool::GetSelectedBoneIndexes::__anonf9e9ff763902(const FName& BoneName)
```

Лямбда AST · строки 2526–2528

```
2525 Захват лямбды — [&]
2527 Возвращает ReferenceSkeleton.FindRawBoneIndex(BoneName)
```

<a id="sym-670118"></a>

## USkeletonEditingTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2533 · function

```
void USkeletonEditingTool::BeginChange()
```

AST · строки 2533–2542

```
2535 Если (Operation == EEditingOperation::Select)
2537   Завершает вызов без значения
2540 Вызывает ensure( ActiveChange == nullptr )
2541 Записывает в ActiveChange значение MakeUnique<SkeletonEditingTool::FRefSkeletonChange>(this)
```

<a id="sym-670119"></a>

## USkeletonEditingTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2544 · function

```
void USkeletonEditingTool::EndChange()
```

AST · строки 2544–2566

```
2546 Если (!ActiveChange.IsValid())
2548   Завершает вызов без значения
2551 Если (Operation == EEditingOperation::Select)
2553   Возвращает CancelChange()
2556 Вызывает ActiveChange->StoreSkeleton(this)
2558 Объявляет — static const UEnum* OperationEnum = StaticEnum<EEditingOperation>();
2559 Объявляет — const FString OperationString = OperationEnum->GetNameStringByValue(static_cast<int64>(Operation));
2560 Объявляет — const FText TransactionDesc = FText::Format(LOCTEXT("RefSkeletonChanged", "Skeleton Edit - {0}"), FText::FromString(OperationString));
2562 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
2563 Вызывает ToolManager->BeginUndoTransaction(TransactionDesc)
2564 Вызывает ToolManager->EmitObjectChange(this, MoveTemp(ActiveChange), TransactionDesc)
2565 Вызывает ToolManager->EndUndoTransaction()
```

<a id="sym-670120"></a>

## USkeletonEditingTool::CancelChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2568 · function

```
void USkeletonEditingTool::CancelChange()
```

Передаёт управление ActiveChange.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2568–2571

```
2570 Вызывает ActiveChange.Reset()
```

<a id="sym-670121"></a>

## USkeletonEditingProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2573 · function

```
void USkeletonEditingProperties::Initialize(USkeletonEditingTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2573–2576

```
2575 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-670122"></a>

## USkeletonEditingProperties::PostEditChangeProperty

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2579 · function

```
void USkeletonEditingProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2579–2591

```
2581 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
2583 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
2585   Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
2586   Если (PropertyName == GET_MEMBER_NAME_CHECKED(USkeletonEditingProperties, Name))
2588     Вызывает ParentTool->RenameBones()
```

<a id="sym-670123"></a>

## UMirroringProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2594 · function

```
void UMirroringProperties::Initialize(USkeletonEditingTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2594–2597

```
2596 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-670124"></a>

## UMirroringProperties::MirrorBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2599 · function

```
void UMirroringProperties::MirrorBones()
```

Передаёт управление ParentTool->MirrorBones без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2599–2602

```
2601 Вызывает ParentTool->MirrorBones()
```

<a id="sym-670125"></a>

## UOrientingProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2604 · function

```
void UOrientingProperties::Initialize(USkeletonEditingTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2604–2607

```
2606 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-670126"></a>

## UOrientingProperties::OrientBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2609 · function

```
void UOrientingProperties::OrientBones()
```

Передаёт управление ParentTool->OrientBones без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2609–2612

```
2611 Вызывает ParentTool->OrientBones()
```

<a id="sym-670127"></a>

## UOrientingProperties::PostEditChangeProperty

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2616 · function

```
void UOrientingProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2616–2680

```
2618 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
2620 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
2622   Объявляет — auto CheckAxis = [&](const EOrientAxis& InRef, EOrientAxis& OutOther) { switch (InRef) { case EOrientAxis::PositiveX: if (OutOther == InRef || OutOther == EOrientAxis::NegativeX) { OutOther = EOrientAxis::PositiveY; } break; case EOrientAxis::PositiveY: if (OutOther == InRef || OutOther == EOrientAxis::NegativeY) { OutOther = EOrientAxis::PositiveZ; } break; case EOrientAxis::PositiveZ: if (OutOther == InRef || OutOther == EOrientAxis::NegativeZ) { OutOther = EOrientAxis::PositiveX; } break; case EOrientAxis::NegativeX: if (OutOther == InRef || OutOther == EOrientAxis::PositiveX) { OutOther = EOrientAxis::PositiveY; } break; case EOrientAxis::NegativeY: if (OutOther == InRef || OutOther == EOrientAxis::PositiveY) { OutOther = EOrientAxis::PositiveZ; } break; case EOrientAxis::NegativeZ: if (OutOther == InRef || OutOther == EOrientAxis::PositiveZ) { OutOther = EOrientAxis::PositiveX; } break; default: break; } };
2667   Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
2668   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOrientOptions, Primary))
2670     Вызывает CheckAxis(Options.Primary, Options.Secondary)
2671     Завершает вызов без значения
2674   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOrientOptions, Secondary))
2676     Вызывает CheckAxis(Options.Secondary, Options.Primary)
2677     Завершает вызов без значения
```

<a id="sym-670128"></a>

## UOrientingProperties::PostEditChangeProperty::__anonf9e9ff763a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2623 · function

```
UOrientingProperties::PostEditChangeProperty::__anonf9e9ff763a02(const EOrientAxis& InRef, EOrientAxis& OutOther)
```

Лямбда AST · строки 2623–2665

```
2622 Захват лямбды — [&]
2624 Выбор ветви — switch (InRef)
2626   Ветка EOrientAxis::PositiveX
2627     Если (OutOther == InRef || OutOther == EOrientAxis::NegativeX)
2629       Записывает в OutOther значение EOrientAxis::PositiveY
2631     Выходит из ближайшего цикла или switch — break;
2632   Ветка EOrientAxis::PositiveY
2633     Если (OutOther == InRef || OutOther == EOrientAxis::NegativeY)
2635       Записывает в OutOther значение EOrientAxis::PositiveZ
2637     Выходит из ближайшего цикла или switch — break;
2638   Ветка EOrientAxis::PositiveZ
2639     Если (OutOther == InRef || OutOther == EOrientAxis::NegativeZ)
2641       Записывает в OutOther значение EOrientAxis::PositiveX
2643     Выходит из ближайшего цикла или switch — break;
2644   Ветка EOrientAxis::NegativeX
2645     Если (OutOther == InRef || OutOther == EOrientAxis::PositiveX)
2647       Записывает в OutOther значение EOrientAxis::PositiveY
2649     Выходит из ближайшего цикла или switch — break;
2650   Ветка EOrientAxis::NegativeY
2651     Если (OutOther == InRef || OutOther == EOrientAxis::PositiveY)
2653       Записывает в OutOther значение EOrientAxis::PositiveZ
2655     Выходит из ближайшего цикла или switch — break;
2656   Ветка EOrientAxis::NegativeZ
2657     Если (OutOther == InRef || OutOther == EOrientAxis::PositiveZ)
2659       Записывает в OutOther значение EOrientAxis::PositiveX
2661     Выходит из ближайшего цикла или switch — break;
2662   Ветка default
2663     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-670129"></a>

## UProjectionProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2684 · function

```
void UProjectionProperties::Initialize(USkeletonEditingTool * ParentToolIn,TObjectPtr<UPreviewMesh> InPreviewMesh)
```

AST · строки 2684–2688

```
2686 Записывает в ParentTool значение ParentToolIn
2687 Записывает в PreviewMesh значение InPreviewMesh
```

<a id="sym-670130"></a>

## UProjectionProperties::UpdatePlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2690 · function

```
void UProjectionProperties::UpdatePlane(const UGizmoViewContext & InViewContext,const FVector & InOrigin)
```

AST · строки 2690–2694

```
2692 Записывает в PlaneNormal значение -InViewContext.GetViewDirection()
2693 Записывает в PlaneOrigin значение InOrigin
```

<a id="sym-670131"></a>

## UProjectionProperties::GetProjectionPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonEditingTool.cpp, строка 2696 · function

```
bool UProjectionProperties::GetProjectionPoint(const FInputDeviceRay & InRay,FVector & OutHitPoint) const
```

AST · строки 2696–2775

```
2698 Объявляет — const FRay& WorldRay = InRay.WorldRay;
2700 Если (PreviewMesh.IsValid())
2702   Если (ProjectionType == EProjectionType::OnMesh)
2704     Объявляет — FHitResult Hit;
2705     Если (PreviewMesh->FindRayIntersection(WorldRay, Hit))
2707       Записывает в OutHitPoint значение WorldRay.Origin + WorldRay.Direction * Hit.Distance
2708       Возвращает true
2712   Если (ProjectionType == EProjectionType::WithinMesh)
2714     Объявляет — using namespace UE::Geometry;
2716     Если (FDynamicMeshAABBTree3* MeshAABBTree = PreviewMesh->GetSpatial())
2718       Операция — using HitResult = MeshIntersection::FHitIntersectionResult;
2719       Объявляет — TArray<HitResult> Hits;
2721       Если (MeshAABBTree->FindAllHitTriangles(WorldRay, Hits))
2723         Если (Hits.Num() == 1)
2725           Записывает в OutHitPoint значение WorldRay.Origin + WorldRay.Direction * Hits[0].Distance
2726           Возвращает true
2733         Объявляет — static constexpr int32 Index0 = 0;
2734         Объявляет — static constexpr int32 Index1 = 1;
2736         Объявляет — const double d0 = Hits[Index0].Distance;
2737         Объявляет — const double d1 = Hits[Index1].Distance;
2738         Записывает в OutHitPoint значение WorldRay.Origin + WorldRay.Direction * ((d0+d1)*0.5)
2739         Возвращает true
2743     Объявляет — FHitResult Hit;
2744     Если (PreviewMesh->FindRayIntersection(WorldRay, Hit))
2746       Записывает в OutHitPoint значение WorldRay.Origin + WorldRay.Direction * Hit.Distance
2747       Возвращает true
2753 Если (FMath::IsNearlyZero(FVector::DotProduct(PlaneNormal, WorldRay.Direction)))
2755   Возвращает false
2758 Объявляет — const FPlane Plane(PlaneOrigin, PlaneNormal);
2760 Если (CameraState.bIsOrthographic)
2762   Записывает в OutHitPoint значение FVector::PointPlaneProject(WorldRay.Origin, Plane)
2763   Возвращает true
2766 Объявляет — const double HitDepth = FMath::RayPlaneIntersectionParam(WorldRay.Origin, WorldRay.Direction, Plane);
2767 Если (HitDepth < 0.0)
2769   Возвращает false
2772 Записывает в OutHitPoint значение WorldRay.Origin + WorldRay.Direction * HitDepth
2774 Возвращает true
```

<a id="sym-670132"></a>

## USkeletonTransformProxy::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonTransformProxy.cpp, строка 8 · function

```
FTransform USkeletonTransformProxy::GetTransform() const
```

AST · строки 8–11

```
10 Возвращает SharedTransform
```

<a id="sym-670133"></a>

## USkeletonTransformProxy::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonTransformProxy.cpp, строка 13 · function

```
void USkeletonTransformProxy::Initialize(const FTransform & InTransform,const EToolContextCoordinateSystem & InTransformMode)
```

AST · строки 13–18

```
15 Вызывает Objects.Reset()
16 Записывает в SharedTransform значение InitialSharedTransform = InTransform
17 Записывает в TransformMode значение InTransformMode
```

<a id="sym-670134"></a>

## USkeletonTransformProxy::UpdateSharedTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonTransformProxy.cpp, строка 20 · function

```
void USkeletonTransformProxy::UpdateSharedTransform()
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-670135"></a>

## USkeletonTransformProxy::UpdateObjects

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonTransformProxy.cpp, строка 25 · function

```
void USkeletonTransformProxy::UpdateObjects()
```

AST · строки 25–46

```
27 Объявляет — const FTransform OffsetTransform = SharedTransform.GetRelativeTransform(InitialSharedTransform);
28 Объявляет — const FVector DeltaTranslation = OffsetTransform.GetTranslation();
29 Объявляет — const FQuat DeltaRotation = OffsetTransform.GetRotation();
30 Объявляет — const bool bApplyLocal = TransformMode == EToolContextCoordinateSystem::Local;
32 Перебор — for (FRelativeObject& Object : Objects)
34   Если (bApplyLocal)
36     Вызывает Object.SetTransformFunc(OffsetTransform * Object.StartTransform)
38   Иначе
40     Объявляет — FTransform Transform = Object.StartTransform;
41     Вызывает Transform.SetRotation(DeltaRotation * Transform.GetRotation())
42     Вызывает Transform.SetTranslation(DeltaTranslation + Transform.GetTranslation())
43     Вызывает Object.SetTransformFunc(Transform)
```

<a id="sym-670136"></a>

## USkeletonTransformProxy::IsValid

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkeletonTransformProxy.cpp, строка 48 · function

```
bool USkeletonTransformProxy::IsValid() const
```

AST · строки 48–51

```
50 Возвращает !Objects.IsEmpty()
```

<a id="sym-670137"></a>

## USkinWeightsBindingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 36 · function

```
bool USkinWeightsBindingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 36–39

```
38 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, FToolTargetTypeRequirements()) == 1
```

<a id="sym-670138"></a>

## USkinWeightsBindingToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 42 · function

```
UMultiSelectionMeshEditingTool * USkinWeightsBindingToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 42–47

```
44 Объявляет — USkinWeightsBindingTool* Tool = NewObject<USkinWeightsBindingTool>(SceneState.ToolManager);
45 Вызывает Tool->Init(SceneState)
46 Возвращает Tool
```

<a id="sym-670139"></a>

## USkinWeightsBindingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 49 · function

```
const FToolTargetTypeRequirements & USkinWeightsBindingToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 49–59

```
51 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UMeshDescriptionProvider::StaticClass(), UMeshDescriptionCommitter::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), USkeletonProvider::StaticClass() });
58 Возвращает TypeRequirements
```

<a id="sym-670140"></a>

## USkinWeightsBindingTool::USkinWeightsBindingTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 61 · function

```
USkinWeightsBindingTool::USkinWeightsBindingTool()
```

AST · строки 61–66

```
63 Записывает в Properties значение CreateDefaultSubobject<USkinWeightsBindingToolProperties>(TEXT("SkinWeightsBindingProperties"))
65 Вызывает Properties->ClearFlags(RF_Transactional)
```

<a id="sym-670141"></a>

## USkinWeightsBindingTool::~USkinWeightsBindingTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 69 · function

```
USkinWeightsBindingTool::~USkinWeightsBindingTool()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-670142"></a>

## USkinWeightsBindingTool::Init

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 73 · function

```
void USkinWeightsBindingTool::Init(const FToolBuilderState & InSceneState)
```

AST · строки 73–77

```
75 Объявляет — const UContextObjectStore* ContextObjectStore = InSceneState.ToolManager->GetContextObjectStore();
76 Записывает в EditorContext значение ContextObjectStore->FindContext<USkeletalMeshEditorContextObjectBase>()
```

<a id="sym-670143"></a>

## USkinWeightsBindingTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 79 · function

```
void USkinWeightsBindingTool::Setup()
```

AST · строки 79–185

```
81 Вызывает Super::Setup()
83 Если (ensure(Properties))
85   Вызывает Properties->RestoreProperties(this)
87   Если (Properties->CurrentBone != NAME_None)
89     Объявляет — const FName RestoredCurrentBone = Properties->CurrentBone;
90     Записывает в Properties->CurrentBone значение NAME_None
91     Записывает в PendingUpdateFunction значение [this, RestoredCurrentBone]() { const int32 BoneIndex = ReferenceSkeleton.FindRawBoneIndex(RestoredCurrentBone); Properties->CurrentBone = BoneIndex != INDEX_NONE ? RestoredCurrentBone : NAME_None; UpdateVisualization(); }
100 Если (!ensure(Targets.Num() > 0) || !ensure(Targets[0]))
102   Завершает вызов без значения
105 Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(Targets[0]);
106 Записывает в ReferenceSkeleton значение SkeletonProvider->GetSkeleton()
108 Вызывает UE::ToolTarget::HideSourceObject(Targets[0])
109 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this, "Preview")
110 Вызывает Preview->Setup(GetTargetWorld(), this)
111 Вызывает Preview->SetIsMeshTopologyConstant(true, EMeshRenderAttributeFlags::VertexColors)
112 Вызывает Preview->OnMeshUpdated.AddLambda([this](UMeshOpPreviewWithBackgroundCompute* Compute) { UpdateVisualization(); })
117 Объявляет — const FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Targets[0]);
118 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
120 Объявляет — UMaterialInterface* VtxColorMaterial = GetToolManager()->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial);
121 Записывает в Preview->OverrideMaterial значение VtxColorMaterial
123 Объявляет — auto UpdateOccupancy = [this]() { Occupancy.Reset(); if (Properties->BindingType == ESkinWeightsBindType::GeodesicVoxel && Properties->bDebugDraw) { Occupancy = MakeShared<UE::Geometry::FOccupancyGrid3>(*OriginalMesh, Properties->VoxelResolution); } };
133 Объявляет — auto HandlePropertyChange = [this, UpdateOccupancy](const bool bUpdateOperator) { if (bUpdateOperator) { Preview->InvalidateResult(); UpdateOccupancy(); } UpdateVisualization(); };
143 Вызывает Properties->WatchProperty(Properties->CurrentBone, [HandlePropertyChange](FName) { HandlePropertyChange(false); })
145 Вызывает Properties->WatchProperty(Properties->BindingType, [HandlePropertyChange](ESkinWeightsBindType) { HandlePropertyChange(true); })
147 Вызывает Properties->WatchProperty(Properties->Stiffness, [HandlePropertyChange](float) { HandlePropertyChange(true); })
149 Вызывает Properties->WatchProperty(Properties->MaxInfluences, [HandlePropertyChange](int32) { HandlePropertyChange(true); })
151 Вызывает Properties->WatchProperty(Properties->VoxelResolution, [HandlePropertyChange](int32) { HandlePropertyChange(true); })
154 Записывает в EditedMeshDescription значение MakeUnique<FMeshDescription>()
155 Записывает в *EditedMeshDescription значение *UE::ToolTarget::GetMeshDescription(Targets[0])
157 Записывает в OriginalMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
158 Записывает в *OriginalMesh значение UE::ToolTarget::GetDynamicMeshCopy(Targets[0])
162 Вызывает Preview->PreviewMesh->SetTransform((FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[0]))
163 Вызывает Preview->PreviewMesh->SetShadowsEnabled(false)
164 Вызывает Preview->PreviewMesh->UpdatePreview(OriginalMesh.Get())
165 Вызывает SkeletalMeshToolsHelper::SetupPreviewTangentMode(Cast<UDynamicMeshComponent>(Preview->PreviewMesh->GetRootComponent()))
167 Вызывает UpdateOccupancy()
169 Вызывает UpdateVisualization(/*bForce=*/true)
172 Вызывает AddToolPropertySource(Properties)
174 Вызывает Preview->InvalidateResult()
176 Если (EditorContext.IsValid())
178   Вызывает EditorContext->BindTo(this)
181 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Bind Skin"))
182 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Creates a rigid binding for the skin weights."), EToolMessageLevel::UserNotification)
```

<a id="sym-670144"></a>

## USkinWeightsBindingTool::Setup::__anon58e4cb780102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 92 · function

```
USkinWeightsBindingTool::Setup::__anon58e4cb780102()
```

Лямбда AST · строки 92–96

```
91 Захват лямбды — [this, RestoredCurrentBone]
93 Объявляет — const int32 BoneIndex = ReferenceSkeleton.FindRawBoneIndex(RestoredCurrentBone);
94 Записывает в Properties->CurrentBone значение BoneIndex != INDEX_NONE ? RestoredCurrentBone : NAME_None
95 Вызывает UpdateVisualization()
```

<a id="sym-670145"></a>

## USkinWeightsBindingTool::Setup::__anon58e4cb780202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 113 · function

```
USkinWeightsBindingTool::Setup::__anon58e4cb780202(UMeshOpPreviewWithBackgroundCompute* Compute)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this]
114 Вызывает UpdateVisualization()
```

<a id="sym-670146"></a>

## USkinWeightsBindingTool::Setup::__anon58e4cb780302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 124 · function

```
USkinWeightsBindingTool::Setup::__anon58e4cb780302()
```

Лямбда AST · строки 124–130

```
123 Захват лямбды — [this]
125 Вызывает Occupancy.Reset()
126 Если (Properties->BindingType == ESkinWeightsBindType::GeodesicVoxel && Properties->bDebugDraw)
128   Записывает в Occupancy значение MakeShared<UE::Geometry::FOccupancyGrid3>(*OriginalMesh, Properties->VoxelResolution)
```

<a id="sym-670147"></a>

## USkinWeightsBindingTool::Setup::__anon58e4cb780402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 134 · function

```
USkinWeightsBindingTool::Setup::__anon58e4cb780402(const bool bUpdateOperator)
```

Лямбда AST · строки 134–141

```
133 Захват лямбды — [this, UpdateOccupancy]
135 Если (bUpdateOperator)
137   Вызывает Preview->InvalidateResult()
138   Вызывает UpdateOccupancy()
140 Вызывает UpdateVisualization()
```

<a id="sym-670148"></a>

## USkinWeightsBindingTool::Setup::__anon58e4cb780502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 144 · function

```
USkinWeightsBindingTool::Setup::__anon58e4cb780502(FName)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [HandlePropertyChange]
144 Вызывает HandlePropertyChange(false)
```

<a id="sym-670149"></a>

## USkinWeightsBindingTool::Setup::__anon58e4cb780602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 146 · function

```
USkinWeightsBindingTool::Setup::__anon58e4cb780602(ESkinWeightsBindType)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [HandlePropertyChange]
146 Вызывает HandlePropertyChange(true)
```

<a id="sym-670150"></a>

## USkinWeightsBindingTool::Setup::__anon58e4cb780702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 148 · function

```
USkinWeightsBindingTool::Setup::__anon58e4cb780702(float)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [HandlePropertyChange]
148 Вызывает HandlePropertyChange(true)
```

<a id="sym-670151"></a>

## USkinWeightsBindingTool::Setup::__anon58e4cb780802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 150 · function

```
USkinWeightsBindingTool::Setup::__anon58e4cb780802(int32)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [HandlePropertyChange]
150 Вызывает HandlePropertyChange(true)
```

<a id="sym-670152"></a>

## USkinWeightsBindingTool::Setup::__anon58e4cb780902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 152 · function

```
USkinWeightsBindingTool::Setup::__anon58e4cb780902(int32)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [HandlePropertyChange]
152 Вызывает HandlePropertyChange(true)
```

<a id="sym-670153"></a>

## USkinWeightsBindingTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 188 · function

```
void USkinWeightsBindingTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 188–204

```
190 Вызывает Properties->SaveProperties(this)
192 Вызывает UE::ToolTarget::ShowSourceObject(Targets[0])
194 Объявляет — const FDynamicMeshOpResult Result = Preview->Shutdown();
195 Если (ShutdownType == EToolShutdownType::Accept)
197   Вызывает GenerateAsset(Result)
200 Если (EditorContext.IsValid())
202   Вызывает EditorContext->UnbindFrom(this)
```

<a id="sym-670154"></a>

## USkinWeightsBindingTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 207 · function

```
void USkinWeightsBindingTool::OnTick(float DeltaTime)
```

AST · строки 207–216

```
209 Вызывает Preview->Tick(DeltaTime)
211 Если (PendingUpdateFunction)
213   Вызывает PendingUpdateFunction()
214   Вызывает PendingUpdateFunction.Reset()
```

<a id="sym-670155"></a>

## DrawBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 218 · function

```
void DrawBox(IToolsContextRenderAPI * RenderAPI,const FTransform & Transform,const FBox & Box,const FLinearColor & Color,float LineThickness)
```

AST · строки 218–257

```
220 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
221 Объявляет — const float PDIScale = RenderAPI->GetCameraState().GetPDIScalingFactor();
223 Объявляет — const FVector Corners[2] = { Transform.TransformPosition(Box.Min), Transform.TransformPosition(Box.Max) };
228 Объявляет — static constexpr UE::Geometry::FVector3i Offsets[12][2] = { // Bottom {{0, 0, 0}, {1, 0, 0}}, {{1, 0, 0}, {1, 1, 0}}, {{1, 1, 0}, {0, 1, 0}}, {{0, 1, 0}, {0, 0, 0}}, // Top {{0, 0, 1}, {1, 0, 1}}, {{1, 0, 1}, {1, 1, 1}}, {{1, 1, 1}, {0, 1, 1}}, {{0, 1, 1}, {0, 0, 1}}, // Sides {{0, 0, 0}, {0, 0, 1}}, {{1, 0, 0}, {1, 0, 1}}, {{1, 1, 0}, {1, 1, 1}}, {{0, 1, 0}, {0, 1, 1}}, };
249 Цикл — for (int32 Index = 0; Index < 12; Index++)
251   Объявляет — const UE::Geometry::FVector3i* LineOffsets = Offsets[Index];
252   Объявляет — FVector A(Corners[LineOffsets[0].X].X, Corners[LineOffsets[0].Y].Y, Corners[LineOffsets[0].Z].Z);
253   Объявляет — FVector B(Corners[LineOffsets[1].X].X, Corners[LineOffsets[1].Y].Y, Corners[LineOffsets[1].Z].Z);
255   Вызывает PDI->DrawTranslucentLine(A, B, Color, 1, LineThickness * PDIScale)
```

<a id="sym-670156"></a>

## USkinWeightsBindingTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 260 · function

```
void USkinWeightsBindingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 260–287

```
262 Объявляет — using namespace UE::Geometry;
264 Если (Occupancy && Properties->bDebugDraw)
266   Объявляет — constexpr bool bShowInterior = false;
267   Объявляет — constexpr bool bShowBoundary = true;
269   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
270   Объявляет — const FTransform Transform = (FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[0]);
271   Объявляет — float PDIScale = RenderAPI->GetCameraState().GetPDIScalingFactor();
272   Объявляет — const TDenseGrid3<FOccupancyGrid3::EDomain>& OccupancyGrid = Occupancy->GetOccupancyStateGrid();
274   Цикл — for (int32 Index = 0; Index < OccupancyGrid.Num(); Index++)
276     Объявляет — FVector3i OccupancyIndex(OccupancyGrid.GetCoords(Index));
278     Объявляет — const FOccupancyGrid3::EDomain Domain = OccupancyGrid[OccupancyIndex];
279     Если (bShowBoundary && Domain == FOccupancyGrid3::EDomain::Boundary)
281       Объявляет — FBox Box{Occupancy->GetCellBoxFromIndex(OccupancyIndex)};
282       Вызывает DrawBox(RenderAPI, Transform, Box, FLinearColor(1.0, 1.0, 0.0, 0.5), 0.0f)
```

<a id="sym-670157"></a>

## USkinWeightsBindingTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 290 · function

```
bool USkinWeightsBindingTool::CanAccept() const
```

AST · строки 290–293

```
292 Возвращает Super::CanAccept() && Preview->HaveValidResult() && Properties->ConfirmCurrentSettings
```

<a id="sym-670158"></a>

## USkinWeightsBindingTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 295 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> USkinWeightsBindingTool::MakeNewOperator()
```

AST · строки 295–312

```
297 Объявляет — TUniquePtr<UE::Geometry::FSkinBindingOp> Op = MakeUnique<UE::Geometry::FSkinBindingOp>();
299 Записывает в Op->ProfileName значение FSkeletalMeshAttributes::DefaultSkinWeightProfileName
300 Записывает в Op->BindType значение static_cast<UE::Geometry::ESkinBindingType>(Properties->BindingType)
301 Записывает в Op->Stiffness значение Properties->Stiffness
302 Записывает в Op->MaxInfluences значение Properties->MaxInfluences
303 Записывает в Op->VoxelResolution значение Properties->VoxelResolution
305 Записывает в Op->OriginalMesh значение OriginalMesh
306 Вызывает Op->SetTransformHierarchyFromReferenceSkeleton(ReferenceSkeleton)
308 Объявляет — const FTransform3d LocalToWorld = UE::ToolTarget::GetLocalToWorldTransform(Targets[0]);
309 Вызывает Op->SetResultTransform(LocalToWorld)
311 Возвращает Op
```

<a id="sym-670159"></a>

## USkinWeightsBindingTool::IsInputIsolationValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 314 · function

```
bool USkinWeightsBindingTool::IsInputIsolationValidOnOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 314–317

```
316 Возвращает true
```

<a id="sym-670160"></a>

## USkinWeightsBindingTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 319 · function

```
bool USkinWeightsBindingTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 319–322

```
321 Возвращает true
```

<a id="sym-670161"></a>

## USkinWeightsBindingTool::UpdateSkinWeightsFromDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 324 · function

```
bool USkinWeightsBindingTool::UpdateSkinWeightsFromDynamicMesh(FDynamicMesh3 & InResultMesh) const
```

AST · строки 324–352

```
326 Объявляет — using namespace UE::AnimationCore;
327 Объявляет — using namespace UE::Geometry;
329 Если (!InResultMesh.HasAttributes())
331   Возвращает false
334 Объявляет — const FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = InResultMesh.Attributes()->GetSkinWeightsAttribute(FSkeletalMeshAttributes::DefaultSkinWeightProfileName);
335 Если (!SkinWeights)
337   Возвращает false
340 Объявляет — FSkeletalMeshAttributes MeshAttribs(*EditedMeshDescription);
341 Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
343 Объявляет — const int32 NumVertices = EditedMeshDescription->Vertices().Num();
344 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; VertexIndex++)
346   Объявляет — FBoneWeights Weights;
347   Вызывает SkinWeights->GetValue(VertexIndex, Weights)
348   Вызывает VertexSkinWeights.Set(FVertexID(VertexIndex), Weights)
351 Возвращает true
```

<a id="sym-670162"></a>

## USkinWeightsBindingTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 354 · function

```
void USkinWeightsBindingTool::GenerateAsset(const FDynamicMeshOpResult & Result)
```

AST · строки 354–371

```
356 Объявляет — using namespace UE::Geometry;
358 Объявляет — FDynamicMesh3* ResultMesh = Result.Mesh.Get();
359 Вызывает check(ResultMesh != nullptr)
361 Если (!UpdateSkinWeightsFromDynamicMesh(*ResultMesh))
363   Завершает вызов без значения
366 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SkinWeightsBindingToolTransactionName", "Create Rigid Binding"))
368 Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[0], EditedMeshDescription.Get())
370 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-670163"></a>

## USkinWeightsBindingTool::WeightToColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 373 · function

```
FVector4f USkinWeightsBindingTool::WeightToColor(float Value)
```

AST · строки 373–382

```
375 Записывает в Value значение FMath::Clamp(Value, 0.0f, 1.0f)
379 Объявляет — const FLinearColor HSV((1.0f - Value) * 285.0f, 100.0f, 85.0f);
380 Возвращает UE::Geometry::ToVector4<float>(HSV.HSVToLinearRGB())
```

<a id="sym-670164"></a>

## USkinWeightsBindingTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 384 · function

```
void USkinWeightsBindingTool::UpdateVisualization(bool bInForce)
```

AST · строки 384–439

```
386 Объявляет — using namespace UE::AnimationCore;
387 Объявляет — using namespace UE::Geometry;
389 Если (bInForce || Preview->HaveValidNonEmptyResult())
391   Объявляет — const int32 RawBoneIndex = ReferenceSkeleton.FindRawBoneIndex(Properties->CurrentBone);
392   Объявляет — const FBoneIndexType BoneIndex = static_cast<FBoneIndexType>(RawBoneIndex);
395   Вызывает Preview->PreviewMesh->EditMesh([&](FDynamicMesh3& InMesh) { const FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = InMesh.Attributes()->GetSkinWeightsAttribute(FSkeletalMeshAttributes::DefaultSkinWeightProfileName); FDynamicMeshColorOverlay* ColorOverlay = InMesh.Attributes()->PrimaryColors(); if (!ColorOverlay) { InMesh.EnableAttributes(); InMesh.Attributes()->EnablePrimaryColors(); // Create an overlay that has no split elements, init with zero value. ColorOverlay = InMesh.Attributes()->PrimaryColors(); ColorOverlay->CreateFromPredicate([](int /*ParentVID*/, int /*TriIDA*/, int /*TriIDB*/){return true;}, 0.f); } static const FVector4f DefaultColor(WeightToColor(0.f)); FBoneWeights BoneWeights; for (const int32 ElementId : ColorOverlay->ElementIndicesItr()) { if (RawBoneIndex != INDEX_NONE) { const int32 VertexId = ColorOverlay->GetParentVertex(ElementId); SkinWeights->GetValue(VertexId, BoneWeights); float Weight = 0.0f; for (const FBoneWeight BoneWeight: BoneWeights) { if (BoneWeight.GetBoneIndex() == BoneIndex) { Weight = BoneWeight.GetWeight(); break; } } const FVector4f Color(WeightToColor(Weight)); ColorOverlay->SetElement(ElementId, Color); } else { ColorOverlay->SetElement(ElementId, DefaultColor); } } })
```

<a id="sym-670165"></a>

## USkinWeightsBindingTool::UpdateVisualization::__anon58e4cb780a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 396 · function

```
USkinWeightsBindingTool::UpdateVisualization::__anon58e4cb780a02(FDynamicMesh3& InMesh)
```

Лямбда AST · строки 396–437

```
395 Захват лямбды — [&]
397 Объявляет — const FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = InMesh.Attributes()->GetSkinWeightsAttribute(FSkeletalMeshAttributes::DefaultSkinWeightProfileName);
398 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = InMesh.Attributes()->PrimaryColors();
400 Если (!ColorOverlay)
402   Вызывает InMesh.EnableAttributes()
403   Вызывает InMesh.Attributes()->EnablePrimaryColors()
405   Записывает в ColorOverlay значение InMesh.Attributes()->PrimaryColors()
406   Вызывает ColorOverlay->CreateFromPredicate([](int /*ParentVID*/, int /*TriIDA*/, int /*TriIDB*/){return true;}, 0.f)
409 Объявляет — static const FVector4f DefaultColor(WeightToColor(0.f));
411 Объявляет — FBoneWeights BoneWeights;
412 Перебор — for (const int32 ElementId : ColorOverlay->ElementIndicesItr())
414   Если (RawBoneIndex != INDEX_NONE)
416     Объявляет — const int32 VertexId = ColorOverlay->GetParentVertex(ElementId);
417     Вызывает SkinWeights->GetValue(VertexId, BoneWeights)
419     Объявляет — float Weight = 0.0f;
420     Перебор — for (const FBoneWeight BoneWeight: BoneWeights)
422       Если (BoneWeight.GetBoneIndex() == BoneIndex)
424         Записывает в Weight значение BoneWeight.GetWeight()
425         Выходит из ближайшего цикла или switch — break;
429     Объявляет — const FVector4f Color(WeightToColor(Weight));
430     Вызывает ColorOverlay->SetElement(ElementId, Color)
432   Иначе
434     Вызывает ColorOverlay->SetElement(ElementId, DefaultColor)
```

<a id="sym-670166"></a>

## USkinWeightsBindingTool::UpdateVisualization::__anon58e4cb780a02::__anon58e4cb780b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 406 · function

```
USkinWeightsBindingTool::UpdateVisualization::__anon58e4cb780a02::__anon58e4cb780b02(int , int , int )
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — []
406 Возвращает true
```

<a id="sym-670167"></a>

## USkinWeightsBindingTool::HandleSkeletalMeshModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 441 · function

```
void USkinWeightsBindingTool::HandleSkeletalMeshModified(const TArray<FName> & InBoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 441–469

```
443 Выбор ветви — switch (InNotifyType)
445   Ветка ESkeletalMeshNotifyType::BonesAdded
446     Выходит из ближайшего цикла или switch — break;
447   Ветка ESkeletalMeshNotifyType::BonesRemoved
448     Выходит из ближайшего цикла или switch — break;
449   Ветка ESkeletalMeshNotifyType::BonesMoved
450     Выходит из ближайшего цикла или switch — break;
451   Ветка ESkeletalMeshNotifyType::BonesSelected
453     Объявляет — const int32 BoneIndex = InBoneNames.IsEmpty() ? INDEX_NONE : ReferenceSkeleton.FindRawBoneIndex(InBoneNames[0]);
454     Объявляет — const FName NewSelectedBone = BoneIndex != INDEX_NONE ? InBoneNames[0] : NAME_None;
455     Записывает в PendingUpdateFunction значение [this, NewSelectedBone]() { Properties->CurrentBone = NewSelectedBone; UpdateVisualization(); }
461     Выходит из ближайшего цикла или switch — break;
462   Ветка ESkeletalMeshNotifyType::BonesRenamed
463     Выходит из ближайшего цикла или switch — break;
464   Ветка ESkeletalMeshNotifyType::HierarchyChanged
465     Выходит из ближайшего цикла или switch — break;
466   Ветка default
467     Вызывает checkNoEntry()
```

<a id="sym-670168"></a>

## USkinWeightsBindingTool::HandleSkeletalMeshModified::__anon58e4cb780c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsBindingTool.cpp, строка 456 · function

```
USkinWeightsBindingTool::HandleSkeletalMeshModified::__anon58e4cb780c02()
```

Лямбда AST · строки 456–459

```
455 Захват лямбды — [this, NewSelectedBone]
457 Записывает в Properties->CurrentBone значение NewSelectedBone
458 Вызывает UpdateVisualization()
```

<a id="sym-670169"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::GetGeometryElementTypeFromSelectionMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 83 · function

```
UE::Geometry::EGeometryElementType UE::MeshModelingToolsEditorOnly::SelectionUtils::GetGeometryElementTypeFromSelectionMode(const EComponentSelectionMode SelectionMode)
```

AST · строки 83–103

```
85 Объявляет — using namespace UE::Geometry;
86 Если (SelectionMode == EComponentSelectionMode::Vertices)
88   Возвращает EGeometryElementType::Vertex
90 Иначе
90   Если (SelectionMode == EComponentSelectionMode::Edges)
92     Возвращает EGeometryElementType::Edge
94   Иначе
94     Если (SelectionMode == EComponentSelectionMode::Faces)
96       Возвращает EGeometryElementType::Face
98     Иначе
100       Вызывает ensureMsgf(0, TEXT("Unhandled selection mode"))
101       Возвращает EGeometryElementType::Vertex
```

<a id="sym-670170"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 109 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection(USkinWeightsPaintTool & WeightTool,const UE::Geometry::FDynamicMesh3 & Mesh,const EComponentSelectionMode TargetSelectionMode)
```

AST · строки 109–255

```
114 Объявляет — using namespace UE::Geometry;
116 Объявляет — UToolMeshSelector* MeshSelector = WeightTool.GetMainMeshSelector();
117 Записывает в SelectionMechanic значение MeshSelector ? MeshSelector->GetSelectionMechanic() : nullptr
118 Объявляет — const USkinWeightsPaintToolProperties* ToolProperties = WeightTool.GetWeightToolProperties();
120 Если (ensure(ToolProperties && SelectionMechanic))
122   Объявляет — const EComponentSelectionMode SourceSelectionMode = ToolProperties->ComponentSelectionMode;
123   Если (SourceSelectionMode == TargetSelectionMode)
125     Записывает в bPerformConversion значение false
126     Завершает вызов без значения
129   Объявляет — FGeometrySelection SourceSelection;
130   Записывает в SourceSelection.TopologyType значение EGeometryTopologyType::Triangle
131   Записывает в SourceSelection.ElementType значение GetGeometryElementTypeFromSelectionMode(SourceSelectionMode)
133   Вызывает SelectionMechanic->GetSelection_AsTriangleTopology(SourceSelection)
135   Объявляет — const auto VerticesToEdges = [&Mesh](const FGeometrySelection& InVertexSelection) { FGeometrySelection Result; Result.ElementType = EGeometryElementType::Edge; Result.TopologyType = EGeometryTopologyType::Triangle; for (const int EdgeID : Mesh.EdgeIndicesItr()) { const FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EdgeID); if (InVertexSelection.Selection.Contains(Edge.Vert.A) && InVertexSelection.Selection.Contains(Edge.Vert.B)) { const FMeshTriEdgeID TriEdgeID = Mesh.GetTriEdgeIDFromEdgeID(EdgeID); Result.Selection.Add(TriEdgeID.Encoded()); } } return Result; };
155   Объявляет — const auto VerticesToFaces = [&Mesh](const FGeometrySelection& InVertexSelection) { FGeometrySelection Result; Result.ElementType = EGeometryElementType::Face; Result.TopologyType = EGeometryTopologyType::Triangle; for (const int32& TriangleID : Mesh.TriangleIndicesItr()) { const FIndex3i Triangle = Mesh.GetTriangle(TriangleID); if (InVertexSelection.Selection.Contains(Triangle.A) && InVertexSelection.Selection.Contains(Triangle.B) && InVertexSelection.Selection.Contains(Triangle.C)) { Result.Selection.Add(TriangleID); } } return Result; };
175   Объявляет — const auto EdgesToVertices = [this, &Mesh](const FGeometrySelection& InVertexSelection) { FGeometrySelection Result; Result.ElementType = EGeometryElementType::Vertex; Result.TopologyType = EGeometryTopologyType::Triangle; for (const uint64 EdgeID : InVertexSelection.Selection) { const FMeshTriEdgeID TriEdgeID(EdgeID); const int TriEdge = Mesh.GetTriEdge(TriEdgeID.TriangleID, TriEdgeID.TriEdgeIndex); const FDynamicMesh3::FEdge Edge = Mesh.GetEdge(TriEdge); Result.Selection.Add(Edge.Vert.A); Result.Selection.Add(Edge.Vert.B); } return Result; };
194   Объявляет — const auto FacesToVertices = [this, &Mesh](const FGeometrySelection& InVertexSelection) { FGeometrySelection Result; Result.ElementType = EGeometryElementType::Vertex; Result.TopologyType = EGeometryTopologyType::Triangle; for (const uint64 TriangleID : InVertexSelection.Selection) { const FIndex3i Triangle = Mesh.GetTriangle(TriangleID); Result.Selection.Add(Triangle.A); Result.Selection.Add(Triangle.B); Result.Selection.Add(Triangle.C); } return Result; };
211   Если (SourceSelectionMode == EComponentSelectionMode::Vertices && TargetSelectionMode == EComponentSelectionMode::Edges)
214     Записывает в TargetSelection значение VerticesToEdges(SourceSelection)
216   Иначе
216     Если ( SourceSelectionMode == EComponentSelectionMode::Vertices && TargetSelectionMode == EComponentSelectionMode::Faces)
220       Записывает в TargetSelection значение VerticesToFaces(SourceSelection)
222     Иначе
222       Если ( SourceSelectionMode == EComponentSelectionMode::Edges && TargetSelectionMode == EComponentSelectionMode::Vertices)
226         Записывает в TargetSelection значение EdgesToVertices(SourceSelection)
228       Иначе
228         Если ( SourceSelectionMode == EComponentSelectionMode::Edges && TargetSelectionMode == EComponentSelectionMode::Faces)
232           Записывает в TargetSelection значение EdgesToVertices(SourceSelection)
233           Записывает в TargetSelection значение VerticesToFaces(TargetSelection)
235         Иначе
235           Если ( SourceSelectionMode == EComponentSelectionMode::Faces && TargetSelectionMode == EComponentSelectionMode::Vertices)
239             Записывает в TargetSelection значение FacesToVertices(SourceSelection)
241           Иначе
241             Если ( SourceSelectionMode == EComponentSelectionMode::Faces && TargetSelectionMode == EComponentSelectionMode::Edges)
245               Записывает в TargetSelection значение FacesToVertices(SourceSelection)
246               Записывает в TargetSelection значение VerticesToEdges(TargetSelection)
248             Иначе
250               Вызывает ensureMsgf(0, TEXT("Unhandled selection mode"))
253   Вызывает SelectionMechanic->ClearSelection()
```

<a id="sym-670171"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection::__anon352ad0f90102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 136 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection::__anon352ad0f90102(const FGeometrySelection& InVertexSelection)
```

Лямбда AST · строки 136–153

```
135 Захват лямбды — [&Mesh]
137 Объявляет — FGeometrySelection Result;
138 Записывает в Result.ElementType значение EGeometryElementType::Edge
139 Записывает в Result.TopologyType значение EGeometryTopologyType::Triangle
141 Перебор — for (const int EdgeID : Mesh.EdgeIndicesItr())
143   Объявляет — const FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EdgeID);
144   Если (InVertexSelection.Selection.Contains(Edge.Vert.A) && InVertexSelection.Selection.Contains(Edge.Vert.B))
147     Объявляет — const FMeshTriEdgeID TriEdgeID = Mesh.GetTriEdgeIDFromEdgeID(EdgeID);
148     Вызывает Result.Selection.Add(TriEdgeID.Encoded())
152 Возвращает Result
```

<a id="sym-670172"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection::__anon352ad0f90202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 156 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection::__anon352ad0f90202(const FGeometrySelection& InVertexSelection)
```

Лямбда AST · строки 156–173

```
155 Захват лямбды — [&Mesh]
157 Объявляет — FGeometrySelection Result;
158 Записывает в Result.ElementType значение EGeometryElementType::Face
159 Записывает в Result.TopologyType значение EGeometryTopologyType::Triangle
161 Перебор — for (const int32& TriangleID : Mesh.TriangleIndicesItr())
163   Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriangleID);
164   Если (InVertexSelection.Selection.Contains(Triangle.A) && InVertexSelection.Selection.Contains(Triangle.B) && InVertexSelection.Selection.Contains(Triangle.C))
168     Вызывает Result.Selection.Add(TriangleID)
172 Возвращает Result
```

<a id="sym-670173"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection::__anon352ad0f90302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 176 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection::__anon352ad0f90302(const FGeometrySelection& InVertexSelection)
```

Лямбда AST · строки 176–192

```
175 Захват лямбды — [this, &Mesh]
177 Объявляет — FGeometrySelection Result;
178 Записывает в Result.ElementType значение EGeometryElementType::Vertex
179 Записывает в Result.TopologyType значение EGeometryTopologyType::Triangle
181 Перебор — for (const uint64 EdgeID : InVertexSelection.Selection)
183   Объявляет — const FMeshTriEdgeID TriEdgeID(EdgeID);
184   Объявляет — const int TriEdge = Mesh.GetTriEdge(TriEdgeID.TriangleID, TriEdgeID.TriEdgeIndex);
185   Объявляет — const FDynamicMesh3::FEdge Edge = Mesh.GetEdge(TriEdge);
187   Вызывает Result.Selection.Add(Edge.Vert.A)
188   Вызывает Result.Selection.Add(Edge.Vert.B)
191 Возвращает Result
```

<a id="sym-670174"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection::__anon352ad0f90402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 195 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::FWeightToolScopedConvertSelection::__anon352ad0f90402(const FGeometrySelection& InVertexSelection)
```

Лямбда AST · строки 195–209

```
194 Захват лямбды — [this, &Mesh]
196 Объявляет — FGeometrySelection Result;
197 Записывает в Result.ElementType значение EGeometryElementType::Vertex
198 Записывает в Result.TopologyType значение EGeometryTopologyType::Triangle
200 Перебор — for (const uint64 TriangleID : InVertexSelection.Selection)
202   Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriangleID);
203   Вызывает Result.Selection.Add(Triangle.A)
204   Вызывает Result.Selection.Add(Triangle.B)
205   Вызывает Result.Selection.Add(Triangle.C)
208 Возвращает Result
```

<a id="sym-670175"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::~FWeightToolScopedConvertSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 257 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedConvertSelection::~FWeightToolScopedConvertSelection()
```

AST · строки 257–266

```
259 Если (bPerformConversion && SelectionMechanic)
263   Объявляет — constexpr bool bBroadcastSelectionChanged = true;
264   Вызывает SelectionMechanic->SetSelection_AsTriangleTopology(TargetSelection, bBroadcastSelectionChanged)
```

<a id="sym-670176"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::RemapSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 283 · function

```
void UE::MeshModelingToolsEditorOnly::SelectionUtils::RemapSelection(ESelectionRemapDirection Direction,const UE::Geometry::FGeometrySelection & InSelection,UE::Geometry::FGeometrySelection & OutSelection,const UE::Geometry::FDynamicSubmesh3 & Submesh)
```

AST · строки 283–325

```
289 Объявляет — using namespace UE::Geometry;
291 Записывает в OutSelection.TopologyType значение InSelection.TopologyType
292 Записывает в OutSelection.ElementType значение InSelection.ElementType
294 Если (InSelection.ElementType == EGeometryElementType::Vertex)
296   Вызывает Algo::Transform(InSelection.Selection, OutSelection.Selection, [&Submesh, Direction](const uint64 ElementID) { return Direction == ESelectionRemapDirection::ToBaseMesh ? Submesh.MapVertexToBaseMesh(ElementID) : Submesh.MapVertexToSubmesh(ElementID); })
304 Иначе
304   Если (InSelection.ElementType == EGeometryElementType::Edge)
306     Перебор — for (const uint64 EdgeID : InSelection.Selection)
308       Объявляет — FMeshTriEdgeID TriEdgeID(EdgeID);
309       Записывает в TriEdgeID.TriangleID значение Direction == ESelectionRemapDirection::ToBaseMesh ? Submesh.MapTriangleToBaseMesh(TriEdgeID.TriangleID) : Submesh.MapTriangleToSubmesh(TriEdgeID.TriangleID)
312       Вызывает OutSelection.Selection.Add(TriEdgeID.Encoded())
315   Иначе
315     Если (InSelection.ElementType == EGeometryElementType::Face)
317       Вызывает Algo::Transform(InSelection.Selection, OutSelection.Selection, [&Submesh, Direction](const uint64 Index) { return Direction == ESelectionRemapDirection::ToBaseMesh ? Submesh.MapTriangleToBaseMesh(Index) : Submesh.MapTriangleToSubmesh(Index); })
```

<a id="sym-670177"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::RemapSelection::__anon352ad0f90502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 298 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::RemapSelection::__anon352ad0f90502(const uint64 ElementID)
```

Лямбда AST · строки 298–302

```
297 Захват лямбды — [&Submesh, Direction]
299 Возвращает Direction == ESelectionRemapDirection::ToBaseMesh ? Submesh.MapVertexToBaseMesh(ElementID) : Submesh.MapVertexToSubmesh(ElementID)
```

<a id="sym-670178"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::RemapSelection::__anon352ad0f90602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 319 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::RemapSelection::__anon352ad0f90602(const uint64 Index)
```

Лямбда AST · строки 319–323

```
318 Захват лямбды — [&Submesh, Direction]
320 Возвращает Direction == ESelectionRemapDirection::ToBaseMesh ? Submesh.MapTriangleToBaseMesh(Index) : Submesh.MapTriangleToSubmesh(Index)
```

<a id="sym-670179"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedRetainSelection::FWeightToolScopedRetainSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 335 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedRetainSelection::FWeightToolScopedRetainSelection(UWeightToolSelectionIsolator & InIsolator)
```

AST · строки 335–366

```
337 Инициализирует — : Isolator(InIsolator)
339 Объявляет — using namespace UE::Geometry;
341 Объявляет — USkinWeightsPaintTool& WeightTool = InIsolator.GetWeightTool();
342 Объявляет — UToolMeshSelector* MeshSelector = WeightTool.GetMainMeshSelector();
343 Записывает в SelectionMechanic значение MeshSelector ? MeshSelector->GetSelectionMechanic() : nullptr
344 Объявляет — const USkinWeightsPaintToolProperties* ToolProperties = WeightTool.GetWeightToolProperties();
346 Если (ToolProperties && SelectionMechanic)
348   Объявляет — const EComponentSelectionMode SelectionMode = ToolProperties->ComponentSelectionMode;
349   Объявляет — const EGeometryElementType ElementType = GetGeometryElementTypeFromSelectionMode(SelectionMode);
351   Объявляет — FGeometrySelection CurrentSelection;
352   Записывает в CurrentSelection.TopologyType значение EGeometryTopologyType::Triangle
353   Записывает в CurrentSelection.ElementType значение ElementType
354   Вызывает SelectionMechanic->GetSelection_AsTriangleTopology(CurrentSelection)
357   Если (Isolator.IsMeshIsolated())
359     Вызывает RemapSelection(ESelectionRemapDirection::ToBaseMesh, CurrentSelection, FullMeshSelection, Isolator.GetPartialSubmesh())
361   Иначе
363     Записывает в FullMeshSelection значение MoveTemp(CurrentSelection)
```

<a id="sym-670180"></a>

## UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedRetainSelection::~FWeightToolScopedRetainSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 368 · function

```
UE::MeshModelingToolsEditorOnly::SelectionUtils::FWeightToolScopedRetainSelection::~FWeightToolScopedRetainSelection()
```

AST · строки 368–384

```
370 Если (SelectionMechanic)
373   Если (Isolator.IsMeshIsolated())
375     Объявляет — UE::Geometry::FGeometrySelection RestoredSelection;
376     Вызывает RemapSelection(ESelectionRemapDirection::ToSubmesh, FullMeshSelection, RestoredSelection, Isolator.GetPartialSubmesh())
377     Вызывает SelectionMechanic->SetSelection_AsTriangleTopology(RestoredSelection)
379   Иначе
381     Вызывает SelectionMechanic->SetSelection_AsTriangleTopology(FullMeshSelection)
```

<a id="sym-670181"></a>

## ShowEditorMessage

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 395 · function

```
void ShowEditorMessage(ELogVerbosity::Type InMessageType,const FText & InMessage)
```

AST · строки 395–417

```
397 Объявляет — FNotificationInfo Notification(InMessage);
398 Записывает в Notification.bUseSuccessFailIcons значение true
399 Записывает в Notification.ExpireDuration значение 5.0f
401 Объявляет — SNotificationItem::ECompletionState State = SNotificationItem::CS_Success;
403 Выбор ветви — switch(InMessageType)
405   Ветка ELogVerbosity::Warning
406     Вызывает UE_LOGF(LogMeshModelingToolsEditor, Warning, "%ls", *InMessage.ToString())
407     Выходит из ближайшего цикла или switch — break;
408   Ветка ELogVerbosity::Error
409     Записывает в State значение SNotificationItem::CS_Fail
410     Вызывает UE_LOGF(LogMeshModelingToolsEditor, Error, "%ls", *InMessage.ToString())
411     Выходит из ближайшего цикла или switch — break;
412   Ветка default
413     Выходит из ближайшего цикла или switch — break;
416 Вызывает FSlateNotificationManager::Get().AddNotification(Notification)->SetCompletionState(State)
```

<a id="sym-670182"></a>

## SkinPaintTool::GetLODId

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 422 · function

```
EMeshLODIdentifier SkinPaintTool::GetLODId(const FName InLODName)
```

AST · строки 422–440

```
424 Объявляет — static const TMap<FName, EMeshLODIdentifier> LODs({ {"LOD0", EMeshLODIdentifier::LOD0}, {"LOD1", EMeshLODIdentifier::LOD1}, {"LOD2", EMeshLODIdentifier::LOD2}, {"LOD3", EMeshLODIdentifier::LOD3}, {"LOD4", EMeshLODIdentifier::LOD4}, {"LOD5", EMeshLODIdentifier::LOD5}, {"LOD6", EMeshLODIdentifier::LOD6}, {"LOD7", EMeshLODIdentifier::LOD7}, {"HiResSource", EMeshLODIdentifier::HiResSource}, {"Default", EMeshLODIdentifier::Default}, {"MaxQuality", EMeshLODIdentifier::MaxQuality} });
438 Объявляет — const EMeshLODIdentifier* LODIdFound = LODs.Find(InLODName);
439 Возвращает LODIdFound ? *LODIdFound : EMeshLODIdentifier::Default
```

<a id="sym-670183"></a>

## SkinPaintTool::GetLODName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 442 · function

```
FName SkinPaintTool::GetLODName(const EMeshLODIdentifier InLOD)
```

AST · строки 442–460

```
444 Объявляет — static const TMap<EMeshLODIdentifier, FName> LODs({ {EMeshLODIdentifier::LOD0, "LOD0"}, {EMeshLODIdentifier::LOD1, "LOD1"}, {EMeshLODIdentifier::LOD2, "LOD2"}, {EMeshLODIdentifier::LOD3, "LOD3"}, {EMeshLODIdentifier::LOD4, "LOD4"}, {EMeshLODIdentifier::LOD5, "LOD5"}, {EMeshLODIdentifier::LOD6, "LOD6"}, {EMeshLODIdentifier::LOD7, "LOD7"}, {EMeshLODIdentifier::HiResSource, "HiResSource"}, {EMeshLODIdentifier::Default, "Default"}, {EMeshLODIdentifier::MaxQuality, "MaxQuality"} });
458 Объявляет — const FName* Name = LODs.Find(InLOD);
459 Возвращает Name ? *Name : NAME_None
```

<a id="sym-670184"></a>

## SkinPaintTool::CreateNewName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 463 · function

```
const FName & SkinPaintTool::CreateNewName()
```

Границы Ctags · строки 463–467

```
465 Объявляет — static const FName CreateNew("Create New...");
466 Возвращает CreateNew
```

<a id="sym-670185"></a>

## SkinPaintTool::NewProfilePlaceHolderName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 469 · function

```
const TCHAR * SkinPaintTool::NewProfilePlaceHolderName()
```

AST · строки 469–473

```
471 Объявляет — static const TCHAR* Name = TEXT("SkinWeightsPaintTool_NewProfilePlaceHolderName");
472 Возвращает Name
```

<a id="sym-670186"></a>

## SkinPaintTool::GetOrCreateSkinWeightsAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 475 · function

```
UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute * SkinPaintTool::GetOrCreateSkinWeightsAttribute(FDynamicMesh3 & InMesh,const FName InProfileName)
```

AST · строки 475–485

```
477 Объявляет — using namespace UE::Geometry;
478 Объявляет — FDynamicMeshVertexSkinWeightsAttribute* Attribute = InMesh.Attributes()->GetSkinWeightsAttribute(InProfileName);
479 Если (Attribute == nullptr)
481   Записывает в Attribute значение new FDynamicMeshVertexSkinWeightsAttribute(&InMesh)
482   Вызывает InMesh.Attributes()->AttachSkinWeightsAttribute(InProfileName, Attribute)
484 Возвращает Attribute
```

<a id="sym-670187"></a>

## SkinPaintTool::RenameSkinWeightsAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 487 · function

```
bool SkinPaintTool::RenameSkinWeightsAttribute(FDynamicMesh3 & InMesh,const FName InOldName,const FName InNewName)
```

AST · строки 487–500

```
489 Объявляет — using namespace UE::Geometry;
490 Если (FDynamicMeshVertexSkinWeightsAttribute* Attribute = InMesh.Attributes()->GetSkinWeightsAttribute(InOldName))
492   Объявляет — FDynamicMeshVertexSkinWeightsAttribute* NewAttribute = GetOrCreateSkinWeightsAttribute(InMesh, InNewName);
493   Записывает в *NewAttribute значение MoveTemp(*Attribute)
495   Вызывает InMesh.Attributes()->RemoveSkinWeightsAttribute(InOldName)
496   Возвращает true
499 Возвращает false
```

<a id="sym-670188"></a>

## FPaintToolWeightsDataSource::FWeightSourceScope::FWeightSourceScope

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 518 · function

```
FPaintToolWeightsDataSource::FWeightSourceScope::FWeightSourceScope(FPaintToolWeightsDataSource & InDataSource,EWeightSource InTransientSource)
```

AST · строки 518–522

```
519 Инициализирует — : DataSource(InDataSource), PreviousSource(InDataSource.Source)
521 Записывает в DataSource.Source значение InTransientSource
```

<a id="sym-670189"></a>

## FPaintToolWeightsDataSource::FWeightSourceScope::~FWeightSourceScope

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 523 · function

```
FPaintToolWeightsDataSource::FWeightSourceScope::~FWeightSourceScope()
```

Выполняет присваивание DataSource.Source из PreviousSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 523–526

```
525 Записывает в DataSource.Source значение PreviousSource
```

<a id="sym-670190"></a>

## FPaintToolWeightsDataSource::FWeightSourceScope::FWeightSourceScope

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 527 · prototype

```
FPaintToolWeightsDataSource::FWeightSourceScope::FWeightSourceScope(const FWeightSourceScope &)
```

Явное объявление · строки 527–527

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-670191"></a>

## FPaintToolWeightsDataSource::FWeightSourceScope::operator =

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 528 · prototype

```
FWeightSourceScope & FPaintToolWeightsDataSource::FWeightSourceScope::operator =(const FWeightSourceScope &)
```

Явное объявление · строки 528–528

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-670192"></a>

## FPaintToolWeightsDataSource::FPaintToolWeightsDataSource

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 535 · function

```
FPaintToolWeightsDataSource::FPaintToolWeightsDataSource(const FSkinToolWeights * InWeights)
```

AST · строки 535–539

```
536 Инициализирует — : Weights(InWeights)
538 Вызывает checkSlow(Weights)
```

<a id="sym-670193"></a>

## FPaintToolWeightsDataSource::~FPaintToolWeightsDataSource

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 541 · prototype

```
FPaintToolWeightsDataSource::~FPaintToolWeightsDataSource()
```

Явное объявление · строки 541–541

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-670194"></a>

## FPaintToolWeightsDataSource::GetBoneNum

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 543 · function

```
int32 FPaintToolWeightsDataSource::GetBoneNum(const int32 VertexID)
```

AST · строки 543–546

```
545 Возвращает GetBuffer()[VertexID].Num()
```

<a id="sym-670195"></a>

## FPaintToolWeightsDataSource::GetBoneIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 548 · function

```
int32 FPaintToolWeightsDataSource::GetBoneIndex(const int32 VertexID,const int32 Index)
```

AST · строки 548–551

```
550 Возвращает GetBuffer()[VertexID][Index].BoneID
```

<a id="sym-670196"></a>

## FPaintToolWeightsDataSource::GetBoneWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 553 · function

```
float FPaintToolWeightsDataSource::GetBoneWeight(const int32 VertexID,const int32 Index)
```

AST · строки 553–556

```
555 Возвращает GetBuffer()[VertexID][Index].Weight
```

<a id="sym-670197"></a>

## FPaintToolWeightsDataSource::GetWeightOfBoneOnVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 558 · function

```
float FPaintToolWeightsDataSource::GetWeightOfBoneOnVertex(const int32 VertexID,const int32 BoneIndex)
```

AST · строки 558–561

```
560 Возвращает Weights->GetWeightOfBoneOnVertex(BoneIndex, VertexID, GetBuffer())
```

<a id="sym-670198"></a>

## FPaintToolWeightsDataSource::GetBuffer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 565 · function

```
const TArray<VertexWeights> & FPaintToolWeightsDataSource::GetBuffer() const
```

Границы Ctags · строки 565–568

```
567 Возвращает Source == EWeightSource::Current ? Weights->CurrentWeights : Weights->PreChangeWeights
```

<a id="sym-670199"></a>

## FDirectEditWeightState::Reset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 574 · function

```
void FDirectEditWeightState::Reset()
```

AST · строки 574–578

```
576 Записывает в bInTransaction значение false
577 Записывает в StartValue значение CurrentValue = GetModeDefaultValue()
```

<a id="sym-670200"></a>

## FDirectEditWeightState::GetModeDefaultValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 580 · function

```
float FDirectEditWeightState::GetModeDefaultValue()
```

AST · строки 580–590

```
582 Объявляет — static TMap<EWeightEditOperation, float> DefaultModeValues = { {EWeightEditOperation::Add, 0.0f}, {EWeightEditOperation::Replace, .0f}, {EWeightEditOperation::Multiply, 1.f}, {EWeightEditOperation::Relax, 0.f} };
589 Возвращает DefaultModeValues[EditMode]
```

<a id="sym-670201"></a>

## FDirectEditWeightState::GetModeMinValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 592 · function

```
float FDirectEditWeightState::GetModeMinValue()
```

AST · строки 592–602

```
594 Объявляет — static TMap<EWeightEditOperation, float> MinModeValues = { {EWeightEditOperation::Add, -1.f}, {EWeightEditOperation::Replace, 0.f}, {EWeightEditOperation::Multiply, 0.f}, {EWeightEditOperation::Relax, 0.f} };
601 Возвращает MinModeValues[EditMode]
```

<a id="sym-670202"></a>

## FDirectEditWeightState::GetModeMaxValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 604 · function

```
float FDirectEditWeightState::GetModeMaxValue()
```

AST · строки 604–614

```
606 Объявляет — static TMap<EWeightEditOperation, float> MaxModeValues = { {EWeightEditOperation::Add, 1.f}, {EWeightEditOperation::Replace, 1.f}, {EWeightEditOperation::Multiply, 2.f}, {EWeightEditOperation::Relax, 10.f} };
613 Возвращает MaxModeValues[EditMode]
```

<a id="sym-670203"></a>

## USkinWeightsPaintToolProperties::USkinWeightsPaintToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 616 · function

```
USkinWeightsPaintToolProperties::USkinWeightsPaintToolProperties()
```

AST · строки 616–653

```
617 Инициализирует — : CustomVersion(ESkinWeightsPaintToolPropertiesCustomVersion::NoVersion)
619 Вызывает BrushConfigs.Add(EWeightEditOperation::Add, &BrushConfigAdd)
620 Вызывает BrushConfigs.Add(EWeightEditOperation::Replace, &BrushConfigReplace)
621 Вызывает BrushConfigs.Add(EWeightEditOperation::Multiply, &BrushConfigMultiply)
622 Вызывает BrushConfigs.Add(EWeightEditOperation::Relax, &BrushConfigRelax)
626 Записывает в BrushConfigMultiply.Strength значение 0.9f
628 Вызывает LoadConfig()
630 Если (LinearColorRamp.IsEmpty())
632   Объявляет — const TArray<FLinearColor> DefaultColorRamp { FLinearColor(0.8f, 0.4f, 0.8f), // Purple FLinearColor(0.f, 0.f, 0.5f), // Dark Blue FLinearColor(0.2f, 0.2f, 1.0f), // Light Blue FLinearColor(0.f, 1.f, 0.f), // Green FLinearColor(1.f, 1.f, 0.f), // Yellow FLinearColor(1.f, 0.65f, 0.f), // Orange FLinearColor(1.f, 0.f, 0.f) // Red };
643   Объявляет — float Time = 0.f;
644   Объявляет — const float Delta = 1.f / (DefaultColorRamp.Num() - 1);
645   Перебор — for (const FLinearColor& LinearColor : DefaultColorRamp)
647     Объявляет — constexpr bool bOnlyRGB = true;
648     Вызывает LinearColorRamp.SetColorAtTime(Time, LinearColor, bOnlyRGB)
650     Обновляет Time операцией += с Delta
```

<a id="sym-670204"></a>

## USkinWeightsPaintToolProperties::RestoreProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 655 · function

```
void USkinWeightsPaintToolProperties::RestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier)
```

AST с фрагментами · строки 655–714

```
657 Вызывает Super::RestoreProperties(RestoreToTool, CacheIdentifier)
660 Если (CustomVersion < ESkinWeightsPaintToolPropertiesCustomVersion::SkinWeightPaintToolUseLinearColorRamp)
662   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!ColorRamp.IsEmpty())
665   Вызывает LinearColorRamp.Reset()
667   Объявляет — constexpr bool bOnlyRGB = true;
668   Вызывает LinearColorRamp.SetColorAtTime(0.f, ColorRamp[0], bOnlyRGB)
670   Объявляет — const float DeltaTime = ColorRamp.Num() > 1 ? 1.f / (ColorRamp.Num() - 1) : 0.f;
671   Цикл — for (int32 RampStepIndex = 1; RampStepIndex < ColorRamp.Num() - 1; RampStepIndex++)
673     Если (!FMath::Lerp(ColorRamp[RampStepIndex - 1], ColorRamp[RampStepIndex + 1], .5f).Equals(ColorRamp[RampStepIndex]))
676       Объявляет — const FLinearColor Color = FLinearColor(ColorRamp[RampStepIndex]).CopyWithNewOpacity(1.f);
677       Вызывает LinearColorRamp.SetColorAtTime(DeltaTime * RampStepIndex, Color, bOnlyRGB)
681   Вызывает LinearColorRamp.SetColorAtTime(1.f, FLinearColor(ColorRamp.Last()).CopyWithNewOpacity(1.f), bOnlyRGB)
683   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CustomVersion = ESkinWeightsPaintToolPropertiesCustomVersion::SkinWeightPaintToolUseLinearColorRamp;
686   Вызывает SaveProperties(RestoreToTool, CacheIdentifier)
687   Вызывает SaveConfig()
694 Если (CustomVersion < ESkinWeightsPaintToolPropertiesCustomVersion::SkinWeightPaintToolClampStrengthToUnit)
696   Записывает в BrushConfigAdd.Strength значение FMath::Clamp(BrushConfigAdd.Strength, 0.f, 1.f)
697   Записывает в BrushConfigReplace.Strength значение FMath::Clamp(BrushConfigReplace.Strength, 0.f, 1.f)
698   Записывает в BrushConfigRelax.Strength значение FMath::Clamp(BrushConfigRelax.Strength, 0.f, 1.f)
699   Записывает в BrushConfigMultiply.Strength значение FMath::Clamp(BrushConfigMultiply.Strength, 0.f, 1.f)
701   Записывает в CustomVersion значение ESkinWeightsPaintToolPropertiesCustomVersion::SkinWeightPaintToolClampStrengthToUnit
702   Вызывает SaveProperties(RestoreToTool, CacheIdentifier)
703   Вызывает SaveConfig()
708 Объявляет — const FSkinWeightBrushConfig& Active = GetBrushConfig();
709 Если (bSyncBrushRadiusAcrossModes)
711   Вызывает SetSharedRadius(Active.Radius)
713 Вызывает SetSharedFalloffMode(Active.FalloffMode)
```

<a id="sym-670205"></a>

## SkinWeightLayer::GetLODs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 719 · function

```
TArray<FName> SkinWeightLayer::GetLODs(UToolTarget * InTarget)
```

AST · строки 719–752

```
721 Объявляет — static TArray<FName> Dummy;
723 Если (!InTarget)
725   Возвращает Dummy
728 Объявляет — bool bOutSupportsLODs = false;
729 Объявляет — constexpr bool bOnlyReturnDefaultLOD = false;
732 Объявляет — constexpr bool bExcludeAutoGeneratedLODs = true;
733 Объявляет — const TArray<EMeshLODIdentifier> LODIDSs = UE::ToolTarget::GetMeshDescriptionLODs(InTarget, bOutSupportsLODs, bOnlyReturnDefaultLOD, bExcludeAutoGeneratedLODs);
734 Если (!ensure(bOutSupportsLODs))
736   Возвращает Dummy
739 Объявляет — TArray<FName> LODs;
740 Вызывает LODs.Reserve(LODIDSs.Num())
741 Перебор — for (const EMeshLODIdentifier LODId: LODIDSs)
743   Объявляет — const FName LODName = GetLODName(LODId);
744   Если (LODName != NAME_None)
746     Вызывает LODs.Add(LODName)
749 Вызывает ensure(!LODs.IsEmpty())
751 Возвращает LODs
```

<a id="sym-670206"></a>

## SkinWeightLayer::GetProfilesFromToolTarget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 754 · function

```
TArray<FName> SkinWeightLayer::GetProfilesFromToolTarget(UToolTarget * InTarget,const FName InLOD)
```

AST · строки 754–797

```
756 Если (InTarget)
758   Объявляет — const EMeshLODIdentifier LODId = GetLODId(InLOD);
761   Если (UDynamicMeshComponentToolTarget* DynamicMeshToolTarget = Cast<UDynamicMeshComponentToolTarget>(InTarget))
763     Объявляет — TArray<FName> Profiles;
764     Вызывает DynamicMeshToolTarget->GetDynamicMesh().Attributes()->GetSkinWeightsAttributes().GenerateKeyArray(Profiles)
765     Возвращает Profiles
768   Если (IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(InTarget))
770     Объявляет — const FMeshDescription* MeshDescription = nullptr;
771     Если (MeshDescriptionProvider->SupportsLODs())
773       Объявляет — const FGetMeshParameters Params(true, LODId);
774       Записывает в MeshDescription значение UE::ToolTarget::GetMeshDescription(InTarget, Params)
776     Иначе
778       Записывает в MeshDescription значение UE::ToolTarget::GetMeshDescription(InTarget)
781     Если (MeshDescription)
783       Объявляет — const FSkeletalMeshConstAttributes MeshAttribs(*MeshDescription);
784       Возвращает MeshAttribs.GetSkinWeightProfileNames()
787   Иначе
787     Если (IDynamicMeshProvider* DynamicMeshProvider = Cast<IDynamicMeshProvider>(InTarget))
789       Объявляет — TArray<FName> Profiles;
790       Вызывает DynamicMeshProvider->GetDynamicMesh().Attributes()->GetSkinWeightsAttributes().GenerateKeyArray(Profiles)
791       Возвращает Profiles
795 Объявляет — static const TArray EmptyProfiles = {FSkeletalMeshAttributesShared::DefaultSkinWeightProfileName, CreateNewName()};
796 Возвращает EmptyProfiles
```

<a id="sym-670207"></a>

## USkinWeightsPaintToolProperties::GetTargetSkinWeightProfilesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 802 · function

```
TArray<FName> USkinWeightsPaintToolProperties::GetTargetSkinWeightProfilesFunc() const
```

AST · строки 802–807

```
804 Объявляет — TArray<FName> Profiles = SkinWeightLayer::GetProfilesFromToolTarget(WeightTool->GetTarget(), GetLODName(WeightTool->GetEditingLOD()));
805 Вызывает Profiles.Add(CreateNewName())
806 Возвращает Profiles
```

<a id="sym-670208"></a>

## USkinWeightsPaintToolProperties::GetSourceLODsFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 809 · function

```
TArray<FName> USkinWeightsPaintToolProperties::GetSourceLODsFunc() const
```

AST · строки 809–812

```
811 Возвращает SkinWeightLayer::GetLODs(WeightTool->GetWeightTransferManager()->GetTarget())
```

<a id="sym-670209"></a>

## USkinWeightsPaintToolProperties::GetSourceSkinWeightProfilesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 814 · function

```
TArray<FName> USkinWeightsPaintToolProperties::GetSourceSkinWeightProfilesFunc() const
```

AST · строки 814–818

```
816 Объявляет — UToolTarget* SourceToolTarget = WeightTool->GetWeightTransferManager()->GetTarget();
817 Возвращает SkinWeightLayer::GetProfilesFromToolTarget(SourceToolTarget, SourceLOD)
```

<a id="sym-670210"></a>

## UWeightToolTransferManager::InitialSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 820 · function

```
void UWeightToolTransferManager::InitialSetup(USkinWeightsPaintTool * InWeightTool,FEditorViewportClient * InViewportClient)
```

AST · строки 820–832

```
822 Записывает в WeightTool значение InWeightTool
825 Записывает в WeightTool->GetWeightToolProperties()->MeshSelectMode значение EMeshTransferOption::Target
829 Записывает в MeshSelector значение NewObject<UToolMeshSelector>(this)
830 Объявляет — auto DoNothingOnSelection = [](){};
831 Вызывает MeshSelector->InitialSetup(WeightTool->GetTargetWorld(), WeightTool.Get(), DoNothingOnSelection)
```

<a id="sym-670211"></a>

## UWeightToolTransferManager::InitialSetup::__anon352ad0f90702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 830 · function

```
UWeightToolTransferManager::InitialSetup::__anon352ad0f90702()
```

Лямбда AST · строки 830–830

```
830 Захват лямбды — []
830 Пустое тело функции.
```

<a id="sym-670212"></a>

## UWeightToolTransferManager::SetSourceMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 834 · function

```
void UWeightToolTransferManager::SetSourceMesh(USkeletalMesh * InSkeletalMesh)
```

AST · строки 834–921

```
836 Объявляет — USkinWeightsPaintToolProperties* ToolProperties = WeightTool->GetWeightToolProperties();
837 Если (!InSkeletalMesh || InSkeletalMesh != SourceSkeletalMesh)
839   Записывает в ToolProperties->SourceSkinWeightProfile значение FSkeletalMeshAttributesShared::DefaultSkinWeightProfileName
840   Записывает в ToolProperties->SourceLOD значение "LOD0"
843 Записывает в SourceSkeletalMesh значение InSkeletalMesh
847 Если (SourcePreviewMesh)
849   Вызывает SourcePreviewMesh->SetVisible(false)
850   Вызывает SourcePreviewMesh->Disconnect()
851   Записывает в SourcePreviewMesh значение nullptr
854 Если (SourceTarget)
856   Записывает в SourceTarget значение nullptr
859 Если (MeshSelector)
861   Вызывает MeshSelector->SetIsEnabled(false)
865 Если (!InSkeletalMesh)
867   Вызывает WeightTool->UpdateSelectorState()
868   Завершает вызов без значения
872 Записывает в SourcePreviewMesh значение NewObject<UPreviewMesh>(this)
873 Вызывает SourcePreviewMesh->CreateInWorld(WeightTool->GetTargetWorld(), FTransform::Identity)
876 Записывает в SourceTarget значение WeightTool->GetTargetManager()->BuildTarget(InSkeletalMesh, FToolTargetTypeRequirements())
880 Объявляет — UToolTarget* MainTarget = WeightTool->GetTarget();
881 Если (!MainTarget)
883   Завершает вызов без значения
886 Объявляет — IPrimitiveComponentBackedTarget* PrimitiveComponentTarget = CastChecked<IPrimitiveComponentBackedTarget>(MainTarget);
887 Объявляет — const UPrimitiveComponent* PrimitiveComponent = PrimitiveComponentTarget->GetOwnerComponent();
888 Если (!PrimitiveComponent)
890   Завершает вызов без значения
893 Объявляет — FTransform Transform = UE::ToolTarget::GetLocalToWorldTransform(MainTarget);
894 Объявляет — const FBoxSphereBounds TargetBounds = PrimitiveComponent->CalcBounds(Transform);
895 Объявляет — const FBoxSphereBounds SourceBounds = InSkeletalMesh->GetBounds();
896 Объявляет — FVector Location = Transform.GetLocation();
897 Обновляет Location.X операцией -= с TargetBounds.GetBoxExtrema(1).X
898 Обновляет Location.X операцией -= с 1.1 * SourceBounds.GetBoxExtrema(1).X
899 Вызывает Transform.SetLocation(Location)
900 Записывает в WeightTool->GetWeightToolProperties()->SourcePreviewOffset значение Transform
901 Вызывает SourcePreviewMesh->SetTransform(Transform)
905 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(SourcePreviewMesh, SourceTarget)
906 Объявляет — const EMeshLODIdentifier SourceLODId = GetLODId(ToolProperties->SourceLOD);
907 Объявляет — const FGetMeshParameters SourceParams(true, SourceLODId);
908 Вызывает SourcePreviewMesh->ReplaceMesh(UE::ToolTarget::GetDynamicMeshCopy(SourceTarget, SourceParams))
909 Вызывает SkeletalMeshToolsHelper::SetupPreviewTangentMode(Cast<UDynamicMeshComponent>(SourcePreviewMesh->GetRootComponent()))
912 Объявляет — const FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(SourceTarget);
913 Вызывает SourcePreviewMesh->SetMaterials(MaterialSet.Materials)
916 Вызывает MeshSelector->SetMesh(SourcePreviewMesh, ToolProperties->SourcePreviewOffset)
917 Вызывает MeshSelector->SetIsEnabled(ToolProperties->EditingMode == EWeightEditMode::Mesh)
918 Вызывает MeshSelector->SetComponentSelectionMode(ToolProperties->ComponentSelectionMode)
920 Вызывает WeightTool->UpdateSelectorState()
```

<a id="sym-670213"></a>

## UWeightToolTransferManager::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 923 · function

```
void UWeightToolTransferManager::Shutdown()
```

AST · строки 923–935

```
925 Вызывает SetSourceMesh(nullptr)
927 Если (MeshSelector)
929   Вызывает MeshSelector->Shutdown()
932 Записывает в MeshSelector значение nullptr
933 Записывает в SourcePreviewMesh значение nullptr
934 Записывает в SourceTarget значение nullptr
```

<a id="sym-670214"></a>

## UWeightToolTransferManager::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 937 · function

```
void UWeightToolTransferManager::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 937–943

```
939 Если (MeshSelector)
941   Вызывает MeshSelector->Render(RenderAPI)
```

<a id="sym-670215"></a>

## UWeightToolTransferManager::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 945 · function

```
void UWeightToolTransferManager::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 945–951

```
947 Если (MeshSelector)
949   Вызывает MeshSelector->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-670216"></a>

## UWeightToolTransferManager::TransferWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 953 · function

```
void UWeightToolTransferManager::TransferWeights()
```

AST · строки 953–993

```
955 Если (!ensure(SourceTarget))
959   Объявляет — const FText NotificationText = LOCTEXT("NoSourceTarget", "No source skeletal mesh specified. No weights were transferred.");
960   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
961   Завершает вызов без значения
964 Объявляет — USkinWeightsPaintToolProperties* ToolProperties = WeightTool->GetWeightToolProperties();
966 Объявляет — ISkeletalMeshBackedTarget* SkeletalMeshBackedTarget = Cast<ISkeletalMeshBackedTarget>(WeightTool->GetTarget());
967 Объявляет — const USkeletalMesh* TargetSkeletalMesh = SkeletalMeshBackedTarget ? SkeletalMeshBackedTarget->GetSkeletalMesh() : nullptr;
968 Объявляет — const bool bSameMesh = SourceSkeletalMesh == TargetSkeletalMesh;
969 Объявляет — const bool bSameLOD = WeightTool->GetEditingLOD() == GetLODId(ToolProperties->SourceLOD);
970 Объявляет — const bool bSameProfile = WeightTool->GetActiveSkinWeightProfileName() == ToolProperties->SourceSkinWeightProfile;
971 Объявляет — const bool bVerticesSelectedOnTarget = ToolProperties->EditingMode == EWeightEditMode::Mesh && !WeightTool->GetMainMeshSelector()->GetSelectedVertices().IsEmpty();
972 Объявляет — const bool bVerticesSelectedOnSource = ToolProperties->EditingMode == EWeightEditMode::Mesh && !MeshSelector->GetSelectedVertices().IsEmpty();
973 Объявляет — const bool bHasAnySelectedVertices = bVerticesSelectedOnSource || bVerticesSelectedOnTarget;
974 Объявляет — const bool bOneMeshHasSelectedVertices = bHasAnySelectedVertices && !(bVerticesSelectedOnSource && bVerticesSelectedOnTarget);
977 Если (bSameMesh && bSameLOD && bSameProfile && !bHasAnySelectedVertices)
979   Объявляет — const FText NotificationText = LOCTEXT("IdenticalSourceAndTarget", "Cannot copy weights from the same mesh, LOD and profile without anything selected. No weights were transferred.");
980   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
981   Завершает вызов без значения
985 Если (bSameMesh && bSameLOD && !bSameProfile && bOneMeshHasSelectedVertices)
987   Вызывает TransferWeightsFromSameMeshAndLOD()
989 Иначе
991   Вызывает TransferWeightsFromOtherMeshOrSubset()
```

<a id="sym-670217"></a>

## UWeightToolTransferManager::TransferWeightsFromOtherMeshOrSubset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 995 · function

```
void UWeightToolTransferManager::TransferWeightsFromOtherMeshOrSubset()
```

AST · строки 995–1137

```
997 Объявляет — using UE::Geometry::FDynamicMeshAttributeSet;
998 Объявляет — using UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute;
999 Объявляет — using UE::Geometry::FTransferBoneWeights;
1000 Объявляет — using UE::AnimationCore::FBoneWeights;
1002 Если (!ensure(SourceTarget))
1004   Завершает вызов без значения
1007 Объявляет — USkinWeightsPaintToolProperties* ToolProperties = WeightTool->GetWeightToolProperties();
1010 Объявляет — const EMeshLODIdentifier TargetLODId = WeightTool->GetEditingLOD();
1011 Объявляет — const EMeshLODIdentifier SourceLODId = GetLODId(ToolProperties->SourceLOD);
1014 Объявляет — TArray<int32> SourceTrianglesToIsolate;
1015 Вызывает MeshSelector->GetSelectedTriangles(SourceTrianglesToIsolate)
1017 Объявляет — TArray<int> TargetSelectedVertices = WeightTool->GetMainMeshSelector()->GetSelectedVertices();
1020 Объявляет — ISkeletalMeshBackedTarget* SkeletalMeshBackedTarget = Cast<ISkeletalMeshBackedTarget>(WeightTool->GetTarget());
1021 Объявляет — const USkeletalMesh* TargetSkeletalMesh = SkeletalMeshBackedTarget ? SkeletalMeshBackedTarget->GetSkeletalMesh() : nullptr;
1022 Объявляет — const bool bSameMeshAndLOD = SourceSkeletalMesh == TargetSkeletalMesh && TargetLODId == SourceLODId;
1023 Если (bSameMeshAndLOD)
1025   Если (SourceTrianglesToIsolate.IsEmpty() && TargetSelectedVertices.IsEmpty())
1027     Объявляет — const FText NotificationText = LOCTEXT("SameLODAndNoSelection", "Cannot copy weights between the same LOD on the same mesh without anything selected. No weights were transferred.");
1028     Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
1029     Завершает вызов без значения
1033 Объявляет — FDynamicMesh3& EditedMesh = WeightTool->GetMesh();
1035 Объявляет — FDynamicMesh3 TargetMesh = EditedMesh;
1038 Объявляет — FDynamicMesh3 TmpSourceCopy;
1039 Объявляет — auto GetSourceMesh = [this, bSameMeshAndLOD, SourceLODId, &TmpSourceCopy, &EditedMesh](const TArray<int32>& ToIsolate) -> const FDynamicMesh3* { // use the current EditedMesh to get the current data without having to commit if (bSameMeshAndLOD) { if (ToIsolate.IsEmpty()) { return &EditedMesh; } // create a sub-mesh from the selected triangles to filter the transfer so that it only copies from the selected components const UE::Geometry::FDynamicSubmesh3 PartialSubMesh(&EditedMesh, ToIsolate); TmpSourceCopy = PartialSubMesh.GetSubmesh(); // By default, submesh only have matching attributes enabled, so we need to explicitly copy the ones we need FDynamicMeshAttributeSet* SourceAttributes = TmpSourceCopy.Attributes(); SourceAttributes->CopyBoneAttributes(*EditedMesh.Attributes()); return &TmpSourceCopy; } // otherwise, get the corresponding DynamicMesh for that LOD const FGetMeshParameters SourceParams(true, SourceLODId); FDynamicMesh3 SourceMeshOrig = UE::ToolTarget::GetDynamicMeshCopy(SourceTarget, SourceParams); // create a sub-mesh from the selected triangles to filter the transfer so that it only copies from the selected components if (!ToIsolate.IsEmpty()) { const UE::Geometry::FDynamicSubmesh3 PartialSubMesh(&SourceMeshOrig, ToIsolate); TmpSourceCopy = PartialSubMesh.GetSubmesh(); // By default, submesh only have matching attributes enabled, so we need to explicitly copy the ones we need FDynamicMeshAttributeSet* SourceAttributes = TmpSourceCopy.Attributes(); SourceAttributes->CopyBoneAttributes(*SourceMeshOrig.Attributes()); } else { TmpSourceCopy = MoveTemp(SourceMeshOrig); } return &TmpSourceCopy; };
1078 Объявляет — const FDynamicMesh3* SourceMesh = GetSourceMesh(SourceTrianglesToIsolate);
1079 Если (!ensure(SourceMesh))
1081   Объявляет — const FText NotificationText = LOCTEXT("NoSourceMesh", "Cannot retrieve any source mesh form the current properties.");
1082   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
1083   Завершает вызов без значения
1086 Если (!SourceMesh->HasAttributes() || !SourceMesh->Attributes()->HasBones())
1088   Объявляет — const FText NotificationText = LOCTEXT("NoWeightsFoundInTransfer", "No skin weights were found in the source skeletal mesh. No weights were transferred.");
1089   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
1090   Завершает вызов без значения
1092 Если (SourceMesh->Attributes()->GetNumBones() == 0)
1094   Объявляет — const FText NotificationText = LOCTEXT("NoBonesFoundInTransfer", "No bones were found in the source skeletal mesh. No weights were transferred.");
1095   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
1096   Завершает вызов без значения
1099 Объявляет — FTransferBoneWeights TransferBoneWeights(SourceMesh, ToolProperties->SourceSkinWeightProfile);
1100 Записывает в TransferBoneWeights.TransferMethod значение FTransferBoneWeights::ETransferBoneWeightsMethod::InpaintWeights
1102 Объявляет — FDynamicMeshAttributeSet* TargetAttributes = TargetMesh.Attributes();
1103 Если (!TargetAttributes->HasBones())
1105   Вызывает TargetAttributes->CopyBoneAttributes(*SourceMesh->Attributes())
1117 Если (TransferBoneWeights.Validate() != UE::Geometry::EOperationValidationResult::Ok)
1119   Объявляет — const FText NotificationText = LOCTEXT("TransferWeightsNotValid", "Transfer weights operation unable to validate meshes. No weights were transferred.");
1120   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
1121   Завершает вызов без значения
1124 Объявляет — const FName TargetProfile = WeightTool->GetActiveSkinWeightProfileName();
1125 Если (!TransferBoneWeights.TransferWeightsToMesh(TargetMesh, TargetProfile))
1127   Объявляет — const FText NotificationText = LOCTEXT("TransferWeightsUnknownIssue", "Transfer weights operation encountered an unknown issue. No weights were transferred.");
1128   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
1129   Завершает вызов без значения
1132 Объявляет — FDynamicMeshVertexSkinWeightsAttribute* TransferredSkinWeights = nullptr;
1133 Записывает в TransferredSkinWeights значение TargetAttributes->GetSkinWeightsAttribute(TargetProfile)
1136 Вызывает ApplyTranferredWeightsAsTransaction(TransferredSkinWeights, TargetSelectedVertices, TargetMesh)
```

<a id="sym-670218"></a>

## UWeightToolTransferManager::TransferWeightsFromOtherMeshOrSubset::__anon352ad0f90802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1040 · function

```
const FDynamicMesh3 * UWeightToolTransferManager::TransferWeightsFromOtherMeshOrSubset::__anon352ad0f90802(const TArray<int32>& ToIsolate)
```

Лямбда AST · строки 1040–1076

```
1039 Захват лямбды — [this, bSameMeshAndLOD, SourceLODId, &TmpSourceCopy, &EditedMesh]
1042 Если (bSameMeshAndLOD)
1044   Если (ToIsolate.IsEmpty())
1046     Возвращает &EditedMesh
1050   Объявляет — const UE::Geometry::FDynamicSubmesh3 PartialSubMesh(&EditedMesh, ToIsolate);
1051   Записывает в TmpSourceCopy значение PartialSubMesh.GetSubmesh()
1053   Объявляет — FDynamicMeshAttributeSet* SourceAttributes = TmpSourceCopy.Attributes();
1054   Вызывает SourceAttributes->CopyBoneAttributes(*EditedMesh.Attributes())
1055   Возвращает &TmpSourceCopy
1059 Объявляет — const FGetMeshParameters SourceParams(true, SourceLODId);
1060 Объявляет — FDynamicMesh3 SourceMeshOrig = UE::ToolTarget::GetDynamicMeshCopy(SourceTarget, SourceParams);
1063 Если (!ToIsolate.IsEmpty())
1065   Объявляет — const UE::Geometry::FDynamicSubmesh3 PartialSubMesh(&SourceMeshOrig, ToIsolate);
1066   Записывает в TmpSourceCopy значение PartialSubMesh.GetSubmesh()
1068   Объявляет — FDynamicMeshAttributeSet* SourceAttributes = TmpSourceCopy.Attributes();
1069   Вызывает SourceAttributes->CopyBoneAttributes(*SourceMeshOrig.Attributes())
1071 Иначе
1073   Записывает в TmpSourceCopy значение MoveTemp(SourceMeshOrig)
1075 Возвращает &TmpSourceCopy
```

<a id="sym-670219"></a>

## UWeightToolTransferManager::TransferWeightsFromSameMeshAndLOD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1139 · function

```
void UWeightToolTransferManager::TransferWeightsFromSameMeshAndLOD()
```

AST · строки 1139–1196

```
1141 Если (!ensure(SourceTarget))
1143   Завершает вызов без значения
1146 Объявляет — using UE::Geometry::FDynamicMeshAttributeSet;
1147 Объявляет — using UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute;
1148 Объявляет — using UE::AnimationCore::FBoneWeights;
1150 Объявляет — const USkinWeightsPaintToolProperties* ToolProperties = WeightTool->GetWeightToolProperties();
1153 Объявляет — const FName TargetProfile = WeightTool->GetActiveSkinWeightProfileName();
1154 Объявляет — FDynamicMesh3 TargetMesh = WeightTool->GetMesh();
1156 Объявляет — const FDynamicMeshAttributeSet* TargetAttributes = TargetMesh.Attributes();
1157 Объявляет — FDynamicMeshVertexSkinWeightsAttribute* TransferredSkinWeights = TargetAttributes->GetSkinWeightsAttribute(TargetProfile);
1159 Объявляет — const FDynamicMeshVertexSkinWeightsAttribute* SourceAttributes = TargetAttributes->GetSkinWeightsAttribute(ToolProperties->SourceSkinWeightProfile);
1160 Вызывает check(SourceAttributes != nullptr)
1163 Если (!ensure(SourceAttributes != TransferredSkinWeights))
1165   Объявляет — const FText NotificationText = LOCTEXT("TransferBetweenSame", "Cannot transfer between same LOD & profile. No weights were transferred.");
1166   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
1167   Завершает вызов без значения
1171 Объявляет — TArray<int32> VertexSubset = MeshSelector->GetSelectedVertices();
1172 Если (VertexSubset.IsEmpty())
1175   Записывает в VertexSubset значение WeightTool->GetMainMeshSelector()->GetSelectedVertices()
1178 Если (VertexSubset.IsEmpty())
1181   Вызывает TransferredSkinWeights->Copy(*SourceAttributes)
1183 Иначе
1186   Перебор — for (const int32 VertexID: VertexSubset)
1188     Объявляет — FBoneWeights BoneWeights;
1189     Вызывает SourceAttributes->GetValue(VertexID, BoneWeights)
1190     Вызывает TransferredSkinWeights->SetValue(VertexID, BoneWeights)
1195 Вызывает ApplyTranferredWeightsAsTransaction(TransferredSkinWeights, VertexSubset, TargetMesh)
```

<a id="sym-670220"></a>

## UWeightToolTransferManager::CanTransferWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1198 · function

```
bool UWeightToolTransferManager::CanTransferWeights() const
```

AST · строки 1198–1201

```
1200 Возвращает SourceTarget && WeightTool->GetTarget()
```

<a id="sym-670221"></a>

## UWeightToolTransferManager::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1203 · function

```
void UWeightToolTransferManager::OnPropertyModified(const USkinWeightsPaintToolProperties * WeightToolProperties,const FProperty * ModifiedProperty)
```

AST · строки 1203–1227

```
1205 Если (ModifiedProperty->GetName() == GET_MEMBER_NAME_STRING_CHECKED(USkinWeightsPaintToolProperties, SourceSkeletalMesh))
1207   Вызывает SetSourceMesh(WeightToolProperties->SourceSkeletalMesh.Get())
1210 Если (ModifiedProperty->GetName() == GET_MEMBER_NAME_STRING_CHECKED(USkinWeightsPaintToolProperties, SourceLOD))
1212   Если (SourcePreviewMesh)
1215     Вызывает SetSourceMesh(SourceSkeletalMesh)
1219 Если (ModifiedProperty->GetName() == GET_MEMBER_NAME_STRING_CHECKED(USkinWeightsPaintToolProperties, SourcePreviewOffset))
1221   Если (SourcePreviewMesh)
1223     Вызывает SourcePreviewMesh->SetTransform(WeightToolProperties->SourcePreviewOffset)
1224     Вызывает MeshSelector->SetTransform(WeightToolProperties->SourcePreviewOffset)
```

<a id="sym-670222"></a>

## UWeightToolTransferManager::ApplyTranferredWeightsAsTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1229 · function

```
void UWeightToolTransferManager::ApplyTranferredWeightsAsTransaction(const UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute * InTransferredSkinWeights,const TArray<int32> & InVertexSubset,const FDynamicMesh3 & InTargetMesh)
```

AST · строки 1229–1322

```
1234 Если (!WeightTool->ShouldProceedWithAllBonesUnlocked())
1236   Завершает вызов без значения
1239 Вызывает check(InTransferredSkinWeights)
1242 Объявляет — FMultiBoneWeightEdits WeightEdits;
1245 Объявляет — FSkinToolWeights& Weights = WeightTool->GetWeights();
1248 Объявляет — static constexpr float ZeroWeight = 0.f;
1249 Объявляет — const bool bUseSubset = !InVertexSubset.IsEmpty();
1251 Объявляет — const UWeightToolSelectionIsolator* Isolator = WeightTool->GetSelectionIsolator();
1252 Объявляет — const bool bIsMeshIsolated = Isolator->IsMeshIsolated();
1257 Объявляет — const FDynamicMesh3& TargetMesh = bIsMeshIsolated ? Isolator->GetPartialMesh() : InTargetMesh;
1259 Объявляет — int32 NumVertices = bUseSubset ? InVertexSubset.Num() : TargetMesh.MaxVertexID();
1260 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
1262   Объявляет — int32 VertexID = INDEX_NONE;
1263   Если (bUseSubset)
1265     Записывает в VertexID значение InVertexSubset[VertexIndex]
1267   Иначе
1267     Если (TargetMesh.IsVertex(VertexIndex))
1269       Записывает в VertexID значение VertexIndex
1272   Если (VertexID == INDEX_NONE)
1274     Переходит к следующей итерации — continue;
1278   Объявляет — const VertexWeights& VertexBoneWeights = Weights.PreChangeWeights[VertexID];
1279   Если (!VertexBoneWeights.IsEmpty())
1281     Перебор — for (const FVertexBoneWeight& BoneWeight : VertexBoneWeights)
1284       Объявляет — constexpr bool bPruneInfluence = true;
1285       Вызывает WeightEdits.MergeSingleEdit(BoneWeight.BoneID, VertexID, ZeroWeight, bPruneInfluence, Weights.PreChangeWeights)
1288   Иначе
1291     Объявляет — constexpr bool bPruneInfluence = false;
1292     Объявляет — constexpr BoneIndex RootBoneIndex = 0;
1293     Вызывает WeightEdits.MergeSingleEdit(RootBoneIndex, VertexID, ZeroWeight, bPruneInfluence, Weights.PreChangeWeights)
1297   Объявляет — const int32 FullVertexID = bIsMeshIsolated ? Isolator->PartialToFullMeshVertexIndex(VertexID) : VertexID;
1301   Объявляет — UE::AnimationCore::FBoneWeights TransferredBoneWeights;
1302   Вызывает InTransferredSkinWeights->GetValue(FullVertexID, TransferredBoneWeights)
1303   Перебор — for (const UE::AnimationCore::FBoneWeight& BoneWeight: TransferredBoneWeights)
1305     Объявляет — const int32 BoneIndex = BoneWeight.GetBoneIndex();
1306     Объявляет — const float NewWeight = BoneWeight.GetWeight();
1307     Объявляет — constexpr bool bPruneInfluence = false;
1308     Вызывает WeightEdits.MergeSingleEdit(BoneIndex, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
1313 Объявляет — const FText TransactionLabel = LOCTEXT("TransferWeightsChange", "Transfer skin weights.");
1314 Вызывает WeightTool->ApplyWeightEditsAsTransaction(WeightEdits, TransactionLabel)
1317 Вызывает Weights.Deformer.SetAllVerticesToBeUpdated()
1320 Объявляет — const FText NotificationText = LOCTEXT("WeightsTransferred", "Skin weights transferred.");
1321 Вызывает ShowEditorMessage(ELogVerbosity::Log, NotificationText)
```

<a id="sym-670223"></a>

## USkinWeightsPaintToolProperties::GetDesiredSkinWeightProfileForTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1324 · function

```
FName USkinWeightsPaintToolProperties::GetDesiredSkinWeightProfileForTool() const
```

AST · строки 1324–1327

```
1326 Возвращает bShowNewProfileName ? NewProfilePlaceHolderName() : SkinWeightProfileOption
```

<a id="sym-670224"></a>

## USkinWeightsPaintToolProperties::GetBrushConfig

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1329 · function

```
FSkinWeightBrushConfig & USkinWeightsPaintToolProperties::GetBrushConfig()
```

Границы Ctags · строки 1329–1332

```
1331 Возвращает *BrushConfigs[BrushMode]
```

<a id="sym-670225"></a>

## FMultiBoneWeightEdits::MergeSingleEdit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1334 · function

```
void FMultiBoneWeightEdits::MergeSingleEdit(const int32 BoneIndex,const int32 VertexID,const float NewWeight,bool bPruneInfluence,const TArray<VertexWeights> & InPreChangeWeights)
```

AST · строки 1334–1398

```
1341 Если (!ensure(BoneIndex!=INDEX_NONE))
1343   Завершает вызов без значения
1346 Если (bPruneInfluence)
1349   Если (!ensure(FMath::IsNearlyEqual(NewWeight, 0.f)))
1351     Завершает вызов без значения
1356 Объявляет — float OldWeight = 0.f;
1357 Объявляет — bool bWasAlreadyAnInfluence = false;
1358 Объявляет — const VertexWeights& VertexWeights = InPreChangeWeights[VertexID];
1359 Перебор — for (const FVertexBoneWeight& BoneWeight : VertexWeights)
1361   Если (BoneWeight.BoneID == BoneIndex)
1363     Записывает в OldWeight значение BoneWeight.Weight
1364     Записывает в bWasAlreadyAnInfluence значение true
1365     Выходит из ближайшего цикла или switch — break;
1373 Объявляет — FSingleBoneWeightEdits& BoneWeightEdit = PerBoneWeightEdits.FindOrAdd(BoneIndex);
1374 Записывает в BoneWeightEdit.BoneIndex значение BoneIndex
1375 Если (!bPruneInfluence)
1377   Вызывает BoneWeightEdit.NewWeights.Add(VertexID, NewWeight)
1378   Вызывает BoneWeightEdit.OldWeights.FindOrAdd(VertexID, OldWeight)
1382 Если (bPruneInfluence && bWasAlreadyAnInfluence)
1385   Вызывает BoneWeightEdit.VerticesRemovedFrom.AddUnique(VertexID)
1387   Вызывает BoneWeightEdit.VerticesAddedTo.Remove(VertexID)
1391 Если (!bPruneInfluence && !bWasAlreadyAnInfluence)
1394   Вызывает BoneWeightEdit.VerticesAddedTo.AddUnique(VertexID)
1396   Вызывает BoneWeightEdit.VerticesRemovedFrom.Remove(VertexID)
```

<a id="sym-670226"></a>

## FMultiBoneWeightEdits::MergeEdits

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1400 · function

```
void FMultiBoneWeightEdits::MergeEdits(const FSingleBoneWeightEdits & BoneWeightEdits)
```

AST · строки 1400–1415

```
1402 Вызывает ensure(BoneWeightEdits.BoneIndex!=INDEX_NONE)
1405 Объявляет — const int32 BoneIndex = BoneWeightEdits.BoneIndex;
1406 Вызывает PerBoneWeightEdits.FindOrAdd(BoneIndex)
1407 Записывает в PerBoneWeightEdits[BoneIndex].BoneIndex значение BoneIndex
1409 Перебор — for (const TTuple<int32, float>& NewWeight : BoneWeightEdits.NewWeights)
1411   Объявляет — int32 VertexIndex = NewWeight.Key;
1412   Вызывает PerBoneWeightEdits[BoneIndex].NewWeights.Add(VertexIndex, NewWeight.Value)
1413   Вызывает PerBoneWeightEdits[BoneIndex].OldWeights.FindOrAdd(VertexIndex, BoneWeightEdits.OldWeights[VertexIndex])
```

<a id="sym-670227"></a>

## FSkinToolDeformer::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1417 · function

```
void FSkinToolDeformer::Initialize(const FReferenceSkeleton & InRefSkeleton,const TArray<FTransform> & PoseComponentSpace,const FDynamicMesh3 & InMesh)
```

AST · строки 1417–1463

```
1420 Записывает в RefSkeleton значение InRefSkeleton
1421 Объявляет — const TArray<FTransform> &LocalSpaceBoneTransforms = RefSkeleton.GetRefBonePose();
1422 Объявляет — const int32 NumBones = LocalSpaceBoneTransforms.Num();
1423 Вызывает InvCSRefPoseTransforms.SetNumUninitialized(NumBones)
1424 Цикл — for (int32 BoneIndex=0; BoneIndex<NumBones; ++BoneIndex)
1426   Объявляет — const int32 ParentBoneIndex = RefSkeleton.GetParentIndex(BoneIndex);
1427   Объявляет — const FTransform& LocalTransform = LocalSpaceBoneTransforms[BoneIndex];
1428   Если (ParentBoneIndex != INDEX_NONE)
1430     Записывает в InvCSRefPoseTransforms[BoneIndex] значение LocalTransform * InvCSRefPoseTransforms[ParentBoneIndex]
1432   Иначе
1434     Записывает в InvCSRefPoseTransforms[BoneIndex] значение LocalTransform
1438 Цикл — for (int32 BoneIndex=0; BoneIndex<NumBones; ++BoneIndex)
1441   Записывает в InvCSRefPoseTransforms[BoneIndex] значение InvCSRefPoseTransforms[BoneIndex].Inverse()
1444   Объявляет — FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
1445   Вызывает BoneNames.Add(BoneName)
1446   Вызывает BoneNameToIndexMap.Add(BoneName, BoneIndex)
1450 Записывает в Mesh значение &InMesh
1452 Вызывает RefPoseVertexPositions.SetNumUninitialized(Mesh->MaxVertexID())
1453 Перебор — for (int32 VertexIndex : Mesh->VertexIndicesItr())
1455   Записывает в RefPoseVertexPositions[VertexIndex] значение Mesh->GetVertex(VertexIndex)
1459 Вызывает SetAllVerticesToBeUpdated()
1462 Записывает в PreviousPoseComponentSpace значение PoseComponentSpace
```

<a id="sym-670228"></a>

## FSkinToolDeformer::SetAllVerticesToBeUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1465 · function

```
void FSkinToolDeformer::SetAllVerticesToBeUpdated()
```

AST · строки 1465–1472

```
1467 Вызывает VerticesWithModifiedWeights.Reset()
1468 Перебор — for (int32 VertID : Mesh->VertexIndicesItr())
1470   Вызывает VerticesWithModifiedWeights.Add(VertID)
```

<a id="sym-670229"></a>

## FSkinToolDeformer::SetToRefPose

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1474 · function

```
void FSkinToolDeformer::SetToRefPose(USkinWeightsPaintTool * Tool)
```

AST · строки 1474–1482

```
1477 Объявляет — const TArray<FTransform>& RefPoseLocalSpace = RefSkeleton.GetRefBonePose();
1479 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(RefSkeleton, RefPoseLocalSpace, RefPoseComponentSpace)
1481 Вызывает UpdateVertexDeformation(Tool, RefPoseComponentSpace)
```

<a id="sym-670230"></a>

## FSkinToolDeformer::UpdateVertexDeformation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1484 · function

```
void FSkinToolDeformer::UpdateVertexDeformation(USkinWeightsPaintTool * Tool,const TArray<FTransform> & PoseComponentSpace)
```

AST · строки 1484–1613

```
1488 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::UpdateDeformationTotal)
1491 Если (VerticesWithModifiedWeights.IsEmpty())
1493   Цикл — for (int32 BoneIndex=0; BoneIndex<PoseComponentSpace.Num(); ++BoneIndex)
1495     Если (!Tool->Weights.IsBoneWeighted[BoneIndex])
1497       Переходит к следующей итерации — continue;
1500     Объявляет — const FTransform& CurrentBoneTransform = PoseComponentSpace[BoneIndex];
1501     Объявляет — const FTransform& PrevBoneTransform = PreviousPoseComponentSpace[BoneIndex];
1502     Если (!CurrentBoneTransform.Equals(PrevBoneTransform))
1504       Вызывает SetAllVerticesToBeUpdated()
1505       Выходит из ближайшего цикла или switch — break;
1510 Если (VerticesWithModifiedWeights.IsEmpty())
1512   Завершает вызов без значения
1516 Объявляет — UPreviewMesh* PreviewMesh = Tool->PreviewMesh;
1517 Объявляет — const TArray<VertexWeights>& CurrentWeights = Tool->Weights.CurrentWeights;
1518 Вызывает PreviewMesh->DeferredEditMesh([this, &CurrentWeights, &PoseComponentSpace](FDynamicMesh3& InOutMesh) { TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::UpdateDeformation); const TArray<int32> VertexIndices = VerticesWithModifiedWeights.Array(); ParallelFor( VerticesWithModifiedWeights.Num(), [this, &VertexIndices, &InOutMesh, &PoseComponentSpace, &CurrentWeights](int32 Index) { const int32 VertexID = VertexIndices[Index]; FVector VertexNewPosition = FVector::ZeroVector; const VertexWeights& VertexPerBoneData = CurrentWeights[VertexID]; for (const FVertexBoneWeight& VertexData : VertexPerBoneData) { if (!ensure(VertexData.BoneID != INDEX_NONE)) { continue; } const FTransform& CurrentTransform = PoseComponentSpace[VertexData.BoneID]; VertexNewPosition += CurrentTransform.TransformPosition(VertexData.VertexInBoneSpace) * VertexData.Weight; } InOutMesh.SetVertex(VertexID, VertexNewPosition, false); }); }, false)
1541 Вызывает PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, EMeshRenderAttributeFlags::Positions, false)
1543 Если (Tool->MeshElementsDisplay)
1545   Вызывает Tool->MeshElementsDisplay->NotifyMeshChanged()
1549 Объявляет — const EWeightEditMode EditingMode = Tool->WeightToolProperties->EditingMode;
1552 Если (EditingMode == EWeightEditMode::Brush)
1556   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::UpdateVertexOctree)
1557   Вызывает Tool->VerticesOctree->RemoveVertices(VerticesWithModifiedWeights)
1558   Вызывает Tool->VerticesOctree->InsertVertices(VerticesWithModifiedWeights)
1563   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::UpdateTriangleOctree)
1566   Объявляет — TArray<int32>& AffectedTriangles = Tool->TrianglesToReinsert;
1568   Вызывает AffectedTriangles.Reset()
1571   Объявляет — const FDynamicMesh3* DynamicMesh = PreviewMesh->GetMesh();
1572   Перебор — for (const int32 TriangleID : DynamicMesh->TriangleIndicesItr())
1574     Объявляет — UE::Geometry::FIndex3i TriVerts = DynamicMesh->GetTriangle(TriangleID);
1575     Объявляет — bool bIsTriangleAffected = VerticesWithModifiedWeights.Contains(TriVerts[0]);
1576     Записывает в bIsTriangleAffected значение VerticesWithModifiedWeights.Contains(TriVerts[1]) ? true : bIsTriangleAffected
1577     Записывает в bIsTriangleAffected значение VerticesWithModifiedWeights.Contains(TriVerts[2]) ? true : bIsTriangleAffected
1578     Если (bIsTriangleAffected)
1580       Вызывает AffectedTriangles.Add(TriangleID)
1586   Вызывает Tool->TriangleOctreeFuture.Wait()
1591   Объявляет — UE::Geometry::FDynamicMeshOctree3& OctreeToUpdate = *Tool->TrianglesOctree;
1592   Записывает в Tool->TriangleOctreeFuture значение Async(SkinPaintToolAsyncExecTarget, [&OctreeToUpdate, &AffectedTriangles]() { TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::TriangleOctreeReinsert); OctreeToUpdate.ReinsertTriangles(AffectedTriangles); })
1601 Если (EditingMode == EWeightEditMode::Mesh)
1604   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::UpdateAABBTree)
1605   Вызывает Tool->MeshSelector->UpdateAfterMeshDeformation()
1609 Вызывает VerticesWithModifiedWeights.Reset()
1612 Записывает в PreviousPoseComponentSpace значение PoseComponentSpace
```

<a id="sym-670231"></a>

## FSkinToolDeformer::UpdateVertexDeformation::__anon352ad0f90902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1519 · function

```
FSkinToolDeformer::UpdateVertexDeformation::__anon352ad0f90902(FDynamicMesh3& InOutMesh)
```

Лямбда AST · строки 1519–1540

```
1518 Захват лямбды — [this, &CurrentWeights, &PoseComponentSpace]
1520 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::UpdateDeformation)
1521 Объявляет — const TArray<int32> VertexIndices = VerticesWithModifiedWeights.Array();
1523 Вызывает ParallelFor( VerticesWithModifiedWeights.Num(), [this, &VertexIndices, &InOutMesh, &PoseComponentSpace, &CurrentWeights](int32 Index) { const int32 VertexID = VertexIndices[Index]; FVector VertexNewPosition = FVector::ZeroVector; const VertexWeights& VertexPerBoneData = CurrentWeights[VertexID]; for (const FVertexBoneWeight& VertexData : VertexPerBoneData) { if (!ensure(VertexData.BoneID != INDEX_NONE)) { continue; } const FTransform& CurrentTransform = PoseComponentSpace[VertexData.BoneID]; VertexNewPosition += CurrentTransform.TransformPosition(VertexData.VertexInBoneSpace) * VertexData.Weight; } InOutMesh.SetVertex(VertexID, VertexNewPosition, false); })
```

<a id="sym-670232"></a>

## FSkinToolDeformer::UpdateVertexDeformation::__anon352ad0f90902::__anon352ad0f90a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1524 · function

```
FSkinToolDeformer::UpdateVertexDeformation::__anon352ad0f90902::__anon352ad0f90a02(int32 Index)
```

Лямбда AST · строки 1524–1539

```
1523 Захват лямбды — [this, &VertexIndices, &InOutMesh, &PoseComponentSpace, &CurrentWeights]
1525 Объявляет — const int32 VertexID = VertexIndices[Index];
1526 Объявляет — FVector VertexNewPosition = FVector::ZeroVector;
1527 Объявляет — const VertexWeights& VertexPerBoneData = CurrentWeights[VertexID];
1528 Перебор — for (const FVertexBoneWeight& VertexData : VertexPerBoneData)
1530   Если (!ensure(VertexData.BoneID != INDEX_NONE))
1532     Переходит к следующей итерации — continue;
1534   Объявляет — const FTransform& CurrentTransform = PoseComponentSpace[VertexData.BoneID];
1535   Обновляет VertexNewPosition операцией += с CurrentTransform.TransformPosition(VertexData.VertexInBoneSpace) * VertexData.Weight
1538 Вызывает InOutMesh.SetVertex(VertexID, VertexNewPosition, false)
```

<a id="sym-670233"></a>

## FSkinToolDeformer::UpdateVertexDeformation::__anon352ad0f90b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1593 · function

```
FSkinToolDeformer::UpdateVertexDeformation::__anon352ad0f90b02()
```

Лямбда AST · строки 1593–1596

```
1592 Захват лямбды — [&OctreeToUpdate, &AffectedTriangles]
1594 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::TriangleOctreeReinsert)
1595 Вызывает OctreeToUpdate.ReinsertTriangles(AffectedTriangles)
```

<a id="sym-670234"></a>

## FSkinToolDeformer::SetVertexNeedsUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1615 · function

```
void FSkinToolDeformer::SetVertexNeedsUpdated(int32 VertexIndex)
```

Передаёт управление VerticesWithModifiedWeights.Add с аргументами VertexIndex. Сам вызов записан как отдельная инструкция.

AST · строки 1615–1618

```
1617 Вызывает VerticesWithModifiedWeights.Add(VertexIndex)
```

<a id="sym-670235"></a>

## FSkinToolWeights::InitializeSkinWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1620 · function

```
void FSkinToolWeights::InitializeSkinWeights(USkinWeightsPaintTool * InTool,const FDynamicMesh3 & Mesh)
```

AST с фрагментами · строки 1620–1719

```
1625 Объявляет — static constexpr int32 RootBoneIndex = 0;
1626 Объявляет — static constexpr float FullWeight = 1.f;
1628 Записывает в Tool значение InTool
1629 Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(Tool->GetTarget());
1632 Вызывает Deformer.Initialize(SkeletonProvider->GetSkeleton(), Tool->GetComponentSpaceBoneTransforms(), Mesh)
1635 Объявляет — using namespace UE::Geometry;
1636 Объявляет — using namespace UE::AnimationCore;
1638 Объявляет — int32 MaxVertexIndex = Mesh.MaxVertexID();
1639 Объявляет — TMap<BoneIndex, float> NormalizedWeights;
1640 Вызывает CurrentWeights.SetNum(MaxVertexIndex)
1642 Если (FDynamicMeshVertexSkinWeightsAttribute* VertexSkinWeights = Mesh.Attributes()->GetSkinWeightsAttribute(Profile))
1644   Перебор — for (int32 VertexIndex : Mesh.VertexIndicesItr())
1648     Вызывает NormalizedWeights.Reset()
1649     Объявляет — int32 NumInfluences = 0;
1650     Объявляет — FBoneWeights BoneWeights;
1651     Вызывает VertexSkinWeights->GetValue(VertexIndex, BoneWeights)
1652     Перебор — for (const FBoneWeight BoneWeight : BoneWeights)
1654       Если (!ensure(NumInfluences < MAX_TOTAL_INFLUENCES))
1657         Выходит из ближайшего цикла или switch — break;
1659       Вызывает NormalizedWeights.Add(BoneWeight.GetBoneIndex(), BoneWeight.GetWeight())
1660       Операция — ++NumInfluences
1662     Вызывает USkinWeightsPaintTool::NormalizeWeightMap(NormalizedWeights)
1665     Если (NumInfluences == 0)
1667       Объявляет — const FVector& RefPoseVertexPosition = Deformer.RefPoseVertexPositions[VertexIndex];
1668       Объявляет — const FTransform& InvRefPoseTransform = Deformer.InvCSRefPoseTransforms[RootBoneIndex];
1669       Объявляет — const FVector& BoneLocalPositionInRefPose = InvRefPoseTransform.TransformPosition(RefPoseVertexPosition);
1670       Вызывает CurrentWeights[VertexIndex].Emplace(RootBoneIndex, BoneLocalPositionInRefPose, FullWeight)
1671       Переходит к следующей итерации — continue;
1675     Перебор — for (TTuple<BoneIndex, float>& SingleBoneWeight : NormalizedWeights)
1677       Объявляет — BoneIndex BoneIndex = SingleBoneWeight.Key;
1678       Объявляет — const float Weight = SingleBoneWeight.Value;
1679       Если (!ensure(Deformer.InvCSRefPoseTransforms.IsValidIndex(BoneIndex)))
1681         Вызывает UE_LOGF(LogMeshModelingToolsEditor, Warning, "InitializeSkinWeights: Invalid bone index provided (%d); falling back to 0 (root) as bone index.", BoneIndex)
1682         Записывает в BoneIndex значение 0
1684       Объявляет — const FVector& RefPoseVertexPosition = Deformer.RefPoseVertexPositions[VertexIndex];
1685       Объявляет — const FTransform& InvRefPoseTransform = Deformer.InvCSRefPoseTransforms[BoneIndex];
1686       Объявляет — const FVector& BoneLocalPositionInRefPose = InvRefPoseTransform.TransformPosition(RefPoseVertexPosition);
1687       Вызывает CurrentWeights[VertexIndex].Emplace(BoneIndex, BoneLocalPositionInRefPose, Weight)
1691 Иначе
1693   Вызывает UE_LOGF(LogMeshModelingToolsEditor, Warning, "FSkinToolWeights::InitializeSkinWeights : failed to find skin weights on the target mesh, all initial weights will be empty")
1697 Записывает в PreChangeWeights значение CurrentWeights
1700 Вызывает MaxFalloffPerVertexThisStroke.SetNumZeroed(MaxVertexIndex)
1704 Вызывает PerWeightEditScratchPad.SetNum(MaxVertexIndex)
1705 Вызывает PerWeightEditVertexChangeTracker.Init(MaxVertexIndex)
1708 Вызывает IsBoneWeighted.Init(false, Deformer.BoneNames.Num())
1709 Перебор — for (const VertexWeights& VertexData : CurrentWeights)
1711   Перебор — for (const FVertexBoneWeight& VertexBoneData : VertexData)
1713     Если (VertexBoneData.Weight > BoneWeightThreshold)
1715       Записывает в IsBoneWeighted[VertexBoneData.BoneID] значение true
```

<a id="sym-670236"></a>

## FSkinToolWeights::IsInitialized

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1721 · function

```
bool FSkinToolWeights::IsInitialized() const
```

Возвращает результат Tool.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1721–1724

```
1723 Возвращает Tool.IsValid()
```

<a id="sym-670237"></a>

## FSkinToolWeights::CreateWeightEditForVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1726 · function

```
void FSkinToolWeights::CreateWeightEditForVertex(const int32 BoneToHoldIndex,const int32 VertexID,float NewWeightValue,FMultiBoneWeightEdits & WeightEdits)
```

AST · строки 1726–1886

```
1732 Объявляет — const TSet<int32>& LockedBoneIndices = Tool->GetFinalLockedBoneIndices();
1734 Объявляет — constexpr bool bPruneInfluence = false;
1736 Если (LockedBoneIndices.Contains(BoneToHoldIndex))
1738   Завершает вызов без значения
1743 Объявляет — TArray<int32> RecordedBonesOnVertex;
1744 Объявляет — TArray<float> ValuesToNormalize;
1745 Объявляет — float Total = 0.0f;
1746 Объявляет — float TotalLockedWeights = 0.0f;
1747 Объявляет — const VertexWeights& VertexData = PreChangeWeights[VertexID];
1748 Перебор — for (const FVertexBoneWeight& VertexBoneData : VertexData)
1750   Если (VertexBoneData.BoneID == BoneToHoldIndex)
1752     Переходит к следующей итерации — continue;
1755   Если (!ensure(VertexBoneData.BoneID != INDEX_NONE))
1757     Переходит к следующей итерации — continue;
1760   Если (!LockedBoneIndices.Contains(VertexBoneData.BoneID))
1762     Вызывает RecordedBonesOnVertex.Add(VertexBoneData.BoneID)
1763     Вызывает ValuesToNormalize.Add(VertexBoneData.Weight)
1764     Обновляет Total операцией += с VertexBoneData.Weight
1766   Иначе
1768     Обновляет TotalLockedWeights операцией += с VertexBoneData.Weight
1772 Объявляет — float MaxNewWeight = 1.f - TotalLockedWeights;
1774 Записывает в NewWeightValue значение FMath::Clamp(NewWeightValue, 0.0f, MaxNewWeight)
1777 Если (FMath::IsNearlyEqual(NewWeightValue, MaxNewWeight))
1780   Объявляет — const float FullWeight = MaxNewWeight;
1781   Вызывает WeightEdits.MergeSingleEdit(BoneToHoldIndex, VertexID, FullWeight, bPruneInfluence, PreChangeWeights)
1784   Цикл — for (int32 i=0; i<ValuesToNormalize.Num(); ++i)
1786     Объявляет — const int32 BoneIndex = RecordedBonesOnVertex[i];
1787     Объявляет — constexpr float NewWeight = 0.f;
1788     Вызывает WeightEdits.MergeSingleEdit(BoneIndex, VertexID, NewWeight, bPruneInfluence, PreChangeWeights)
1791   Завершает вызов без значения
1802 Объявляет — const bool bVertexHasNoOtherWeightedInfluences = Total <= MinimumWeightThreshold;
1803 Если (bVertexHasNoOtherWeightedInfluences)
1807   Если (!RecordedBonesOnVertex.IsEmpty())
1815     Объявляет — const float WeightToDistribute = (MaxNewWeight - NewWeightValue) / RecordedBonesOnVertex.Num();
1816     Цикл — for (int32 i=0; i<ValuesToNormalize.Num(); ++i)
1818       Объявляет — const int32 BoneIndex = RecordedBonesOnVertex[i];
1819       Объявляет — const float NewWeight = WeightToDistribute;
1820       Вызывает WeightEdits.MergeSingleEdit(BoneIndex, VertexID, NewWeight, bPruneInfluence, PreChangeWeights)
1824     Вызывает WeightEdits.MergeSingleEdit(BoneToHoldIndex, VertexID, NewWeightValue, bPruneInfluence, PreChangeWeights)
1826   Иначе
1834     Объявляет — const int32 ParentBoneIndex = GetParentBoneToWeightTo(BoneToHoldIndex);
1835     Если (ParentBoneIndex == BoneToHoldIndex || Tool->GetFinalLockedBoneIndices().Contains(ParentBoneIndex))
1841       Объявляет — const float FullWeight = MaxNewWeight;
1842       Вызывает WeightEdits.MergeSingleEdit(BoneToHoldIndex, VertexID, FullWeight, bPruneInfluence, PreChangeWeights)
1844     Иначе
1847       Объявляет — const float NewParentWeight = MaxNewWeight - NewWeightValue;
1848       Вызывает WeightEdits.MergeSingleEdit(ParentBoneIndex, VertexID, NewParentWeight, bPruneInfluence, PreChangeWeights)
1850       Вызывает WeightEdits.MergeSingleEdit(BoneToHoldIndex, VertexID, NewWeightValue, bPruneInfluence, PreChangeWeights)
1854   Завершает вызов без значения
1861 Объявляет — const float AvailableTotal = MaxNewWeight - NewWeightValue;
1864 Цикл — for (int32 i=0; i<ValuesToNormalize.Num(); ++i)
1866   Объявляет — float NormalizedValue = 0.f;
1867   Если (AvailableTotal > MinimumWeightThreshold)
1869     Если (Total > KINDA_SMALL_NUMBER)
1871       Записывает в NormalizedValue значение (ValuesToNormalize[i] / Total) * AvailableTotal
1873     Иначе
1875       Записывает в NormalizedValue значение AvailableTotal / ValuesToNormalize.Num()
1878   Объявляет — const int32 BoneIndex = RecordedBonesOnVertex[i];
1879   Объявляет — const float NewWeight = NormalizedValue;
1880   Вызывает WeightEdits.MergeSingleEdit(BoneIndex, VertexID, NewWeight, bPruneInfluence, PreChangeWeights)
1884 Вызывает WeightEdits.MergeSingleEdit(BoneToHoldIndex, VertexID, NewWeightValue, bPruneInfluence, PreChangeWeights)
```

<a id="sym-670238"></a>

## FSkinToolWeights::ApplyCurrentWeightsToMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1888 · function

```
void FSkinToolWeights::ApplyCurrentWeightsToMesh(FDynamicMesh3 & Mesh,TFunction<int32 (int32)> WeightsIndexToMeshIndex)
```

AST · строки 1888–1934

```
1890 Если (!IsInitialized())
1892   Завершает вызов без значения
1895 Объявляет — using namespace UE::Geometry;
1896 Объявляет — FDynamicMeshVertexSkinWeightsAttribute* VertexWeightAttrs = Mesh.Attributes()->GetSkinWeightsAttribute(Profile);
1898 Объявляет — UE::AnimationCore::FBoneWeightsSettings Settings;
1899 Вызывает Settings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::None)
1901 Объявляет — TArray<UE::AnimationCore::FBoneWeight> BoneWeightsToApply;
1902 Вызывает BoneWeightsToApply.Reserve(UE::AnimationCore::MaxInlineBoneWeightCount)
1904 Если (!WeightsIndexToMeshIndex)
1906   Если (!ensure(CurrentWeights.Num() == Mesh.MaxVertexID()))
1909     Завершает вызов без значения
1913 Цикл — for (int32 WeightsIndex = 0; WeightsIndex < CurrentWeights.Num(); WeightsIndex++)
1915   Вызывает BoneWeightsToApply.Reset()
1917   Объявляет — const VertexWeights& VertexWeights = CurrentWeights[WeightsIndex];
1918   Перебор — for (const FVertexBoneWeight& SingleBoneWeight : VertexWeights)
1920     Если (!ensure(SingleBoneWeight.BoneID != INDEX_NONE))
1922       Переходит к следующей итерации — continue;
1924     Вызывает BoneWeightsToApply.Add(UE::AnimationCore::FBoneWeight(SingleBoneWeight.BoneID, SingleBoneWeight.Weight))
1927   Объявляет — int32 VertexIndex = WeightsIndex;
1928   Если (WeightsIndexToMeshIndex)
1930     Записывает в VertexIndex значение WeightsIndexToMeshIndex(WeightsIndex)
1932   Вызывает VertexWeightAttrs->SetValue(VertexIndex, UE::AnimationCore::FBoneWeights::Create(BoneWeightsToApply, Settings))
```

<a id="sym-670239"></a>

## FSkinToolWeights::GetWeightOfBoneOnVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1936 · function

```
float FSkinToolWeights::GetWeightOfBoneOnVertex(const int32 BoneIndex,const int32 VertexID,const TArray<VertexWeights> & InVertexWeights)
```

AST · строки 1936–1951

```
1941 Объявляет — const VertexWeights& VertexWeights = InVertexWeights[VertexID];
1942 Перебор — for (const FVertexBoneWeight& BoneWeight : VertexWeights)
1944   Если (BoneWeight.BoneID == BoneIndex)
1946     Возвращает BoneWeight.Weight
1950 Возвращает 0.f
```

<a id="sym-670240"></a>

## FSkinToolWeights::RemoveInfluenceFromVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1953 · function

```
void FSkinToolWeights::RemoveInfluenceFromVertex(const VertexIndex InVertexID,const BoneIndex InBoneID,TArray<VertexWeights> & InOutVertexWeights)
```

AST · строки 1953–1978

```
1959 Если (!ensure(InOutVertexWeights.IsValidIndex(InVertexID)))
1961   Завершает вызов без значения
1964 Объявляет — VertexWeights& SingleVertexWeights = InOutVertexWeights[InVertexID];
1965 Объявляет — const int32 IndexOfBoneInVertex = SingleVertexWeights.IndexOfByPredicate([&InBoneID](const FVertexBoneWeight& CurrentVertexWeight) { return CurrentVertexWeight.BoneID == InBoneID; });
1972 Если (!ensure(IndexOfBoneInVertex != INDEX_NONE))
1974   Завершает вызов без значения
1977 Вызывает SingleVertexWeights.RemoveAt(IndexOfBoneInVertex)
```

<a id="sym-670241"></a>

## FSkinToolWeights::RemoveInfluenceFromVertex::__anon352ad0f90c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1966 · function

```
FSkinToolWeights::RemoveInfluenceFromVertex::__anon352ad0f90c02(const FVertexBoneWeight& CurrentVertexWeight)
```

Лямбда AST · строки 1966–1968

```
1965 Захват лямбды — [&InBoneID]
1967 Возвращает CurrentVertexWeight.BoneID == InBoneID
```

<a id="sym-670242"></a>

## FSkinToolWeights::SyncWeightBuffers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1980 · function

```
void FSkinToolWeights::SyncWeightBuffers()
```

AST · строки 1980–1988

```
1982 Записывает в PreChangeWeights значение CurrentWeights
1984 Цикл — for (int32 i=0; i<MaxFalloffPerVertexThisStroke.Num(); ++i)
1986   Записывает в MaxFalloffPerVertexThisStroke[i] значение 0.f
```

<a id="sym-670243"></a>

## FSkinToolWeights::SetCurrentFalloffAndGetMaxFalloffThisStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 1990 · function

```
float FSkinToolWeights::SetCurrentFalloffAndGetMaxFalloffThisStroke(int32 VertexID,float CurrentStrength)
```

AST · строки 1990–1998

```
1992 Объявляет — float& MaxFalloffThisStroke = MaxFalloffPerVertexThisStroke[VertexID];
1993 Если (MaxFalloffThisStroke < CurrentStrength)
1995   Записывает в MaxFalloffThisStroke значение CurrentStrength
1997 Возвращает MaxFalloffThisStroke
```

<a id="sym-670244"></a>

## FSkinToolWeights::ApplyEditsToCurrentWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2000 · function

```
void FSkinToolWeights::ApplyEditsToCurrentWeights(const FMultiBoneWeightEdits & Edits,FVertexChangeTracker & InOutVertexChangeTracker)
```

AST · строки 2000–2144

```
2003 Перебор — for (const TTuple<BoneIndex, FSingleBoneWeightEdits>& BoneWeightEdits : Edits.PerBoneWeightEdits)
2005   Объявляет — BoneIndex InfluenceToRemove = BoneWeightEdits.Key;
2006   Перебор — for (const VertexIndex VertexID : BoneWeightEdits.Value.VerticesRemovedFrom)
2008     Вызывает RemoveInfluenceFromVertex(VertexID, InfluenceToRemove, CurrentWeights)
2013 Перебор — for (const TTuple<BoneIndex, FSingleBoneWeightEdits>& BoneEdits : Edits.PerBoneWeightEdits)
2015   Объявляет — const FSingleBoneWeightEdits& WeightEdits = BoneEdits.Value;
2016   Объявляет — const int32 EditedBoneIndex = WeightEdits.BoneIndex;
2017   Вызывает check(EditedBoneIndex != INDEX_NONE)
2019   Перебор — for (const TTuple<int32, float>& NewWeight : WeightEdits.NewWeights)
2021     Объявляет — const int32 VertexID = NewWeight.Key;
2022     Объявляет — const float Weight = NewWeight.Value;
2024     Объявляет — UnlimitedVertexWeights& VertexWeights = PerWeightEditScratchPad[VertexID];
2025     Если (PerWeightEditVertexChangeTracker.Mark(VertexID))
2029       Вызывает VertexWeights.Reserve(CurrentWeights[VertexID].Num())
2030       Перебор — for (const FVertexBoneWeight& BW : CurrentWeights[VertexID])
2032         Вызывает VertexWeights.Emplace(BW.BoneID, BW.Weight)
2036     Объявляет — bool bFoundExisting = false;
2037     Перебор — for (BoneWeight& Pair : VertexWeights)
2039       Если (Pair.Key == EditedBoneIndex)
2041         Записывает в Pair.Value значение Weight
2042         Записывает в bFoundExisting значение true
2043         Выходит из ближайшего цикла или switch — break;
2046     Если (!bFoundExisting)
2048       Вызывает VertexWeights.Emplace(EditedBoneIndex, Weight)
2054 Объявляет — constexpr float NormalizationTolerance = 1.e-4f;
2055 Перебор — for (const int32 VertexID : PerWeightEditVertexChangeTracker.Vertices)
2057   Объявляет — UnlimitedVertexWeights& VertexWeights = PerWeightEditScratchPad[VertexID];
2059   Объявляет — const bool bWasTruncated = VertexWeights.Num() > UE::AnimationCore::MaxInlineBoneWeightCount;
2060   Если (bWasTruncated)
2064     Вызывает VertexWeights.Sort([](const BoneWeight& A, const BoneWeight& B) { return A.Value > B.Value; })
2068     Вызывает VertexWeights.SetNum(UE::AnimationCore::MaxInlineBoneWeightCount, EAllowShrinking::No)
2076   Объявляет — float Total = 0.f;
2077   Перебор — for (const BoneWeight& Pair : VertexWeights)
2079     Обновляет Total операцией += с Pair.Value
2082   Объявляет — auto Renormalize = [&VertexWeights, Total]() { if (Total > KINDA_SMALL_NUMBER) { for (BoneWeight& Pair : VertexWeights) { Pair.Value /= Total; } } };
2093   Если (bWasTruncated)
2096     Вызывает Renormalize()
2098   Иначе
2098     Если (!ensure(FMath::IsNearlyEqual(Total, 1.0f, NormalizationTolerance)))
2102       Вызывает Renormalize()
2106   Объявляет — SkinPaintTool::VertexWeights& Dest = CurrentWeights[VertexID];
2107   Цикл — for (int32 i = Dest.Num() - 1; i >= 0; --i)
2109     Объявляет — const BoneIndex Bone = Dest[i].BoneID;
2110     Объявляет — const bool bStillPresent = VertexWeights.ContainsByPredicate( [Bone](const BoneWeight& Pair) { return Pair.Key == Bone; });
2112     Если (!bStillPresent)
2114       Вызывает Dest.RemoveAt(i)
2117   Перебор — for (const BoneWeight& Pair : VertexWeights)
2119     Объявляет — const int32 ExistingIdx = Dest.IndexOfByPredicate( [&Pair](const FVertexBoneWeight& BW) { return BW.BoneID == Pair.Key; });
2121     Если (ExistingIdx != INDEX_NONE)
2123       Записывает в Dest[ExistingIdx].Weight значение Pair.Value
2125     Иначе
2127       Объявляет — const FVector PosLocalToBone = Deformer.InvCSRefPoseTransforms[Pair.Key].TransformPosition( Deformer.RefPoseVertexPositions[VertexID]);
2129       Вызывает Dest.Emplace(Pair.Key, PosLocalToBone, Pair.Value)
2132   Вызывает Deformer.SetVertexNeedsUpdated(VertexID)
2134   Вызывает VertexWeights.Reset()
2135   Вызывает InOutVertexChangeTracker.Mark(VertexID)
2138 Вызывает PerWeightEditVertexChangeTracker.Clear()
2140 Перебор — for (const TTuple<BoneIndex, FSingleBoneWeightEdits>& BoneWeightEdits : Edits.PerBoneWeightEdits)
2142   Вызывает UpdateIsBoneWeighted(BoneWeightEdits.Key)
```

<a id="sym-670245"></a>

## FSkinToolWeights::ApplyEditsToCurrentWeights::__anon352ad0f90d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2065 · function

```
FSkinToolWeights::ApplyEditsToCurrentWeights::__anon352ad0f90d02(const BoneWeight& A, const BoneWeight& B)
```

Лямбда AST · строки 2065–2067

```
2064 Захват лямбды — []
2066 Возвращает A.Value > B.Value
```

<a id="sym-670246"></a>

## FSkinToolWeights::ApplyEditsToCurrentWeights::__anon352ad0f90e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2083 · function

```
FSkinToolWeights::ApplyEditsToCurrentWeights::__anon352ad0f90e02()
```

Лямбда AST · строки 2083–2091

```
2082 Захват лямбды — [&VertexWeights, Total]
2084 Если (Total > KINDA_SMALL_NUMBER)
2086   Перебор — for (BoneWeight& Pair : VertexWeights)
2088     Обновляет Pair.Value операцией /= с Total
```

<a id="sym-670247"></a>

## FSkinToolWeights::ApplyEditsToCurrentWeights::__anon352ad0f90f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2111 · function

```
FSkinToolWeights::ApplyEditsToCurrentWeights::__anon352ad0f90f02(const BoneWeight& Pair)
```

Лямбда AST · строки 2111–2111

```
2111 Захват лямбды — [Bone]
2111 Возвращает Pair.Key == Bone
```

<a id="sym-670248"></a>

## FSkinToolWeights::ApplyEditsToCurrentWeights::__anon352ad0f91002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2120 · function

```
FSkinToolWeights::ApplyEditsToCurrentWeights::__anon352ad0f91002(const FVertexBoneWeight& BW)
```

Лямбда AST · строки 2120–2120

```
2120 Захват лямбды — [&Pair]
2120 Возвращает BW.BoneID == Pair.Key
```

<a id="sym-670249"></a>

## FSkinToolWeights::UpdateIsBoneWeighted

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2146 · function

```
void FSkinToolWeights::UpdateIsBoneWeighted(BoneIndex BoneToUpdate)
```

AST · строки 2146–2164

```
2148 Записывает в IsBoneWeighted[BoneToUpdate] значение false
2149 Перебор — for (const VertexWeights& VertexData : CurrentWeights)
2151   Перебор — for (const FVertexBoneWeight& VertexBoneData : VertexData)
2153     Если (VertexBoneData.BoneID == BoneToUpdate && VertexBoneData.Weight > UE::AnimationCore::BoneWeightThreshold)
2155       Записывает в IsBoneWeighted[BoneToUpdate] значение true
2156       Выходит из ближайшего цикла или switch — break;
2159   Если (IsBoneWeighted[BoneToUpdate])
2161     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-670250"></a>

## FSkinToolWeights::GetParentBoneToWeightTo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2166 · function

```
BoneIndex FSkinToolWeights::GetParentBoneToWeightTo(BoneIndex ChildBone)
```

AST · строки 2166–2186

```
2168 Объявляет — int32 ParentBoneIndex = Deformer.RefSkeleton.GetParentIndex(ChildBone);
2171 Если (ParentBoneIndex == INDEX_NONE)
2173   Записывает в ParentBoneIndex значение 0
2177   Объявляет — TArray<int32> RootsChildren;
2178   Вызывает Deformer.RefSkeleton.GetDirectChildBones(0, RootsChildren)
2179   Если (!RootsChildren.IsEmpty())
2181     Записывает в ParentBoneIndex значение RootsChildren[0]
2185 Возвращает ParentBoneIndex
```

<a id="sym-670251"></a>

## FMeshSkinWeightsChange::RestoreVertexFromSnapshot

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2188 · function

```
void FMeshSkinWeightsChange::RestoreVertexFromSnapshot(USkinWeightsPaintTool * Tool,const int32 VertexID,const VertexWeights & Snapshot)
```

AST · строки 2188–2198

```
2193 Объявляет — FSkinToolWeights& Weights = Tool->Weights;
2194 Записывает в Weights.CurrentWeights[VertexID] значение Snapshot
2195 Записывает в Weights.PreChangeWeights[VertexID] значение Snapshot
2196 Вызывает Weights.Deformer.SetVertexNeedsUpdated(VertexID)
2197 Вызывает Tool->PerColorUpdateVertexChangeTracker.Mark(VertexID)
```

<a id="sym-670252"></a>

## FMeshSkinWeightsChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2200 · function

```
void FMeshSkinWeightsChange::Apply(UObject * Object)
```

AST · строки 2200–2218

```
2202 Объявляет — USkinWeightsPaintTool* Tool = CastChecked<USkinWeightsPaintTool>(Object);
2203 Вызывает Tool->ExternalUpdateSkinWeightLayer(SkinWeightProfile)
2205 Объявляет — const TArray<int32>& ChangedVertices = PerTransactionVertexChangeTracker.Vertices;
2206 Вызывает check(ChangedVertices.Num() == AfterStates.Num())
2207 Цикл — for (int32 i = 0; i < ChangedVertices.Num(); ++i)
2209   Вызывает RestoreVertexFromSnapshot(Tool, ChangedVertices[i], AfterStates[i])
2212 Перебор — for (const BoneIndex Bone : ChangedBones)
2214   Вызывает Tool->Weights.UpdateIsBoneWeighted(Bone)
2217 Вызывает Tool->OnWeightsChanged.Broadcast()
```

<a id="sym-670253"></a>

## FMeshSkinWeightsChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2220 · function

```
void FMeshSkinWeightsChange::Revert(UObject * Object)
```

AST · строки 2220–2238

```
2222 Объявляет — USkinWeightsPaintTool* Tool = CastChecked<USkinWeightsPaintTool>(Object);
2223 Вызывает Tool->ExternalUpdateSkinWeightLayer(SkinWeightProfile)
2225 Объявляет — const TArray<int32>& ChangedVertices = PerTransactionVertexChangeTracker.Vertices;
2226 Вызывает check(ChangedVertices.Num() == BeforeStates.Num())
2227 Цикл — for (int32 i = 0; i < ChangedVertices.Num(); ++i)
2229   Вызывает RestoreVertexFromSnapshot(Tool, ChangedVertices[i], BeforeStates[i])
2232 Перебор — for (const BoneIndex Bone : ChangedBones)
2234   Вызывает Tool->Weights.UpdateIsBoneWeighted(Bone)
2237 Вызывает Tool->OnWeightsChanged.Broadcast()
```

<a id="sym-670254"></a>

## FMeshSkinWeightsChange::StoreMultipleWeightEdits

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2240 · function

```
void FMeshSkinWeightsChange::StoreMultipleWeightEdits(const FMultiBoneWeightEdits & WeightEdits)
```

AST · строки 2240–2258

```
2242 Перебор — for (const TTuple<BoneIndex, FSingleBoneWeightEdits>& Pair : WeightEdits.PerBoneWeightEdits)
2244   Вызывает ChangedBones.Add(Pair.Key)
2245   Перебор — for (const TTuple<int32, float>& NewWeight : Pair.Value.NewWeights)
2247     Вызывает PerTransactionVertexChangeTracker.Mark(NewWeight.Key)
2249   Перебор — for (const int32 VertexID : Pair.Value.VerticesAddedTo)
2251     Вызывает PerTransactionVertexChangeTracker.Mark(VertexID)
2253   Перебор — for (const int32 VertexID : Pair.Value.VerticesRemovedFrom)
2255     Вызывает PerTransactionVertexChangeTracker.Mark(VertexID)
```

<a id="sym-670255"></a>

## FMeshSkinWeightsChange::Close

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2260 · function

```
void FMeshSkinWeightsChange::Close(USkinWeightsPaintTool * Tool)
```

AST · строки 2260–2274

```
2262 Объявляет — const FSkinToolWeights& Weights = Tool->Weights;
2263 Объявляет — const TArray<int32>& ChangedVertices = PerTransactionVertexChangeTracker.Vertices;
2264 Вызывает BeforeStates.Reset(ChangedVertices.Num())
2265 Вызывает AfterStates.Reset(ChangedVertices.Num())
2266 Перебор — for (const int32 VertexID : ChangedVertices)
2268   Вызывает BeforeStates.Add(Weights.PreChangeWeights[VertexID])
2269   Вызывает AfterStates.Add(Weights.CurrentWeights[VertexID])
2273 Вызывает PerTransactionVertexChangeTracker.Mask.Empty()
```

<a id="sym-670256"></a>

## FSkinWeightsPaintToolCommands::FSkinWeightsPaintToolCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2276 · function

```
FSkinWeightsPaintToolCommands::FSkinWeightsPaintToolCommands()
```

AST · строки 2276–2285

```
2277 Инициализирует — : TCommands<FSkinWeightsPaintToolCommands> ( TEXT("SkinWeightsPaintTool"), NSLOCTEXT("Contexts", "SkinWeightsPaintToolCommands", "Skin Weight Paint Tool Commands"), NAME_None, FAppStyle::GetAppStyleSetName() )
2284 Пустое тело функции.
```

<a id="sym-670257"></a>

## FSkinWeightsPaintToolCommands::RegisterCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2287 · function

```
void FSkinWeightsPaintToolCommands::RegisterCommands()
```

AST · строки 2287–2300

```
2289 Вызывает UI_COMMAND(IsolateSelectedBones, "Isolate Selected (Unlock)", "Isolate selected bones by locking all other bones, Skin weights for locked bones cannot be changed", EUserInterfaceActionType::Button, FInputChord())
2290 Вызывает UI_COMMAND(ToggleSelectedBonesLockState, "Toggle Selected Lock State", "Toggle the lock state for selected bones, Skin weights for locked bones cannot be changed", EUserInterfaceActionType::Button, FInputChord(EKeys::L))
2292 Вызывает UI_COMMAND(LockSelectedBones, "Lock Selected", "Lock selected bones, Skin weights for locked bones cannot be changed", EUserInterfaceActionType::Button, FInputChord())
2293 Вызывает UI_COMMAND(UnlockSelectedBones, "Unlock Selected", "Unlock selected bones, Skin weights for locked bones cannot be changed", EUserInterfaceActionType::Button, FInputChord())
2295 Вызывает UI_COMMAND(LockAllBones, "Lock All", "Lock all bones, Skin weights for locked bones cannot be changed", EUserInterfaceActionType::Button, FInputChord())
2296 Вызывает UI_COMMAND(UnlockAllBones, "Unlock All", "Unlock all bones, Skin weights for locked bones cannot be changed", EUserInterfaceActionType::Button, FInputChord())
2298 Вызывает UI_COMMAND(BypassLocks, "Bypass Locks", "Disable skin weight locking, existing locks are preserved but disabled", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::L))
```

<a id="sym-670258"></a>

## USkinWeightsPaintToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2306 · function

```
UMeshSurfacePointTool * USkinWeightsPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 2306–2311

```
2308 Объявляет — USkinWeightsPaintTool* Tool = NewObject<USkinWeightsPaintTool>(SceneState.ToolManager);
2309 Вызывает Tool->Init(SceneState)
2310 Возвращает Tool
```

<a id="sym-670259"></a>

## USkinWeightsPaintToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2313 · function

```
const FToolTargetTypeRequirements & USkinWeightsPaintToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 2313–2323

```
2315 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), USkeletonProvider::StaticClass(), });
2322 Возвращает TypeRequirements
```

<a id="sym-670260"></a>

## USkinWeightsPaintTool::Init

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2325 · function

```
void USkinWeightsPaintTool::Init(const FToolBuilderState & InSceneState)
```

AST · строки 2325–2331

```
2327 Объявляет — const UContextObjectStore* ContextObjectStore = InSceneState.ToolManager->GetContextObjectStore();
2328 Записывает в EditorContext значение ContextObjectStore->FindContext<USkeletalMeshEditorContextObjectBase>()
2329 Записывает в PersonaModeManagerContext значение ContextObjectStore->FindContext<UPersonaEditorModeManagerContext>()
2330 Записывает в TargetManager значение InSceneState.TargetManager
```

<a id="sym-670261"></a>

## USkinWeightsPaintTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2333 · function

```
void USkinWeightsPaintTool::Setup()
```

AST · строки 2333–2484

```
2335 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::Setup)
2337 Вызывает UDynamicMeshBrushTool::Setup()
2339 Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(Target);
2340 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletonProvider->GetSkeleton();
2342 Объявляет — IDynamicMeshProvider* DynamicMeshProvider = CastChecked<IDynamicMeshProvider>(Target);
2343 Записывает в EditedMesh значение DynamicMeshProvider->GetDynamicMesh()
2346 Записывает в WeightToolProperties значение NewObject<USkinWeightsPaintToolProperties>(this)
2350 Объявляет — FString AssetPath = TEXT("UnknownAsset");
2351 Если (const ISkeletalMeshBackedTarget* SkeletalMeshBackedTarget = Cast<ISkeletalMeshBackedTarget>(Target))
2353   Если (const USkeletalMesh* SkeletalMesh = SkeletalMeshBackedTarget->GetSkeletalMesh())
2355     Записывает в AssetPath значение SkeletalMesh->GetPathName()
2358 Записывает в WeightToolProperties->PropertySetCacheIdentifier значение MoveTemp(AssetPath)
2360 Вызывает WeightToolProperties->RestoreProperties(this, WeightToolProperties->PropertySetCacheIdentifier)
2361 Записывает в WeightToolProperties->WeightTool значение this
2362 Записывает в WeightToolProperties->bSpecifyRadius значение true
2364 Записывает в WeightToolProperties->SkinWeightProfileOption значение FSkeletalMeshAttributesShared::DefaultSkinWeightProfileName
2365 Объявляет — int32 WatcherIndex = WeightToolProperties->WatchProperty(WeightToolProperties->SkinWeightProfileOption, [this](FName) { OnActiveSkinWeightProfileChanged(); });
2366 Вызывает WeightToolProperties->SilentUpdateWatcherAtIndex(WatcherIndex)
2368 Записывает в WeightToolProperties->NewSkinWeightProfile значение GetValidNewProfileName(WeightToolProperties->NewSkinWeightProfile)
2369 Записывает в WatcherIndex значение WeightToolProperties->WatchProperty(WeightToolProperties->NewSkinWeightProfile, [this](FName) { OnNewSkinWeightProfileChanged(); })
2370 Вызывает WeightToolProperties->SilentUpdateWatcherAtIndex(WatcherIndex)
2372 Записывает в WeightToolProperties->SourceSkeletalMesh значение nullptr
2373 Записывает в WeightToolProperties->SourcePreviewOffset значение FTransform::Identity
2375 Записывает в ActiveSkinWeightProfileName значение WeightToolProperties->GetDesiredSkinWeightProfileForTool()
2378 Вызывает WeightToolProperties->LinearColorRamp.OnColorCurveChangedDelegate.AddUObject(this, &USkinWeightsPaintTool::OnLinearColorRampChanged)
2381 Вызывает ReplaceToolPropertySource(BrushProperties, WeightToolProperties)
2382 Записывает в BrushProperties значение WeightToolProperties
2384 Записывает в BrushStampIndicator->bScaleNormalByStrength значение true
2385 Записывает в BrushStampIndicator->SecondaryLineThickness значение 1.0f
2386 Записывает в BrushStampIndicator->SecondaryLineColor значение FLinearColor::Yellow
2387 Вызывает RecalculateBrushRadius()
2390 Записывает в PendingCurrentBone значение CurrentBone = RefSkeleton.IsValidIndex(0)? RefSkeleton.GetBoneName(0) : NAME_None
2393 Вызывает SkeletalMeshToolsHelper::SetupPreviewTangentMode(Cast<UDynamicMeshComponent>(PreviewMesh->GetRootComponent()))
2394 Вызывает PreviewMesh->SetShadowsEnabled(false)
2397 Записывает в TransferManager значение NewObject<UWeightToolTransferManager>()
2398 Вызывает TransferManager->InitialSetup(this, GetViewportClient())
2401 Записывает в SelectionIsolator значение NewObject<UWeightToolSelectionIsolator>()
2402 Вызывает SelectionIsolator->InitialSetup(this)
2405 Записывает в MeshSelector значение NewObject<UToolMeshSelector>(this)
2406 Объявляет — auto OnSelectionChangedLambda = [this](){OnSelectionChanged.Broadcast();};
2407 Вызывает MeshSelector->InitialSetup(TargetWorld.Get(), this, OnSelectionChangedLambda)
2409 Записывает в SkeletonReader значение NewObject<USkeletonModifier>()
2410 Вызывает SkeletonReader->SetReferenceSkeleton(RefSkeleton)
2411 Вызывает SkeletonReader->SetReadOnly(true)
2416 Записывает в MeshElementsDisplay значение NewObject<UMeshElementsVisualizer>(this)
2417 Вызывает MeshElementsDisplay->CreateInWorld(TargetWorld.Get(), PreviewMesh->GetTransform())
2418 Если (ensure(MeshElementsDisplay->Settings))
2422   Вызывает MeshElementsDisplay->Settings->ShowAllElements(false)
2423   Записывает в MeshElementsDisplay->Settings->bShowGroupBoundaries значение true
2425   Записывает в MeshElementsDisplay->Settings->bVisible значение WeightToolProperties->bShowGroupBoundaries
2426   Записывает в MeshElementsDisplay->Settings->GroupBoundaryColor значение WeightToolProperties->GroupBoundaryColor
2427   Записывает в MeshElementsDisplay->Settings->ThicknessScale значение WeightToolProperties->GroupBoundaryThickness
2429 Вызывает MeshElementsDisplay->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { if (PreviewMesh) { PreviewMesh->ProcessMesh(ProcessFunc); } })
2437 Объявляет — const TArray<int32>& DefaultIsolationTriangles = GetDefaultIsolationTriangles();
2438 Если (!DefaultIsolationTriangles.IsEmpty())
2441   Вызывает SelectionIsolator->SetTrianglesToIsolate(DefaultIsolationTriangles)
2442   Вызывает SelectionIsolator->UpdateIsolatedSelection()
2444 Иначе
2446   Вызывает UpdateCurrentlyEditedMesh(EditedMesh)
2452 Вызывает LockedBoneIndices.Reset()
2453 Перебор — for (const FName& BoneName : WeightToolProperties->LockedBoneNames)
2455   Объявляет — const BoneIndex Index = GetBoneIndexFromName(BoneName);
2456   Если (Index != INDEX_NONE)
2458     Вызывает LockedBoneIndices.Add(Index)
2463 Если (EditorContext.IsValid())
2465   Вызывает EditorContext->BindTo(this)
2469 Вызывает ToggleEditingMode()
2472 Объявляет — FPreviewProfileController PreviewProfileController;
2473 Записывает в PreviewProfileToRestore значение PreviewProfileController.GetActiveProfile()
2474 Вызывает PreviewProfileController.SetActiveProfile(UDefaultEditorProfiles::EditingProfileName.ToString())
2477 Вызывает SetFocusInViewport()
2481 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartSkinWeightsPaint", "Paint per-bone skin weights. [ and ] change brush size, Ctrl to Erase/Subtract, Shift to Smooth"), EToolMessageLevel::UserNotification)
```

<a id="sym-670262"></a>

## USkinWeightsPaintTool::Setup::__anon352ad0f91102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2365 · function

```
USkinWeightsPaintTool::Setup::__anon352ad0f91102(FName)
```

Лямбда AST · строки 2365–2365

```
2365 Захват лямбды — [this]
2365 Вызывает OnActiveSkinWeightProfileChanged()
```

<a id="sym-670263"></a>

## USkinWeightsPaintTool::Setup::__anon352ad0f91202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2369 · function

```
USkinWeightsPaintTool::Setup::__anon352ad0f91202(FName)
```

Лямбда AST · строки 2369–2369

```
2369 Захват лямбды — [this]
2369 Вызывает OnNewSkinWeightProfileChanged()
```

<a id="sym-670264"></a>

## USkinWeightsPaintTool::Setup::__anon352ad0f91302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2406 · function

```
USkinWeightsPaintTool::Setup::__anon352ad0f91302()
```

Лямбда AST · строки 2406–2406

```
2406 Захват лямбды — [this]
2406 Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-670265"></a>

## USkinWeightsPaintTool::Setup::__anon352ad0f91402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2430 · function

```
USkinWeightsPaintTool::Setup::__anon352ad0f91402(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 2430–2432

```
2429 Захват лямбды — [this]
2431 Если (PreviewMesh)
2431   Вызывает PreviewMesh->ProcessMesh(ProcessFunc)
```

<a id="sym-670266"></a>

## USkinWeightsPaintTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2486 · function

```
void USkinWeightsPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 2486–2496

```
2488 Вызывает Super::DrawHUD(Canvas, RenderAPI)
2490 Если (MeshSelector)
2492   Вызывает MeshSelector->DrawHUD(Canvas, RenderAPI)
2495 Вызывает GetWeightTransferManager()->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-670267"></a>

## USkinWeightsPaintTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2498 · function

```
void USkinWeightsPaintTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 2498–2518

```
2500 Выбор ветви — switch (WeightToolProperties->EditingMode)
2502   Ветка EWeightEditMode::Brush
2503     Вызывает Super::Render(RenderAPI)
2504   Ветка EWeightEditMode::Mesh
2506     Если (MeshSelector)
2508       Вызывает MeshSelector->Render(RenderAPI)
2511     Вызывает GetWeightTransferManager()->Render(RenderAPI)
2513     Выходит из ближайшего цикла или switch — break;
2515   Ветка default
2516     Завершает вызов без значения
```

<a id="sym-670268"></a>

## USkinWeightsPaintTool::GetActiveSkinWeightProfileName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2520 · function

```
FName USkinWeightsPaintTool::GetActiveSkinWeightProfileName() const
```

AST · строки 2520–2523

```
2522 Возвращает ActiveSkinWeightProfileName
```

<a id="sym-670269"></a>

## USkinWeightsPaintTool::SetupBrushStampIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2530 · function

```
void USkinWeightsPaintTool::SetupBrushStampIndicator()
```

AST · строки 2530–2551

```
2532 Если (!BrushStampIndicator)
2535   Вызывает GetToolManager()->GetPairedGizmoManager()->RegisterGizmoType(SkinWeightsPaintTool::Private::BaseVolumetricBrushIndicatorGizmoType, NewObject<UVolumetricBrushStampIndicatorBuilder>())
2536   Записывает в BrushStampIndicator значение GetToolManager()->GetPairedGizmoManager()->CreateGizmo<UVolumetricBrushStampIndicator>(SkinWeightsPaintTool::Private::BaseVolumetricBrushIndicatorGizmoType, FString(), this)
2537   Если (UVolumetricBrushStampIndicator* VolumetricBrushIndicator = Cast<UVolumetricBrushStampIndicator>(BrushStampIndicator))
2539     Вызывает VolumetricBrushIndicator->MakeBrushIndicatorMesh(this, GetTargetWorld())
2544     Если (UPreviewMesh* BrushIndicatorPreviewMesh = VolumetricBrushIndicator->GetPreviewMesh())
2546       Вызывает BrushIndicatorPreviewMesh->SetOverrideWireframeRenderMaterial( ToolSetupUtil::GetDefaultBrushVolumeMaterial(GetToolManager()))
```

<a id="sym-670270"></a>

## USkinWeightsPaintTool::UpdateBrushStampIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2553 · function

```
void USkinWeightsPaintTool::UpdateBrushStampIndicator()
```

Передаёт управление Super::UpdateBrushStampIndicator без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2553–2556

```
2555 Вызывает Super::UpdateBrushStampIndicator()
```

<a id="sym-670271"></a>

## USkinWeightsPaintTool::ShutdownBrushStampIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2558 · function

```
void USkinWeightsPaintTool::ShutdownBrushStampIndicator()
```

AST · строки 2558–2566

```
2560 Если (BrushStampIndicator)
2562   Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyGizmo(BrushStampIndicator)
2563   Записывает в BrushStampIndicator значение nullptr
2564   Вызывает GetToolManager()->GetPairedGizmoManager()->DeregisterGizmoType(SkinWeightsPaintTool::Private::BaseVolumetricBrushIndicatorGizmoType)
```

<a id="sym-670272"></a>

## USkinWeightsPaintTool::UpdateBrushIndicators

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2568 · function

```
void USkinWeightsPaintTool::UpdateBrushIndicators()
```

AST · строки 2568–2581

```
2570 Объявляет — const bool bUseVolumnetricBrush = WeightToolProperties ? (WeightToolProperties->GetBrushConfig().FalloffMode == EWeightBrushFalloffMode::Volume) : false;
2571 Объявляет — const bool bIsInBrushMode = WeightToolProperties ? (WeightToolProperties->EditingMode == EWeightEditMode::Brush) : false;
2573 Если (BrushStampIndicator)
2575   Записывает в BrushStampIndicator->bVisible значение (bIsInBrushMode && !bUseVolumnetricBrush)
2576   Если (UVolumetricBrushStampIndicator* VolumetricBrushIndicator = Cast<UVolumetricBrushStampIndicator>(BrushStampIndicator))
2578     Вызывает VolumetricBrushIndicator->SetVolumetricBrushVisible(bIsInBrushMode && bUseVolumnetricBrush)
```

<a id="sym-670273"></a>

## USkinWeightsPaintTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2583 · function

```
FBox USkinWeightsPaintTool::GetWorldSpaceFocusBox()
```

AST · строки 2583–2671

```
2585 Если (!WeightToolProperties)
2587   Возвращает PreviewMesh->GetActor()->GetComponentsBoundingBox()
2591 Выбор ветви — switch (WeightToolProperties->EditingMode)
2593   Ветка EWeightEditMode::Brush
2595     Объявляет — const FVector Radius(CurrentBrushRadius);
2596     Возвращает FBox(LastBrushStamp.WorldPosition - Radius, LastBrushStamp.WorldPosition + Radius)
2598   Ветка EWeightEditMode::Mesh
2600     Объявляет — static const TArray<int32> Dummy;
2601     Объявляет — const TArray<int32>& SelectedVertices = MeshSelector ? MeshSelector->GetSelectedVertices() : Dummy;
2602     Если (!SelectedVertices.IsEmpty())
2604       Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetMesh();
2605       Объявляет — const FTransform3d Transform(PreviewMesh->GetTransform());
2606       Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
2607       Перебор — for (const int32 VertexID : SelectedVertices)
2609         Вызывает Bounds.Contain(Transform.TransformPosition(Mesh->GetVertex(VertexID)))
2611       Возвращает static_cast<FBox>(Bounds)
2614     Выходит из ближайшего цикла или switch — break;
2615   Ветка EWeightEditMode::Bones
2616   Ветка default
2617     Выходит из ближайшего цикла или switch — break;
2622 Если (!SelectedBoneIndices.IsEmpty())
2624   Объявляет — const FReferenceSkeleton& RefSkeleton = Weights.Deformer.RefSkeleton;
2625   Объявляет — const TArray<FTransform>& CurrentBoneTransforms = GetComponentSpaceBoneTransforms();
2626   Если (!CurrentBoneTransforms.IsEmpty())
2628     Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
2629     Перебор — for (const int32 BoneIndex : SelectedBoneIndices)
2632       Объявляет — const FVector BonePosition = CurrentBoneTransforms[BoneIndex].GetLocation();
2633       Вызывает Bounds.Contain(BonePosition)
2634       Объявляет — TArray<int32> ChildrenIndices;
2635       Вызывает RefSkeleton.GetDirectChildBones(BoneIndex, ChildrenIndices)
2636       Если (ChildrenIndices.IsEmpty())
2638         Объявляет — constexpr float SingleBoneSize = 10.f;
2639         Объявляет — FVector BoneOffset = FVector(SingleBoneSize, SingleBoneSize, SingleBoneSize);
2640         Вызывает Bounds.Contain(BonePosition + BoneOffset)
2641         Вызывает Bounds.Contain(BonePosition - BoneOffset)
2643       Иначе
2645         Перебор — for (const int32 ChildIndex : ChildrenIndices)
2647           Вызывает Bounds.Contain(CurrentBoneTransforms[ChildIndex].GetLocation())
2651     Если (Bounds.MaxDim() > FMathf::ZeroTolerance)
2653       Возвращает static_cast<FBox>(Bounds)
2659 Объявляет — static constexpr bool bNonColliding = true;
2660 Объявляет — FBox PreviewBox = PreviewMesh->GetActor()->GetComponentsBoundingBox(bNonColliding);
2662 Если (UPreviewMesh* SourcePreviewMesh = GetWeightTransferManager()->GetPreviewMesh())
2664   Если (AActor* SourceActor = SourcePreviewMesh->GetActor())
2666     Обновляет PreviewBox операцией += с SourceActor->GetComponentsBoundingBox(bNonColliding)
2670 Возвращает PreviewBox
```

<a id="sym-670274"></a>

## USkinWeightsPaintTool::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2673 · function

```
void USkinWeightsPaintTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 2673–2698

```
2676 Если (ModifierID == ShiftModifier)
2678   Если (bIsOn)
2681     Если (!bShiftToggle)
2683       Записывает в WeightToolProperties->PriorBrushMode значение WeightToolProperties->BrushMode
2684       Вызывает WeightToolProperties->SetBrushMode(EWeightEditOperation::Relax)
2687   Иначе
2690     Если (bShiftToggle)
2692       Вызывает WeightToolProperties->SetBrushMode(WeightToolProperties->PriorBrushMode)
2697 Вызывает Super::OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-670275"></a>

## USkinWeightsPaintTool::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2700 · function

```
FInputRayHit USkinWeightsPaintTool::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 2700–2718

```
2705 Если (WeightToolProperties->EditingMode != EWeightEditMode::Brush)
2707   Возвращает FInputRayHit()
2710 Объявляет — const FInputRayHit Hit = Super::CanBeginClickDragSequence(InPressPos);
2711 Если (Hit.bHit)
2713   Возвращает Hit
2717 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-670276"></a>

## USkinWeightsPaintTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2720 · function

```
void USkinWeightsPaintTool::OnTick(float DeltaTime)
```

AST · строки 2720–2769

```
2722 Если (SelectionIsolator)
2724   Вызывает SelectionIsolator->UpdateIsolatedSelection()
2727 Если (MeshElementsDisplay)
2730   Вызывает MeshElementsDisplay->Settings->CheckAndUpdateWatched()
2731   Вызывает MeshElementsDisplay->OnTick(DeltaTime)
2734 Если (bStampPending)
2736   Вызывает ApplyStamp(LastStamp)
2737   Записывает в bStampPending значение false
2740 Если (PendingCurrentBone.IsSet())
2742   Вызывает UpdateCurrentBone(*PendingCurrentBone)
2743   Вызывает PendingCurrentBone.Reset()
2746 Если (bVertexColorsNeedUpdated)
2748   Вызывает UpdateVertexColorForAllVertices()
2749   Записывает в bVertexColorsNeedUpdated значение false
2752 Если (bConfigDirty)
2754   Если (WeightToolProperties)
2756     Вызывает WeightToolProperties->SaveConfig()
2758   Записывает в bConfigDirty значение false
2761 Если (!PerColorUpdateVertexChangeTracker.IsEmpty())
2763   Вызывает UpdateVertexColorForSubsetOfVertices()
2764   Вызывает PerColorUpdateVertexChangeTracker.Clear()
2768 Вызывает Weights.Deformer.UpdateVertexDeformation(this, GetComponentSpaceBoneTransforms())
```

<a id="sym-670277"></a>

## USkinWeightsPaintTool::OnLinearColorRampChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2771 · function

```
void USkinWeightsPaintTool::OnLinearColorRampChanged(TArray<FRichCurve * > ChangedCurves)
```

AST · строки 2771–2775

```
2773 Записывает в bVertexColorsNeedUpdated значение true
2774 Записывает в bConfigDirty значение true
```

<a id="sym-670278"></a>

## USkinWeightsPaintTool::UpdateCurrentlyEditedMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2777 · function

```
void USkinWeightsPaintTool::UpdateCurrentlyEditedMesh(const FDynamicMesh3 & InDynamicMesh)
```

AST с фрагментами · строки 2777–2821

```
2780 Объявляет — check(IsProfileValid(GetActiveSkinWeightProfileName())) // update the preview mesh in the viewport
2783 Вызывает PreviewMesh->ReplaceMesh(InDynamicMesh)
2786 Если (MeshElementsDisplay)
2788   Вызывает MeshElementsDisplay->NotifyMeshChanged()
2790 Вызывает PreviewMesh->EditMesh([](FDynamicMesh3& Mesh) { Mesh.EnableAttributes(); Mesh.Attributes()->DisablePrimaryColors(); Mesh.Attributes()->EnablePrimaryColors(); Mesh.Attributes()->PrimaryColors()->CreateFromPredicate([](int ParentVID, int TriIDA, int TriIDB){return true;}, 0.f); })
2797 Вызывает SetDisplayVertexColors(WeightToolProperties->ColorMode != EWeightColorMode::FullMaterial)
2800 Вызывает InitializeOctrees()
2802 Объявляет — IPrimitiveComponentBackedTarget* PrimitiveComponentTarget = CastChecked<IPrimitiveComponentBackedTarget>(GetTarget());
2805 Вызывает MeshSelector->SetMesh(PreviewMesh, PrimitiveComponentTarget->GetOwnerComponent()->GetComponentTransform())
2808 Записывает в Weights значение FSkinToolWeights()
2809 Записывает в Weights.Profile значение GetActiveSkinWeightProfileName()
2810 Вызывает Weights.InitializeSkinWeights(this, InDynamicMesh)
2813 Вызывает PerColorUpdateVertexChangeTracker.Init(InDynamicMesh.MaxVertexID())
2814 Записывает в bVertexColorsNeedUpdated значение true
2817 Вызывает InitializeSmoothWeightsOperator(InDynamicMesh)
2820 Вызывает MirrorData.SetNeedsReinitialized()
```

<a id="sym-670279"></a>

## USkinWeightsPaintTool::UpdateCurrentlyEditedMesh::__anon352ad0f91502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2791 · function

```
USkinWeightsPaintTool::UpdateCurrentlyEditedMesh::__anon352ad0f91502(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 2791–2796

```
2790 Захват лямбды — []
2792 Вызывает Mesh.EnableAttributes()
2793 Вызывает Mesh.Attributes()->DisablePrimaryColors()
2794 Вызывает Mesh.Attributes()->EnablePrimaryColors()
2795 Вызывает Mesh.Attributes()->PrimaryColors()->CreateFromPredicate([](int ParentVID, int TriIDA, int TriIDB){return true;}, 0.f)
```

<a id="sym-670280"></a>

## USkinWeightsPaintTool::UpdateCurrentlyEditedMesh::__anon352ad0f91502::__anon352ad0f91602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2795 · function

```
USkinWeightsPaintTool::UpdateCurrentlyEditedMesh::__anon352ad0f91502::__anon352ad0f91602(int ParentVID, int TriIDA, int TriIDB)
```

Лямбда AST · строки 2795–2795

```
2795 Захват лямбды — []
2795 Возвращает true
```

<a id="sym-670281"></a>

## USkinWeightsPaintToolProperties::SetComponentMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2823 · function

```
void USkinWeightsPaintToolProperties::SetComponentMode(EComponentSelectionMode InComponentMode)
```

AST · строки 2823–2828

```
2826 Объявляет — constexpr bool bConvertSelection = false;
2827 Вызывает SetComponentSelectionMode(InComponentMode, bConvertSelection)
```

<a id="sym-670282"></a>

## USkinWeightsPaintToolProperties::SetComponentSelectionMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2830 · function

```
void USkinWeightsPaintToolProperties::SetComponentSelectionMode(const EComponentSelectionMode InComponentMode,const bool bInConvertSelection)
```

AST · строки 2830–2863

```
2832 Объявляет — using namespace UE::MeshModelingToolsEditorOnly::SelectionUtils;
2834 Если (!WeightTool)
2836   Завершает вызов без значения
2839 Объявляет — TSharedPtr<FWeightToolScopedConvertSelection> ConvertSelection;
2840 Если (bInConvertSelection)
2842   Объявляет — const UPreviewMesh* PreviewMesh = WeightTool->GetPreviewMesh();
2843   Объявляет — const FDynamicMesh3* DynamicMesh = PreviewMesh ? PreviewMesh->GetMesh() : nullptr;
2844   Если (DynamicMesh)
2846     Записывает в ConvertSelection значение MakeShared<FWeightToolScopedConvertSelection>(*WeightTool, *DynamicMesh, InComponentMode)
2849 Иначе
2851   Объявляет — UToolMeshSelector* MeshSelector = WeightTool->GetMainMeshSelector();
2852   Объявляет — UPolygonSelectionMechanic* SelectionMechanic = MeshSelector ? MeshSelector->GetSelectionMechanic() : nullptr;
2853   Если (SelectionMechanic)
2855     Вызывает SelectionMechanic->ClearSelection()
2859 Записывает в ComponentSelectionMode значение InComponentMode
2861 Вызывает WeightTool->UpdateSelectorState()
2862 Вызывает WeightTool->SetFocusInViewport()
```

<a id="sym-670283"></a>

## USkinWeightsPaintToolProperties::SetFalloffMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2865 · function

```
void USkinWeightsPaintToolProperties::SetFalloffMode(EWeightBrushFalloffMode InFalloffMode)
```

AST · строки 2865–2872

```
2867 Вызывает SetSharedFalloffMode(InFalloffMode)
2868 Вызывает SaveConfig()
2870 Вызывает WeightTool->UpdateBrushIndicators()
2871 Вызывает WeightTool->SetFocusInViewport()
```

<a id="sym-670284"></a>

## USkinWeightsPaintToolProperties::SetSharedRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2874 · function

```
void USkinWeightsPaintToolProperties::SetSharedRadius(const float InRadius)
```

AST · строки 2874–2882

```
2878 Записывает в BrushConfigAdd.Radius значение InRadius
2879 Записывает в BrushConfigReplace.Radius значение InRadius
2880 Записывает в BrushConfigMultiply.Radius значение InRadius
2881 Записывает в BrushConfigRelax.Radius значение InRadius
```

<a id="sym-670285"></a>

## USkinWeightsPaintToolProperties::SetSharedFalloffMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2884 · function

```
void USkinWeightsPaintToolProperties::SetSharedFalloffMode(const EWeightBrushFalloffMode InFalloffMode)
```

AST · строки 2884–2891

```
2887 Записывает в BrushConfigAdd.FalloffMode значение InFalloffMode
2888 Записывает в BrushConfigReplace.FalloffMode значение InFalloffMode
2889 Записывает в BrushConfigMultiply.FalloffMode значение InFalloffMode
2890 Записывает в BrushConfigRelax.FalloffMode значение InFalloffMode
```

<a id="sym-670286"></a>

## USkinWeightsPaintToolProperties::SetColorMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2893 · function

```
void USkinWeightsPaintToolProperties::SetColorMode(EWeightColorMode InColorMode)
```

AST · строки 2893–2898

```
2895 Записывает в ColorMode значение InColorMode
2896 Вызывает WeightTool->SetDisplayVertexColors(ColorMode!=EWeightColorMode::FullMaterial)
2897 Вызывает WeightTool->SetFocusInViewport()
```

<a id="sym-670287"></a>

## USkinWeightsPaintToolProperties::SetBrushMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2900 · function

```
void USkinWeightsPaintToolProperties::SetBrushMode(EWeightEditOperation InBrushMode)
```

AST · строки 2900–2914

```
2902 Записывает в BrushMode значение InBrushMode
2908 Записывает в BrushRadius значение GetBrushConfig().Radius
2909 Записывает в BrushStrength значение GetBrushConfig().Strength
2910 Записывает в BrushFalloffAmount значение GetBrushConfig().Falloff
2912 Вызывает WeightTool->UpdateBrushIndicators()
2913 Вызывает WeightTool->SetFocusInViewport()
```

<a id="sym-670288"></a>

## FIsolateSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2916 · function

```
void FIsolateSelectionChange::Apply(UObject * Object)
```

AST · строки 2916–2923

```
2918 Объявляет — USkinWeightsPaintTool* Tool = Cast<USkinWeightsPaintTool>(Object);
2919 Если (Tool)
2921   Вызывает Tool->GetSelectionIsolator()->SetTrianglesToIsolate(IsolatedTrianglesAfter)
```

<a id="sym-670289"></a>

## FIsolateSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2925 · function

```
void FIsolateSelectionChange::Revert(UObject * Object)
```

AST · строки 2925–2932

```
2927 Объявляет — USkinWeightsPaintTool* Tool = Cast<USkinWeightsPaintTool>(Object);
2928 Если (Tool)
2930   Вызывает Tool->GetSelectionIsolator()->SetTrianglesToIsolate(IsolatedTrianglesBefore)
```

<a id="sym-670290"></a>

## FIsolateSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2934 · function

```
FString FIsolateSelectionChange::ToString() const
```

Возвращает результат FToolCommandChange::ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2934–2937

```
2936 Возвращает FToolCommandChange::ToString()
```

<a id="sym-670291"></a>

## USkinWeightsPaintTool::GetEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2939 · function

```
EMeshLODIdentifier USkinWeightsPaintTool::GetEditingLOD()
```

AST · строки 2939–2947

```
2941 Если (EditorContext.IsValid())
2943   Возвращает EditorContext->GetEditingLOD()
2946 Возвращает EMeshLODIdentifier::LOD0
```

<a id="sym-670292"></a>

## USkinWeightsPaintTool::GetComponentSpaceBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2949 · function

```
const TArray<FTransform> & USkinWeightsPaintTool::GetComponentSpaceBoneTransforms()
```

Границы Ctags · строки 2949–2963

```
2951 Если (EditorContext.IsValid())
2953   Возвращает EditorContext->GetComponentSpaceBoneTransforms(Target)
2956 Если (DefaultComponentSpaceBoneTransforms.IsEmpty())
2958   Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(GetTarget());
2959   Вызывает SkeletonProvider->GetSkeleton().GetBoneAbsoluteTransforms(DefaultComponentSpaceBoneTransforms)
2962 Возвращает DefaultComponentSpaceBoneTransforms
```

<a id="sym-670293"></a>

## USkinWeightsPaintTool::ToggleBoneManipulation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2965 · function

```
void USkinWeightsPaintTool::ToggleBoneManipulation(bool bEnable)
```

AST · строки 2965–2971

```
2967 Если (EditorContext.IsValid())
2969   Вызывает EditorContext->ToggleBoneManipulation(bEnable)
```

<a id="sym-670294"></a>

## USkinWeightsPaintTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 2974 · function

```
bool USkinWeightsPaintTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 2974–3038

```
2976 Объявляет — const bool bIsInBrushMode = WeightToolProperties->EditingMode == EWeightEditMode::Brush;
2977 Если (!bIsInBrushMode)
2979   Возвращает false
2983 Вызывает TriangleOctreeFuture.Wait()
2988 Объявляет — const IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
2989 Объявляет — const FTransform3d CurTargetTransform(TargetComponent->GetWorldTransform());
2990 Объявляет — FRay3d LocalRay( CurTargetTransform.InverseTransformPosition((FVector3d)Ray.Origin), CurTargetTransform.InverseTransformVector((FVector3d)Ray.Direction));
2993 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
2995 Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetMesh();
2997 Объявляет — FViewCameraState StateOut;
2998 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
2999 Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position));
3001 Объявляет — int32 TriID = IndexConstants::InvalidID;
3003 Если (BrushProperties && BrushProperties->bHitBackFaces)
3005   Записывает в TriID значение TrianglesOctree->FindNearestHitObject(LocalRay)
3007 Иначе
3009   Записывает в TriID значение TrianglesOctree->FindNearestHitObject( LocalRay, [this, Mesh, &LocalEyePosition](int TriangleID) { FVector3d Normal, Centroid; double Area; Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid); return Normal.Dot((Centroid - LocalEyePosition)) < 0; })
3020 Если (TriID != IndexConstants::InvalidID)
3022   Объявляет — FastTriWinding::FTriangle3d Triangle;
3023   Вызывает Mesh->GetTriVertices(TriID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
3024   Объявляет — UE::Geometry::FIntrRay3Triangle3d Query(LocalRay, Triangle);
3025   Вызывает Query.Find()
3027   Записывает в StampLocalPos значение LocalRay.PointAt(Query.RayParameter)
3028   Записывает в TriangleUnderStamp значение TriID
3030   Записывает в OutHit.FaceIndex значение TriID
3031   Записывает в OutHit.Distance значение Query.RayParameter
3032   Записывает в OutHit.Normal значение CurTargetTransform.TransformVector(Mesh->GetTriNormal(TriID))
3033   Записывает в OutHit.ImpactPoint значение CurTargetTransform.TransformPosition(StampLocalPos)
3034   Возвращает true
3037 Возвращает false
```

<a id="sym-670295"></a>

## USkinWeightsPaintTool::HitTest::__anon352ad0f91702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3012 · function

```
USkinWeightsPaintTool::HitTest::__anon352ad0f91702(int TriangleID)
```

Лямбда AST · строки 3012–3017

```
3011 Захват лямбды — [this, Mesh, &LocalEyePosition]
3013 Объявляет — FVector3d Normal, Centroid;
3014 Объявляет — double Area;
3015 Вызывает Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid)
3016 Возвращает Normal.Dot((Centroid - LocalEyePosition)) < 0
```

<a id="sym-670296"></a>

## USkinWeightsPaintTool::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3040 · function

```
void USkinWeightsPaintTool::OnBeginDrag(const FRay & WorldRay)
```

AST · строки 3040–3052

```
3042 Вызывает UDynamicMeshBrushTool::OnBeginDrag(WorldRay)
3044 Записывает в bInvertStroke значение GetCtrlToggle()
3045 Вызывает BeginChange()
3046 Записывает в StartStamp значение UBaseBrushTool::LastBrushStamp
3047 Записывает в LastStamp значение StartStamp
3048 Записывает в bStampPending значение true
3049 Вызывает LastStampWorldPosition.Reset()
3050 Записывает в LastStampWorldRadius значение 0.0
3051 Вызывает LongTransactions.Open(LOCTEXT("PaintWeightChange", "Paint skin weights."), GetToolManager())
```

<a id="sym-670297"></a>

## USkinWeightsPaintTool::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3054 · function

```
void USkinWeightsPaintTool::OnUpdateDrag(const FRay & WorldRay)
```

AST · строки 3054–3060

```
3056 Вызывает UDynamicMeshBrushTool::OnUpdateDrag(WorldRay)
3058 Записывает в LastStamp значение UBaseBrushTool::LastBrushStamp
3059 Записывает в bStampPending значение true
```

<a id="sym-670298"></a>

## USkinWeightsPaintTool::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3062 · function

```
void USkinWeightsPaintTool::OnEndDrag(const FRay & Ray)
```

AST · строки 3062–3076

```
3064 Вызывает UDynamicMeshBrushTool::OnEndDrag(Ray)
3066 Записывает в bInvertStroke значение false
3067 Записывает в bStampPending значение false
3069 Если (ActiveChange)
3072   Объявляет — const FText TransactionLabel = LOCTEXT("PaintWeightChange", "Paint skin weights.");
3073   Вызывает EndChange(TransactionLabel)
3074   Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-670299"></a>

## USkinWeightsPaintTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3078 · function

```
bool USkinWeightsPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 3078–3082

```
3080 Вызывает UDynamicMeshBrushTool::OnUpdateHover(DevicePos)
3081 Возвращает true
```

<a id="sym-670300"></a>

## USkinWeightsPaintTool::EstimateMaximumTargetDimension

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3084 · function

```
double USkinWeightsPaintTool::EstimateMaximumTargetDimension()
```

AST · строки 3084–3093

```
3086 Если (const IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target))
3088   Объявляет — const UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(TargetComponent->GetOwnerComponent());
3089   Возвращает Component->CalcBounds(FTransform::Identity).SphereRadius * 2.0f
3092 Возвращает Super::EstimateMaximumTargetDimension()
```

<a id="sym-670301"></a>

## USkinWeightsPaintTool::CalculateVertexROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3095 · function

```
void USkinWeightsPaintTool::CalculateVertexROI(const FBrushStampData & InStamp,TArray<VertexIndex> & OutVertexIDs,TArray<float> & OutVertexFalloffs)
```

AST · строки 3095–3181

```
3100 Объявляет — using namespace UE::Geometry;
3102 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::CalculateVertexROI)
3106 Объявляет — const bool bIsAccumulatingRelax = WeightToolProperties->BrushMode == EWeightEditOperation::Relax && WeightToolProperties->RelaxBrushAdvancedConfig.bAccumulate;
3110 Объявляет — auto DistanceToFalloff = [this, bIsAccumulatingRelax](int32 InVertexID, float InDistanceSq) -> float { const float CurrentFalloff = CalculateBrushFalloff(FMath::Sqrt(InDistanceSq)); return bIsAccumulatingRelax ? CurrentFalloff : Weights.SetCurrentFalloffAndGetMaxFalloffThisStroke(InVertexID, CurrentFalloff); };
3118 Если (WeightToolProperties->GetBrushConfig().FalloffMode == EWeightBrushFalloffMode::Volume)
3120   Объявляет — const IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
3121   Объявляет — const FTransform3d Transform(TargetComponent->GetWorldTransform());
3122   Объявляет — const FVector3d StampPosLocal = Transform.InverseTransformPosition(InStamp.WorldPosition);
3123   Объявляет — const float RadiusSqr = CurrentBrushRadius * CurrentBrushRadius;
3124   Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetPreviewDynamicMesh();
3125   Объявляет — const FAxisAlignedBox3d QueryBox(StampPosLocal, CurrentBrushRadius);
3126   Вызывает VerticesOctree->RangeQuery(QueryBox, [&](int32 VertexID) { return FVector3d::DistSquared(Mesh->GetVertex(VertexID), StampPosLocal) < RadiusSqr; }, OutVertexIDs)
3130   Вызывает OutVertexFalloffs.Reserve(OutVertexIDs.Num())
3131   Перебор — for (const int32 VertexID : OutVertexIDs)
3133     Объявляет — const float DistSq = FVector3d::DistSquared(Mesh->GetVertex(VertexID), StampPosLocal);
3135     Вызывает OutVertexFalloffs.Add(DistanceToFalloff(VertexID, DistSq))
3138   Завершает вызов без значения
3141 Если (WeightToolProperties->GetBrushConfig().FalloffMode == EWeightBrushFalloffMode::Surface)
3144   Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetPreviewDynamicMesh();
3145   Объявляет — FFrame3d SeedFrame = Mesh->GetTriFrame(TriangleUnderStamp);
3147   Объявляет — const FTransform3d MeshWorldTransform(PreviewMesh->GetTransform());
3148   Записывает в SeedFrame.Origin значение MeshWorldTransform.InverseTransformPosition(FVector3d(InStamp.WorldPosition))
3150   Объявляет — TMeshLocalParam<FDynamicMesh3> Param(Mesh);
3154   Записывает в Param.ParamMode значение ELocalParamTypes::ExponentialMapUpwindAvg
3155   Объявляет — const FIndex3i TriVerts = Mesh->GetTriangle(TriangleUnderStamp);
3156   Вызывает Param.ComputeToMaxDistance(SeedFrame, TriVerts, InStamp.Radius * 1.5f)
3158   Объявляет — const float StampRadSq = FMath::Pow(InStamp.Radius, 2);
3159   Перебор — for (int32 VertexID : Mesh->VertexIndicesItr())
3161     Если (!Param.HasUV(VertexID))
3163       Переходит к следующей итерации — continue;
3166     Объявляет — FVector2d UV = Param.GetUV(VertexID);
3167     Объявляет — const float DistSq = UV.SizeSquared();
3168     Если (DistSq >= StampRadSq)
3170       Переходит к следующей итерации — continue;
3173     Вызывает OutVertexFalloffs.Add(DistanceToFalloff(VertexID, DistSq))
3174     Вызывает OutVertexIDs.Add(VertexID)
3177   Завершает вызов без значения
3180 Вызывает checkNoEntry()
```

<a id="sym-670302"></a>

## USkinWeightsPaintTool::CalculateVertexROI::__anon352ad0f91802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3111 · function

```
float USkinWeightsPaintTool::CalculateVertexROI::__anon352ad0f91802(int32 InVertexID, float InDistanceSq)
```

Лямбда AST · строки 3111–3116

```
3110 Захват лямбды — [this, bIsAccumulatingRelax]
3112 Объявляет — const float CurrentFalloff = CalculateBrushFalloff(FMath::Sqrt(InDistanceSq));
3113 Возвращает bIsAccumulatingRelax ? CurrentFalloff : Weights.SetCurrentFalloffAndGetMaxFalloffThisStroke(InVertexID, CurrentFalloff)
```

<a id="sym-670303"></a>

## USkinWeightsPaintTool::CalculateVertexROI::__anon352ad0f91902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3127 · function

```
USkinWeightsPaintTool::CalculateVertexROI::__anon352ad0f91902(int32 VertexID)
```

Лямбда AST · строки 3127–3127

```
3127 Захват лямбды — [&]
3127 Возвращает FVector3d::DistSquared(Mesh->GetVertex(VertexID), StampPosLocal) < RadiusSqr
```

<a id="sym-670304"></a>

## USkinWeightsPaintTool::GetColorOfVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3183 · function

```
FVector4f USkinWeightsPaintTool::GetColorOfVertex(VertexIndex InVertexIndex,BoneIndex InCurrentBoneIndex) const
```

AST · строки 3183–3232

```
3185 Выбор ветви — switch (WeightToolProperties->ColorMode)
3187   Ветка EWeightColorMode::Greyscale
3189     Если (InCurrentBoneIndex == INDEX_NONE)
3191       Возвращает FLinearColor::Black
3193     Объявляет — const float Value = Weights.GetWeightOfBoneOnVertex(InCurrentBoneIndex, InVertexIndex, Weights.CurrentWeights);
3194     Возвращает FMath::Lerp(FLinearColor::Black, FLinearColor::White, Value)
3196   Ветка EWeightColorMode::Ramp
3198     Если (InCurrentBoneIndex == INDEX_NONE)
3200       Возвращает FLinearColor::Black
3204     Объявляет — float Value = Weights.GetWeightOfBoneOnVertex(InCurrentBoneIndex, InVertexIndex, Weights.CurrentWeights);
3206     Возвращает WeightToolProperties->LinearColorRamp.GetLinearColorValue(Value)
3208   Ветка EWeightColorMode::BoneColors
3210     Объявляет — FVector4f Color = FVector4f::Zero();
3211     Объявляет — const VertexWeights& VertexWeights = Weights.CurrentWeights[InVertexIndex];
3212     Перебор — for (const FVertexBoneWeight& BoneWeight : VertexWeights)
3214       Если (BoneWeight.Weight < KINDA_SMALL_NUMBER)
3216         Переходит к следующей итерации — continue;
3219       Объявляет — const float Value = InCurrentBoneIndex == BoneWeight.BoneID ? 1.0f: 0.6f;
3220       Объявляет — constexpr float Saturation = 0.75f;
3221       Объявляет — const FLinearColor BoneColor = SkeletalDebugRendering::GetSemiRandomColorForBone(BoneWeight.BoneID, Value, Saturation);
3222       Записывает в Color значение FMath::Lerp(Color, BoneColor, BoneWeight.Weight)
3224     Возвращает Color
3226   Ветка EWeightColorMode::FullMaterial
3227     Возвращает FLinearColor::White
3228   Ветка default
3229     Вызывает checkNoEntry()
3230     Возвращает FLinearColor::Black
```

<a id="sym-670305"></a>

## USkinWeightsPaintTool::UpdateVertexColorForAllVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3235 · function

```
void USkinWeightsPaintTool::UpdateVertexColorForAllVertices()
```

AST · строки 3235–3253

```
3237 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::UpdateVertexColors)
3239 Объявляет — const int32 CurrentBoneIndex = GetBoneIndexFromName(CurrentBone);
3242 Вызывает PreviewMesh->DeferredEditMesh([this, &CurrentBoneIndex](FDynamicMesh3& Mesh) { UE::Geometry::FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors(); for (const int32 ElementId : ColorOverlay->ElementIndicesItr()) { const int32 VertexID = ColorOverlay->GetParentVertex(ElementId); ColorOverlay->SetElement(ElementId, GetColorOfVertex(VertexID, CurrentBoneIndex)); } }, false)
3252 Вызывает PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, EMeshRenderAttributeFlags::VertexColors, false)
```

<a id="sym-670306"></a>

## USkinWeightsPaintTool::UpdateVertexColorForAllVertices::__anon352ad0f91a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3243 · function

```
USkinWeightsPaintTool::UpdateVertexColorForAllVertices::__anon352ad0f91a02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 3243–3251

```
3242 Захват лямбды — [this, &CurrentBoneIndex]
3244 Объявляет — UE::Geometry::FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors();
3245 Перебор — for (const int32 ElementId : ColorOverlay->ElementIndicesItr())
3247   Объявляет — const int32 VertexID = ColorOverlay->GetParentVertex(ElementId);
3248   Вызывает ColorOverlay->SetElement(ElementId, GetColorOfVertex(VertexID, CurrentBoneIndex))
```

<a id="sym-670307"></a>

## USkinWeightsPaintTool::UpdateVertexColorForSubsetOfVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3255 · function

```
void USkinWeightsPaintTool::UpdateVertexColorForSubsetOfVertices()
```

AST · строки 3255–3281

```
3257 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::UpdateVertexColors)
3259 Вызывает PreviewMesh->DeferredEditMesh([this](FDynamicMesh3& Mesh) { if (CurrentBone == NAME_None) { } TArray<int> ElementIds; UE::Geometry::FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors(); const int32 CurrentBoneIndex = GetBoneIndexFromName(CurrentBone); for (const int32 VertexID : PerColorUpdateVertexChangeTracker.Vertices) { FVector4f NewColor(GetColorOfVertex(VertexID, CurrentBoneIndex)); ColorOverlay->GetVertexElements(VertexID, ElementIds); for (const int32 ElementId : ElementIds) { ColorOverlay->SetElement(ElementId, NewColor); } ElementIds.Reset(); } }, false)
3280 Вызывает PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, EMeshRenderAttributeFlags::VertexColors, false)
```

<a id="sym-670308"></a>

## USkinWeightsPaintTool::UpdateVertexColorForSubsetOfVertices::__anon352ad0f91b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3260 · function

```
USkinWeightsPaintTool::UpdateVertexColorForSubsetOfVertices::__anon352ad0f91b02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 3260–3279

```
3259 Захват лямбды — [this]
3261 Если (CurrentBone == NAME_None)
3265 Объявляет — TArray<int> ElementIds;
3266 Объявляет — UE::Geometry::FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors();
3267 Объявляет — const int32 CurrentBoneIndex = GetBoneIndexFromName(CurrentBone);
3268 Перебор — for (const int32 VertexID : PerColorUpdateVertexChangeTracker.Vertices)
3270   Объявляет — FVector4f NewColor(GetColorOfVertex(VertexID, CurrentBoneIndex));
3271   Вызывает ColorOverlay->GetVertexElements(VertexID, ElementIds)
3272   Перебор — for (const int32 ElementId : ElementIds)
3274     Вызывает ColorOverlay->SetElement(ElementId, NewColor)
3276   Вызывает ElementIds.Reset()
```

<a id="sym-670309"></a>

## USkinWeightsPaintTool::CalculateBrushFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3283 · function

```
float USkinWeightsPaintTool::CalculateBrushFalloff(float Distance) const
```

AST · строки 3283–3295

```
3285 Объявляет — const float f = FMathd::Clamp(1.f - BrushProperties->BrushFalloffAmount, 0.f, 1.f);
3286 Объявляет — float d = Distance / CurrentBrushRadius;
3287 Объявляет — double w = 1;
3288 Если (d > f)
3290   Записывает в d значение FMathd::Clamp((d - f) / (1.0 - f), 0.0, 1.0)
3291   Записывает в w значение (1.0 - d * d)
3292   Записывает в w значение w * w * w
3294 Возвращает w
```

<a id="sym-670310"></a>

## USkinWeightsPaintTool::IsInputIsolationValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3297 · function

```
bool USkinWeightsPaintTool::IsInputIsolationValidOnOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3297–3300

```
3299 Возвращает true
```

<a id="sym-670311"></a>

## USkinWeightsPaintTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3302 · function

```
bool USkinWeightsPaintTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3302–3305

```
3304 Возвращает true
```

<a id="sym-670312"></a>

## USkinWeightsPaintTool::GetHotkeyHints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3321 · function

```
void USkinWeightsPaintTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

AST · строки 3321–3333

```
3323 Перебор — for (const TCHAR* CommandName : SkinWeightsPaintTool::Private::HotkeyHintCommands)
3325   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ActionCommandsContextName, CommandName)
3329 Вызывает OutHints.Add({ LOCTEXT("HintBrushSize", "Brush Size"), LOCTEXT("HintBrushSizeChord", "B + drag left/right") })
3330 Вызывает OutHints.Add({ LOCTEXT("HintBrushStrength", "Brush Strength"), LOCTEXT("HintBrushStrengthChord", "B + drag up/down") })
3331 Вызывает OutHints.Add({ LOCTEXT("HintSmoothBrush", "Smooth Brush"), LOCTEXT("HintSmoothBrushChord", "Shift") })
3332 Вызывает OutHints.Add({ LOCTEXT("HintInvertBrush", "Invert Brush"), LOCTEXT("HintInvertBrushChord", "Ctrl") })
```

<a id="sym-670313"></a>

## USkinWeightsPaintTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3335 · function

```
void USkinWeightsPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 3335–3367

```
3337 Объявляет — using namespace SkinWeightsPaintTool::Private;
3339 Вызывает Super::RegisterActions(ActionSet)
3342 Объявляет — int32 ActionId = static_cast<int32>(EStandardToolActions::BaseClientDefinedActionID) + 400;
3343 Объявляет — auto GetActionId = [&ActionId] { return ActionId++; };
3348 Вызывает ActionSet.RegisterAction(this, GetActionId(), Commands::ToggleSelectedLockState, LOCTEXT("ToggleSelectedLockState", "Toggle Selected Lock State"), LOCTEXT("ToggleSelectedLockStateDesc", "Toggle the lock state for selected bone(s)"), EModifierKey::None, EKeys::L, [this]() { ToggleSelectedBonesLockState(); GetToolManager()->DisplayMessage(LOCTEXT("ToggleLockMessage", "Toggled the lock state for selected bone(s) "), EToolMessageLevel::UserNotification); })
3358 Вызывает ActionSet.RegisterAction(this, GetActionId(), Commands::ToggleBypassLocks, LOCTEXT("ToggleBypassLock", "Toggle Bypass Locks"), LOCTEXT("ToggleBypassLockDesc", "Toggle Bypass Locks"), EModifierKey::Alt, EKeys::L, [this]() { ToggleBypassLocks(); GetToolManager()->DisplayMessage(LOCTEXT("ToggleBypassLockMessage", "Toggled Lock Bypass Mode"), EToolMessageLevel::UserNotification); })
```

<a id="sym-670314"></a>

## USkinWeightsPaintTool::RegisterActions::__anon352ad0f91c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3344 · function

```
USkinWeightsPaintTool::RegisterActions::__anon352ad0f91c02
```

Лямбда AST · строки 3344–3346

```
3343 Захват лямбды — [&ActionId]
3345 Возвращает ActionId++
```

<a id="sym-670315"></a>

## USkinWeightsPaintTool::RegisterActions::__anon352ad0f91d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3353 · function

```
USkinWeightsPaintTool::RegisterActions::__anon352ad0f91d02()
```

Лямбда AST · строки 3353–3356

```
3352 Захват лямбды — [this]
3354 Вызывает ToggleSelectedBonesLockState()
3355 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("ToggleLockMessage", "Toggled the lock state for selected bone(s) "), EToolMessageLevel::UserNotification)
```

<a id="sym-670316"></a>

## USkinWeightsPaintTool::RegisterActions::__anon352ad0f91e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3363 · function

```
USkinWeightsPaintTool::RegisterActions::__anon352ad0f91e02()
```

Лямбда AST · строки 3363–3366

```
3362 Захват лямбды — [this]
3364 Вызывает ToggleBypassLocks()
3365 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("ToggleBypassLockMessage", "Toggled Lock Bypass Mode"), EToolMessageLevel::UserNotification)
```

<a id="sym-670317"></a>

## USkinWeightsPaintTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3369 · function

```
void USkinWeightsPaintTool::ApplyStamp(const FBrushStampData & Stamp)
```

AST · строки 3369–3436

```
3371 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::ApplyStamp)
3374 Объявляет — const bool bIsInRelaxMode = WeightToolProperties->BrushMode == EWeightEditOperation::Relax;
3375 Если (!bIsInRelaxMode && CurrentBone == NAME_None)
3377   Завершает вызов без значения
3382 Если (bIsInRelaxMode && WeightToolProperties->RelaxBrushAdvancedConfig.bAccumulate)
3384   Объявляет — const FVector3d CurrentWorldPos(Stamp.WorldPosition);
3385   Объявляет — const double CurrentBrushWorldRadius = CurrentBrushRadius;
3386   Если (LastStampWorldPosition.IsSet())
3388     Объявляет — constexpr double SpacingFraction = 0.05;
3389     Объявляет — const double Spacing = SpacingFraction * (LastStampWorldRadius + CurrentBrushWorldRadius);
3390     Если (FVector3d::Distance(CurrentWorldPos, LastStampWorldPosition.GetValue()) < Spacing)
3392       Завершает вызов без значения
3395   Записывает в LastStampWorldPosition значение CurrentWorldPos
3396   Записывает в LastStampWorldRadius значение CurrentBrushWorldRadius
3402 Объявляет — TArray<int32> VerticesInStamp;
3403 Объявляет — TArray<float> VertexFalloffs;
3404 Вызывает CalculateVertexROI(Stamp, VerticesInStamp, VertexFalloffs)
3408 Объявляет — FMultiBoneWeightEdits WeightEditsFromStamp;
3410 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::EditWeightOfVerticesInStamp)
3412 Если (WeightToolProperties->BrushMode == EWeightEditOperation::Relax)
3415   Объявляет — const float UseStrength = CalculateBrushStrengthToUse(EWeightEditOperation::Relax);
3416   Объявляет — const bool bUsePreChangeWeight = !WeightToolProperties->RelaxBrushAdvancedConfig.bAccumulate;
3417   Вызывает CreateWeightEditsToRelaxVertices(VerticesInStamp, VertexFalloffs, UseStrength, bUsePreChangeWeight, WeightEditsFromStamp)
3419 Иначе
3422   Объявляет — const float UseStrength = CalculateBrushStrengthToUse(WeightToolProperties->BrushMode);
3423   Объявляет — const int32 CurrentBoneIndex = GetCurrentBoneIndex();
3424   Вызывает CreateWeightEditsForVertices( WeightToolProperties->BrushMode, CurrentBoneIndex, VerticesInStamp, VertexFalloffs, UseStrength, WeightEditsFromStamp)
3435 Вызывает ApplyWeightEditsWithoutTransaction(WeightEditsFromStamp)
```

<a id="sym-670318"></a>

## USkinWeightsPaintTool::CalculateBrushStrengthToUse

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3438 · function

```
float USkinWeightsPaintTool::CalculateBrushStrengthToUse(EWeightEditOperation EditMode) const
```

AST · строки 3438–3475

```
3440 Объявляет — float UseStrength = BrushProperties->BrushStrength;
3443 Выбор ветви — switch (EditMode)
3445   Ветка EWeightEditOperation::Add
3447     Обновляет UseStrength операцией *= с bInvertStroke ? -1.0f : 1.0f
3448     Выходит из ближайшего цикла или switch — break;
3450   Ветка EWeightEditOperation::Replace
3452     Записывает в UseStrength значение bInvertStroke ? 1.0f - UseStrength : UseStrength
3453     Выходит из ближайшего цикла или switch — break;
3455   Ветка EWeightEditOperation::Multiply
3459     Записывает в UseStrength значение bInvertStroke ? (1.0f + UseStrength) : UseStrength
3460     Выходит из ближайшего цикла или switch — break;
3462   Ветка EWeightEditOperation::Relax
3468     Выходит из ближайшего цикла или switch — break;
3470   Ветка default
3471     Вызывает checkNoEntry()
3474 Возвращает UseStrength
```

<a id="sym-670319"></a>

## USkinWeightsPaintTool::CreateWeightEditsForVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3477 · function

```
void USkinWeightsPaintTool::CreateWeightEditsForVertices(EWeightEditOperation EditOperation,const BoneIndex Bone,const TArray<int32> & VertexIndices,const TArray<float> & VertexFalloffs,const float InValue,FMultiBoneWeightEdits & InOutWeightEdits)
```

AST · строки 3477–3540

```
3487 Объявляет — const int32 NumVerticesInStamp = VertexIndices.Num();
3488 Цикл — for (int32 Index = 0; Index < NumVerticesInStamp; ++Index)
3490   Объявляет — const int32 VertexID = VertexIndices[Index];
3491   Объявляет — const float UseFalloff = VertexFalloffs.IsValidIndex(Index) ? VertexFalloffs[Index] : 1.f;
3492   Объявляет — const float ValueBeforeStroke = Weights.GetWeightOfBoneOnVertex(Bone, VertexID, Weights.PreChangeWeights);
3495   Объявляет — float NewValueAfterStamp = ValueBeforeStroke;
3496   Выбор ветви — switch (EditOperation)
3498     Ветка EWeightEditOperation::Add
3500       Записывает в NewValueAfterStamp значение ValueBeforeStroke + (InValue * UseFalloff)
3501       Выходит из ближайшего цикла или switch — break;
3503     Ветка EWeightEditOperation::Replace
3505       Записывает в NewValueAfterStamp значение FMath::Lerp(ValueBeforeStroke, InValue, UseFalloff)
3506       Выходит из ближайшего цикла или switch — break;
3508     Ветка EWeightEditOperation::Multiply
3510       Объявляет — const float DeltaFromThisStamp = ((ValueBeforeStroke * InValue) - ValueBeforeStroke) * UseFalloff;
3511       Записывает в NewValueAfterStamp значение ValueBeforeStroke + DeltaFromThisStamp
3512       Выходит из ближайшего цикла или switch — break;
3514     Ветка EWeightEditOperation::RelativeScale
3517       Если (InValue >= 0.f)
3519         Записывает в NewValueAfterStamp значение FMath::Lerp(ValueBeforeStroke, 1.0f, FMath::Abs(InValue) * UseFalloff)
3521       Иначе
3523         Записывает в NewValueAfterStamp значение FMath::Lerp(ValueBeforeStroke, 0.0f, FMath::Abs(InValue) * UseFalloff)
3525       Выходит из ближайшего цикла или switch — break;
3527     Ветка default
3529       Вызывает checkNoEntry()
3534   Вызывает Weights.CreateWeightEditForVertex( Bone, VertexID, NewValueAfterStamp, InOutWeightEdits)
```

<a id="sym-670320"></a>

## USkinWeightsPaintTool::CreateWeightEditsToRelaxVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3542 · function

```
void USkinWeightsPaintTool::CreateWeightEditsToRelaxVertices(TArray<int32> VertexIndices,TArray<float> VertexFalloffs,const float Strength,const bool bUsePreChangeWeight,FMultiBoneWeightEdits & InOutWeightEdits)
```

AST · строки 3542–3592

```
3549 Если (!ensure(SmoothWeightsOp) || !ensure(SmoothWeightsDataSource))
3551   Завершает вызов без значения
3554 Объявляет — FPaintToolWeightsDataSource* DataSource = static_cast<FPaintToolWeightsDataSource*>(SmoothWeightsDataSource.Get());
3555 Объявляет — const FPaintToolWeightsDataSource::EWeightSource TransientSource = bUsePreChangeWeight ? FPaintToolWeightsDataSource::EWeightSource::PreChange : FPaintToolWeightsDataSource::EWeightSource::Current;
3558 Объявляет — const FPaintToolWeightsDataSource::FWeightSourceScope SourceScope(*DataSource, TransientSource);
3560 Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexIndices.Num(); ++VertexIndex)
3562   Объявляет — const int32 VertexID = VertexIndices[VertexIndex];
3563   Объявляет — const float UseFalloff = VertexFalloffs.IsValidIndex(VertexIndex) ? VertexFalloffs[VertexIndex] * Strength : Strength;
3567   Объявляет — TMap<int32, float> FinalWeights;
3568   Объявляет — const bool bSmoothSuccess = SmoothWeightsOp->SmoothWeightsAtVertex(VertexID, UseFalloff, GetFinalLockedBoneIndices(), FinalWeights);
3569   Если (!ensure(bSmoothSuccess))
3571     Переходит к следующей итерации — continue;
3575   Перебор — for (const TTuple<BoneIndex, float>& FinalWeight : FinalWeights)
3578     Объявляет — const int32 BoneIndex = FinalWeight.Key;
3579     Объявляет — const float RawWeight = FinalWeight.Value;
3584     Вызывает ensureMsgf(RawWeight >= 0.f && RawWeight <= 1.f, TEXT("Smoothing produced out-of-range weight %f for bone %d on vertex %d."), RawWeight, BoneIndex, VertexID)
3587     Объявляет — const float NewWeight = FMath::Clamp(RawWeight, 0.f, 1.f);
3588     Объявляет — constexpr bool bPruneInfluence = false;
3589     Вызывает InOutWeightEdits.MergeSingleEdit(BoneIndex, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
```

<a id="sym-670321"></a>

## USkinWeightsPaintTool::InitializeOctrees

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3594 · function

```
void USkinWeightsPaintTool::InitializeOctrees()
```

AST · строки 3594–3616

```
3596 Если (!ensure(PreviewMesh && PreviewMesh->GetMesh()))
3598   Завершает вызов без значения
3602 Записывает в VerticesOctree значение MakeUnique<DynamicVerticesOctree>()
3603 Вызывает VerticesOctree->Initialize(PreviewMesh->GetMesh(), true)
3606 Записывает в TrianglesOctree значение MakeUnique<DynamicTrianglesOctree>()
3608 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::InitTriangleOctree)
3610 Записывает в TriangleOctreeFuture значение Async(SkinPaintToolAsyncExecTarget, [&]() { TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::InitTriangleOctreeRun); TrianglesOctree->Initialize(PreviewMesh->GetMesh()); })
```

<a id="sym-670322"></a>

## USkinWeightsPaintTool::InitializeOctrees::__anon352ad0f91f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3611 · function

```
USkinWeightsPaintTool::InitializeOctrees::__anon352ad0f91f02()
```

Лямбда AST · строки 3611–3614

```
3610 Захват лямбды — [&]
3612 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinTool::InitTriangleOctreeRun)
3613 Вызывает TrianglesOctree->Initialize(PreviewMesh->GetMesh())
```

<a id="sym-670323"></a>

## USkinWeightsPaintTool::InitializeSmoothWeightsOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3618 · function

```
void USkinWeightsPaintTool::InitializeSmoothWeightsOperator(const FDynamicMesh3 & RestPoseMesh)
```

AST · строки 3618–3625

```
3621 Записывает в SmoothWeightsDataSource значение MakeUnique<FPaintToolWeightsDataSource>(&Weights)
3622 Записывает в SmoothWeightsOp значение MakeUnique<UE::Geometry::TSmoothBoneWeights<int32, float>>(&RestPoseMesh, SmoothWeightsDataSource.Get())
3623 Записывает в SmoothWeightsOp->MinimumWeightThreshold значение MinimumWeightThreshold
3624 Записывает в SmoothWeightsOp->EdgeWeightMethod значение UE::Geometry::ESmoothBoneWeightsEdgeWeightMethod::CotanWeights
```

<a id="sym-670324"></a>

## USkinWeightsPaintTool::ApplyWeightEditsWithoutTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3627 · function

```
void USkinWeightsPaintTool::ApplyWeightEditsWithoutTransaction(const FMultiBoneWeightEdits & WeightEdits)
```

AST · строки 3627–3631

```
3629 Вызывает Weights.ApplyEditsToCurrentWeights(WeightEdits, PerColorUpdateVertexChangeTracker)
3630 Вызывает ActiveChange->StoreMultipleWeightEdits(WeightEdits)
```

<a id="sym-670325"></a>

## USkinWeightsPaintTool::ApplyWeightEditsAsTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3633 · function

```
void USkinWeightsPaintTool::ApplyWeightEditsAsTransaction(const FMultiBoneWeightEdits & WeightEdits,const FText & TransactionLabel)
```

AST · строки 3633–3641

```
3636 Вызывает BeginChange()
3638 Вызывает ApplyWeightEditsWithoutTransaction(WeightEdits)
3640 Вызывает EndChange(TransactionLabel)
```

<a id="sym-670326"></a>

## USkinWeightsPaintTool::UpdateCurrentBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3643 · function

```
void USkinWeightsPaintTool::UpdateCurrentBone(const FName & BoneName)
```

AST · строки 3643–3648

```
3645 Записывает в CurrentBone значение BoneName
3646 Записывает в bVertexColorsNeedUpdated значение true
3647 Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-670327"></a>

## USkinWeightsPaintTool::GetBoneIndexFromName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3650 · function

```
BoneIndex USkinWeightsPaintTool::GetBoneIndexFromName(const FName BoneName) const
```

AST · строки 3650–3658

```
3652 Если (BoneName == NAME_None)
3654   Возвращает INDEX_NONE
3656 Объявляет — const BoneIndex* Found = Weights.Deformer.BoneNameToIndexMap.Find(BoneName);
3657 Возвращает Found ? *Found : INDEX_NONE
```

<a id="sym-670328"></a>

## USkinWeightsPaintTool::HasSelectedBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3660 · function

```
bool USkinWeightsPaintTool::HasSelectedBone() const
```

AST · строки 3660–3663

```
3662 Возвращает !SelectedBoneIndices.IsEmpty()
```

<a id="sym-670329"></a>

## USkinWeightsPaintTool::SetFocusInViewport

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3665 · function

```
void USkinWeightsPaintTool::SetFocusInViewport() const
```

AST · строки 3665–3671

```
3667 Если (PersonaModeManagerContext.IsValid())
3669   Вызывает PersonaModeManagerContext->SetFocusInViewport()
```

<a id="sym-670330"></a>

## USkinWeightsPaintTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3673 · function

```
void USkinWeightsPaintTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 3673–3771

```
3676 Если (ShutdownType == EToolShutdownType::Accept)
3678   Вызывает SelectionIsolator->ApplyWeightsToFullMesh()
3680   Объявляет — bool bAskToSaveNewProfile = false;
3681   Если (IsProfileValid(NewProfilePlaceHolderName()))
3684     Вызывает RenameSkinWeightsAttribute(EditedMesh, NewProfilePlaceHolderName(), WeightToolProperties->NewSkinWeightProfile)
3685     Если (ActiveSkinWeightProfileName == NewProfilePlaceHolderName())
3687       Записывает в ActiveSkinWeightProfileName значение WeightToolProperties->NewSkinWeightProfile
3689     Иначе
3692       Записывает в bAskToSaveNewProfile значение true
3696   Если (bAskToSaveNewProfile)
3698     Объявляет — EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format( LOCTEXT("Prompt_SkinWeightsPaintTool_SaveNewSkinWeightProfile", "Save new Skin Weight Profile \"{0}\"? \nSelect No to discard it."), FText::FromName(WeightToolProperties->NewSkinWeightProfile)));
3704     Если (Reply == EAppReturnType::No)
3706       Вызывает EditedMesh.Attributes()->RemoveSkinWeightsAttribute(WeightToolProperties->NewSkinWeightProfile)
3711   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SkinWeightsPaintTool", "Paint Skin Weights"))
3713   Объявляет — IDynamicMeshCommitter* DynamicMeshCommitter = CastChecked<IDynamicMeshCommitter>(Target);
3714   Вызывает DynamicMeshCommitter->CommitDynamicMesh(EditedMesh)
3716   Вызывает GetToolManager()->EndUndoTransaction()
3719   Вызывает GetNotifier()->Notify({}, ESkeletalMeshNotifyType::HierarchyChanged)
3722 Вызывает SkeletonTreeNotifierBindScope.Reset()
3724 Если (ensure(WeightToolProperties))
3726   Вызывает WeightToolProperties->LinearColorRamp.OnColorCurveChangedDelegate.RemoveAll(this)
3731 Если (ShutdownType != EToolShutdownType::Cancel)
3733   Вызывает WeightToolProperties->LockedBoneNames.Reset(LockedBoneIndices.Num())
3734   Перебор — for (const BoneIndex Index : LockedBoneIndices)
3736     Объявляет — const FName Name = GetBoneNameFromIndex(Index);
3737     Если (Name != NAME_None)
3739       Вызывает WeightToolProperties->LockedBoneNames.Add(Name)
3744 Вызывает WeightToolProperties->SaveProperties(this, WeightToolProperties->PropertySetCacheIdentifier)
3745 Вызывает RemoveToolPropertySource(WeightToolProperties)
3748 Если (MeshSelector)
3750   Вызывает MeshSelector->Shutdown()
3753 Если (MeshElementsDisplay)
3755   Вызывает MeshElementsDisplay->Disconnect()
3756   Записывает в MeshElementsDisplay значение nullptr
3760 Объявляет — FPreviewProfileController PreviewProfileController;
3761 Вызывает PreviewProfileController.SetActiveProfile(PreviewProfileToRestore)
3763 Если (EditorContext.IsValid())
3765   Вызывает EditorContext->UnbindFrom(this)
3768 Вызывает ToggleBoneManipulation(false)
3770 Вызывает GetWeightTransferManager()->Shutdown()
```

<a id="sym-670331"></a>

## USkinWeightsPaintTool::GetViewportClient

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3773 · function

```
FEditorViewportClient * USkinWeightsPaintTool::GetViewportClient() const
```

AST · строки 3773–3790

```
3775 Объявляет — FEditorViewportClient* ViewportClient = nullptr;
3776 Если (const UPersonaEditorModeManagerContext* ModeManagerContext = PersonaModeManagerContext.Get())
3778   Если (const IPersonaEditorModeManager* PersonaEditorModeManager = ModeManagerContext->GetPersonaEditorModeManager())
3780     Записывает в ViewportClient значение PersonaEditorModeManager->GetHoveredViewportClient()
3781     Если (!ViewportClient)
3783       Записывает в ViewportClient значение PersonaEditorModeManager->GetFocusedViewportClient()
3788 Вызывает ensure(ViewportClient)
3789 Возвращает ViewportClient
```

<a id="sym-670332"></a>

## USkinWeightsPaintTool::GetWeightToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3792 · function

```
USkinWeightsPaintToolProperties * USkinWeightsPaintTool::GetWeightToolProperties() const
```

AST · строки 3792–3795

```
3794 Возвращает WeightToolProperties
```

<a id="sym-670333"></a>

## USkinWeightsPaintTool::GetDefaultIsolationTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3797 · function

```
const TArray<int32> & USkinWeightsPaintTool::GetDefaultIsolationTriangles() const
```

Границы Ctags · строки 3797–3806

```
3799 Объявляет — static const TArray<int32> Empty;
3800 Объявляет — USkeletalMeshEditorContextObjectBase* Context = GetToolManager()->GetContextObjectStore()->FindContext<USkeletalMeshEditorContextObjectBase>();
3801 Если (Context)
3803   Возвращает Context->GetIsolatedTriangles()
3805 Возвращает Empty
```

<a id="sym-670334"></a>

## USkinWeightsPaintTool::GetFinalLockedBoneIndices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3808 · function

```
const TSet<int32> & USkinWeightsPaintTool::GetFinalLockedBoneIndices()
```

Границы Ctags · строки 3808–3817

```
3810 Если (IsBypassingAllLocks())
3812   Объявляет — static TSet<int32> EmptySet;
3813   Возвращает EmptySet
3816 Возвращает GetRawLockedBoneIndices()
```

<a id="sym-670335"></a>

## USkinWeightsPaintTool::GetRawLockedBoneIndices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3819 · function

```
const TSet<int32> & USkinWeightsPaintTool::GetRawLockedBoneIndices()
```

Границы Ctags · строки 3819–3822

```
3821 Возвращает LockedBoneIndices
```

<a id="sym-670336"></a>

## USkinWeightsPaintTool::IsBypassingAllLocks

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3824 · function

```
bool USkinWeightsPaintTool::IsBypassingAllLocks() const
```

AST · строки 3824–3827

```
3826 Возвращает bBypassLocks
```

<a id="sym-670337"></a>

## USkinWeightsPaintTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3829 · function

```
void USkinWeightsPaintTool::BeginChange()
```

AST · строки 3829–3833

```
3831 Объявляет — const FName SkinProfile = GetActiveSkinWeightProfileName();
3832 Записывает в ActiveChange значение MakeUnique<FMeshSkinWeightsChange>(SkinProfile, Weights.PreChangeWeights.Num())
```

<a id="sym-670338"></a>

## USkinWeightsPaintTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3835 · function

```
void USkinWeightsPaintTool::EndChange(const FText & TransactionLabel)
```

AST · строки 3835–3853

```
3837 Если (!ensureMsgf(ActiveChange.IsValid(), TEXT("USkinWeightsPaintTool::EndChange called without a matching BeginChange (ActiveChange is null).")))
3839   Завершает вызов без значения
3843 Вызывает ActiveChange->Close(this)
3844 Вызывает Weights.SyncWeightBuffers()
3847 Вызывает GetToolManager()->BeginUndoTransaction(TransactionLabel)
3848 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(ActiveChange), TransactionLabel)
3849 Вызывает GetToolManager()->EndUndoTransaction()
3852 Вызывает OnWeightsChanged.Broadcast()
```

<a id="sym-670339"></a>

## USkinWeightsPaintTool::ExternalUpdateSkinWeightLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3855 · function

```
void USkinWeightsPaintTool::ExternalUpdateSkinWeightLayer(const FName InSkinWeightProfile)
```

AST · строки 3855–3888

```
3857 Объявляет — enum class ESkinWeightChangeState { SkinProfile, None } State = ESkinWeightChangeState::None;
3864 Если (InSkinWeightProfile != GetActiveSkinWeightProfileName())
3866   Если (InSkinWeightProfile == NewProfilePlaceHolderName())
3868     Записывает в WeightToolProperties->SkinWeightProfileOption значение CreateNewName()
3869     Записывает в WeightToolProperties->bShowNewProfileName значение true
3871   Иначе
3873     Записывает в WeightToolProperties->SkinWeightProfileOption значение InSkinWeightProfile
3874     Записывает в WeightToolProperties->bShowNewProfileName значение false
3877   Записывает в State значение ESkinWeightChangeState::SkinProfile
3880 Выбор ветви — switch (State)
3882   Ветка ESkinWeightChangeState::SkinProfile
3883     Возвращает OnActiveSkinWeightProfileChanged()
3884   Ветка ESkinWeightChangeState::None
3885   Ветка default
3886     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-670340"></a>

## FSkinMirrorData::EnsureMirrorDataIsUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3890 · function

```
void FSkinMirrorData::EnsureMirrorDataIsUpdated(const TArray<FName> & BoneNames,const TMap<FName,BoneIndex> & BoneNameToIndexMap,const FReferenceSkeleton & RefSkeleton,const TArray<FVector> & RefPoseVertices,EAxis::Type InMirrorAxis,EMirrorDirection InMirrorDirection)
```

AST · строки 3890–3990

```
3898 Если (bIsInitialized && InMirrorAxis == Axis && InMirrorDirection==Direction)
3901   Завершает вызов без значения
3905 Записывает в bIsInitialized значение false
3906 Записывает в Axis значение InMirrorAxis
3907 Записывает в Direction значение InMirrorDirection
3908 Вызывает BoneMap.Reset()
3909 Вызывает VertexMap.Reset()
3913 Перебор — for (FName BoneName : BoneNames)
3915   Объявляет — FName MirroredBoneName = UMirrorDataTable::FindBestMirroredBone(BoneName, RefSkeleton, Axis);
3917   Объявляет — int32 BoneIndex = BoneNameToIndexMap[BoneName];
3918   Объявляет — int32 MirroredBoneIndex = BoneNameToIndexMap[MirroredBoneName];
3919   Вызывает BoneMap.Add(BoneIndex, MirroredBoneIndex)
3928 Объявляет — constexpr float HashGridCellSize = 2.0f;
3929 Объявляет — UE::Geometry::TPointHashGrid3f<int32> VertHash(HashGridCellSize, INDEX_NONE);
3930 Вызывает VertHash.Reserve(RefPoseVertices.Num())
3931 Цикл — for (int32 VertexID = 0; VertexID < RefPoseVertices.Num(); ++VertexID)
3933   Вызывает VertHash.InsertPointUnsafe(VertexID, static_cast<FVector3f>(RefPoseVertices[VertexID]))
3937 Цикл — for (int32 TargetVertexID = 0; TargetVertexID < RefPoseVertices.Num(); ++TargetVertexID)
3939   Объявляет — const FVector& TargetPosition = RefPoseVertices[TargetVertexID];
3943   Если (!IsPointOnTargetMirrorSide(TargetPosition))
3945     Переходит к следующей итерации — continue;
3949   Объявляет — FVector3f MirroredPosition = FVector3f(TargetPosition);
3950   Обновляет MirroredPosition[Axis-1] операцией *= с -1.f
3953   Объявляет — TPair<int32, double> ClosestMirroredPoint = {INDEX_NONE, TNumericLimits<double>::Max()};
3954   Объявляет — float SearchRadius = HashGridCellSize;
3955   Цикл с условием — while(ClosestMirroredPoint.Key == INDEX_NONE)
3957     Записывает в ClosestMirroredPoint значение VertHash.FindNearestInRadius( MirroredPosition, SearchRadius, [&RefPoseVertices, MirroredPosition](int32 VID) { return FVector3f::DistSquared(FVector3f(RefPoseVertices[VID]), MirroredPosition); })
3965     Обновляет SearchRadius операцией += с HashGridCellSize
3968     Объявляет — static float MaxSearchRadius = 15.f;
3969     Если (SearchRadius >= MaxSearchRadius)
3971       Выходит из ближайшего цикла или switch — break;
3976   Если (ClosestMirroredPoint.Key != INDEX_NONE)
3978     Объявляет — const FVector& SourcePointPosition = RefPoseVertices[ClosestMirroredPoint.Key];
3979     Если (IsPointOnTargetMirrorSide(SourcePointPosition))
3981       Записывает в ClosestMirroredPoint.Key значение INDEX_NONE
3986   Вызывает VertexMap.FindOrAdd(TargetVertexID, ClosestMirroredPoint.Key)
3989 Записывает в bIsInitialized значение true
```

<a id="sym-670341"></a>

## FSkinMirrorData::EnsureMirrorDataIsUpdated::__anon352ad0f92002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3961 · function

```
FSkinMirrorData::EnsureMirrorDataIsUpdated::__anon352ad0f92002(int32 VID)
```

Лямбда AST · строки 3961–3963

```
3960 Захват лямбды — [&RefPoseVertices, MirroredPosition]
3962 Возвращает FVector3f::DistSquared(FVector3f(RefPoseVertices[VID]), MirroredPosition)
```

<a id="sym-670342"></a>

## FSkinMirrorData::GetVertexMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3992 · function

```
const TMap<int32,int32> & FSkinMirrorData::GetVertexMap() const
```

Границы Ctags · строки 3992–3996

```
3994 Вызывает ensure(bIsInitialized)
3995 Возвращает VertexMap
```

<a id="sym-670343"></a>

## FSkinMirrorData::IsPointOnTargetMirrorSide

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 3998 · function

```
bool FSkinMirrorData::IsPointOnTargetMirrorSide(const FVector & InPoint) const
```

AST · строки 3998–4010

```
4000 Если (Direction == EMirrorDirection::PositiveToNegative && InPoint[Axis-1] >= 0.f)
4002   Возвращает false
4004 Если (Direction == EMirrorDirection::NegativeToPositive && InPoint[Axis-1] <= 0.f)
4006   Возвращает false
4009 Возвращает true
```

<a id="sym-670344"></a>

## USkinWeightsPaintTool::MirrorWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4012 · function

```
void USkinWeightsPaintTool::MirrorWeights(EAxis::Type Axis,EMirrorDirection Direction)
```

AST · строки 4012–4139

```
4014 Если (!ShouldProceedWithAllBonesUnlocked())
4016   Завершает вызов без значения
4019 Вызывает check(Axis != EAxis::None)
4022 Объявляет — const TArray<FVector>& RefPoseVertices = Weights.Deformer.RefPoseVertexPositions;
4025 Вызывает MirrorData.EnsureMirrorDataIsUpdated( Weights.Deformer.BoneNames, Weights.Deformer.BoneNameToIndexMap, Weights.Deformer.RefSkeleton, RefPoseVertices, Axis, Direction)
4034 Объявляет — const TMap<BoneIndex, BoneIndex>& BoneMap = MirrorData.GetBoneMap();
4035 Объявляет — const TMap<VertexIndex, VertexIndex>& VertexMirrorMap = MirrorData.GetVertexMap();
4038 Объявляет — const TArray<int32>& SelectedVertices = MeshSelector->GetSelectedVertices();
4042 Объявляет — TSet<VertexIndex> TargetVertices;
4043 Объявляет — TArray<VertexIndex> MissingVertices;
4044 Перебор — for (const VertexIndex SelectedVertex : SelectedVertices)
4046   Объявляет — int32 TargetVertexID = INDEX_NONE;
4047   Объявляет — const bool bIsOnTargetSide = VertexMirrorMap.Contains(SelectedVertex);
4049   Если (bIsOnTargetSide)
4052     Записывает в TargetVertexID значение SelectedVertex
4054   Иначе
4057     Перебор — for (const TPair<VertexIndex, VertexIndex>& ToFromPair : VertexMirrorMap)
4059       Если (ToFromPair.Value == SelectedVertex)
4061         Записывает в TargetVertexID значение ToFromPair.Key
4062         Выходит из ближайшего цикла или switch — break;
4068   Если (TargetVertexID == INDEX_NONE)
4070     Если (bIsOnTargetSide)
4072       Вызывает MissingVertices.Add(TargetVertexID)
4075     Переходит к следующей итерации — continue;
4079   Вызывает TargetVertices.Add(TargetVertexID)
4083 Объявляет — FMultiBoneWeightEdits WeightEditsFromMirroring;
4084 Объявляет — TMap<BoneIndex, float> NewBoneWeights;
4085 Вызывает NewBoneWeights.Reserve(MAX_TOTAL_INFLUENCES)
4086 Перебор — for (const VertexIndex TargetVertexID : TargetVertices)
4088   Объявляет — const VertexIndex SourceVertexID = VertexMirrorMap[TargetVertexID];
4091   Если (SourceVertexID == INDEX_NONE)
4093     Вызывает MissingVertices.Add(TargetVertexID)
4094     Переходит к следующей итерации — continue;
4098   Перебор — for (const FVertexBoneWeight& TargetBoneWeight : Weights.PreChangeWeights[TargetVertexID])
4100     Объявляет — static bool bPruneInfluence = true;
4101     Объявляет — static float NewWeight = 0.f;
4102     Вызывает WeightEditsFromMirroring.MergeSingleEdit(TargetBoneWeight.BoneID, TargetVertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4109   Вызывает NewBoneWeights.Reset()
4110   Перебор — for (const FVertexBoneWeight& SourceBoneWeight : Weights.PreChangeWeights[SourceVertexID])
4112     Объявляет — const BoneIndex MirroredBoneIndex = BoneMap[SourceBoneWeight.BoneID];
4113     Объявляет — const float NewWeight = SourceBoneWeight.Weight;
4114     Объявляет — float& Weight = NewBoneWeights.FindOrAdd(MirroredBoneIndex, 0.0f);
4115     Обновляет Weight операцией += с NewWeight
4117   Вызывает TruncateWeightMap(NewBoneWeights)
4118   Вызывает NormalizeWeightMap(NewBoneWeights)
4121   Перебор — for (const TPair<BoneIndex, float>& NewBoneWeight : NewBoneWeights)
4123     Объявляет — const BoneIndex BoneID = NewBoneWeight.Key;
4124     Объявляет — const float NewWeight = NewBoneWeight.Value;
4125     Объявляет — static bool bPruneInfluence = false;
4126     Вызывает WeightEditsFromMirroring.MergeSingleEdit(BoneID, TargetVertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4131 Объявляет — const FText TransactionLabel = LOCTEXT("MirrorWeightChange", "Mirror skin weights.");
4132 Вызывает ApplyWeightEditsAsTransaction(WeightEditsFromMirroring, TransactionLabel)
4135 Если (!MissingVertices.IsEmpty())
4137   Вызывает UE_LOGF(LogMeshModelingToolsEditor, Log, "Mirror Skin Weights: %d vertex weights were not mirrored because a vertex was not found close enough to the mirrored location.", MissingVertices.Num())
```

<a id="sym-670345"></a>

## USkinWeightsPaintTool::EditWeightsOnVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4141 · function

```
void USkinWeightsPaintTool::EditWeightsOnVertices(BoneIndex Bone,const float Value,const int32 Iterations,EWeightEditOperation EditOperation,const TArray<VertexIndex> & VertexIndices,const bool bShouldTransact)
```

AST · строки 4141–4196

```
4149 Если (!(Weights.Deformer.InvCSRefPoseTransforms.IsValidIndex(Bone)))
4151   Завершает вызов без значения
4154 Объявляет — const TArray<float> VertexFalloffs = {};
4156 Если (bShouldTransact)
4158   Вызывает BeginChange()
4161 Если (EditOperation == EWeightEditOperation::Relax)
4165   Объявляет — constexpr bool bUsePreChangeWeight = false;
4166   Цикл — for (int32 i = 0; i < Iterations; ++i)
4168     Объявляет — FMultiBoneWeightEdits IterEdits;
4169     Вызывает CreateWeightEditsToRelaxVertices( MeshSelector->GetSelectedVertices(), VertexFalloffs, Value, bUsePreChangeWeight, IterEdits)
4175     Вызывает ApplyWeightEditsWithoutTransaction(IterEdits)
4178 Иначе
4180   Объявляет — FMultiBoneWeightEdits DirectWeightEdits;
4181   Вызывает CreateWeightEditsForVertices( EditOperation, Bone, VertexIndices, VertexFalloffs, Value, DirectWeightEdits)
4188   Вызывает ApplyWeightEditsWithoutTransaction(DirectWeightEdits)
4191 Если (bShouldTransact)
4193   Объявляет — const FText TransactionLabel = LOCTEXT("EditWeightChange", "Edit skin weights directly.");
4194   Вызывает EndChange(TransactionLabel)
```

<a id="sym-670346"></a>

## USkinWeightsPaintTool::PruneWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4198 · function

```
void USkinWeightsPaintTool::PruneWeights(float Threshold,const TArray<BoneIndex> & BonesToPrune)
```

AST · строки 4198–4265

```
4200 Если (!ShouldProceedWithAllBonesUnlocked())
4202   Завершает вызов без значения
4206 Объявляет — FMultiBoneWeightEdits WeightEditsFromPrune;
4207 Объявляет — const TArray<VertexIndex>& VerticesToPrune = MeshSelector->GetSelectedVertices();
4208 Перебор — for (const VertexIndex VertexID : VerticesToPrune)
4210   Объявляет — const VertexWeights& VertexWeights = Weights.CurrentWeights[VertexID];
4213   Объявляет — TArray<BoneIndex, TInlineAllocator<UE::AnimationCore::MaxInlineBoneWeightCount>> PrunedBones;
4214   Перебор — for (const FVertexBoneWeight& BoneWeight : VertexWeights)
4216     Если (BoneWeight.Weight < Threshold || BonesToPrune.Contains(BoneWeight.BoneID))
4218       Вызывает PrunedBones.Add(BoneWeight.BoneID)
4219       Объявляет — constexpr float NewWeight = 0.f;
4220       Объявляет — constexpr bool bPruneInfluence = true;
4221       Вызывает WeightEditsFromPrune.MergeSingleEdit(BoneWeight.BoneID, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4225   Объявляет — const int32 NumSurviving = VertexWeights.Num() - PrunedBones.Num();
4226   Если (NumSurviving == 0)
4229     Объявляет — constexpr BoneIndex RootBoneIndex = 0;
4230     Объявляет — constexpr bool bPruneInfluence = false;
4231     Объявляет — constexpr float NewWeight = 1.f;
4232     Вызывает WeightEditsFromPrune.MergeSingleEdit(RootBoneIndex, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4234   Иначе
4236     Объявляет — float TotalWeight = 0.f;
4237     Перебор — for (const FVertexBoneWeight& BoneWeight : VertexWeights)
4239       Если (!PrunedBones.Contains(BoneWeight.BoneID))
4241         Обновляет TotalWeight операцией += с BoneWeight.Weight
4246     Объявляет — const bool bNoOtherWeights = FMath::IsNearlyEqual(TotalWeight, 0.f);
4247     Объявляет — const float EvenlySplitWeight = 1.0f / NumSurviving;
4249     Перебор — for (const FVertexBoneWeight& BoneWeight : VertexWeights)
4251       Если (PrunedBones.Contains(BoneWeight.BoneID))
4253         Переходит к следующей итерации — continue;
4255       Объявляет — constexpr bool bPruneInfluence = false;
4256       Объявляет — const float NewWeight = bNoOtherWeights ? EvenlySplitWeight : BoneWeight.Weight / TotalWeight;
4257       Вызывает WeightEditsFromPrune.MergeSingleEdit(BoneWeight.BoneID, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4263 Объявляет — const FText TransactionLabel = LOCTEXT("PruneWeightValuesChange", "Prune skin weights.");
4264 Вызывает ApplyWeightEditsAsTransaction(WeightEditsFromPrune, TransactionLabel)
```

<a id="sym-670347"></a>

## USkinWeightsPaintTool::AverageWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4267 · function

```
void USkinWeightsPaintTool::AverageWeights(const float Strength)
```

AST · строки 4267–4363

```
4270 Если (FMath::IsNearlyEqual(Strength, 0.0f))
4272   Завершает вызов без значения
4276 Объявляет — const TArray<VertexIndex>& VerticesToAverage = MeshSelector->GetSelectedVertices();
4277 Объявляет — TMap<BoneIndex, float> AccumulatedWeights;
4278 Вызывает AccumulateWeights(Weights.PreChangeWeights, VerticesToAverage, GetFinalLockedBoneIndices(), AccumulatedWeights)
4280 Объявляет — FMultiBoneWeightEdits WeightEditsFromAveraging;
4281 Перебор — for (const VertexIndex VertexID : VerticesToAverage)
4283   Объявляет — float TotalLockedWeight = 0.0f;
4284   Объявляет — int32 NumLockedBones = 0;
4285   Вызывает GetLockedWeight(Weights.PreChangeWeights, VertexID, GetFinalLockedBoneIndices(), TotalLockedWeight, NumLockedBones)
4287   Объявляет — TMap<BoneIndex, float> AveragedWeights = AccumulatedWeights;
4288   Вызывает TruncateWeightMap(AveragedWeights, NumLockedBones)
4289   Вызывает NormalizeWeightMap(AveragedWeights, 1.f - TotalLockedWeight)
4292   Если (FMath::IsNearlyEqual(Strength, 1.0f))
4295     Перебор — for (const FVertexBoneWeight& BoneWeight : Weights.PreChangeWeights[VertexID])
4297       Если (!AveragedWeights.Contains(BoneWeight.BoneID) && !GetFinalLockedBoneIndices().Contains(BoneWeight.BoneID))
4299         Объявляет — constexpr bool bPruneInfluence = false;
4300         Объявляет — constexpr float NewWeight = 0.f;
4301         Вызывает WeightEditsFromAveraging.MergeSingleEdit(BoneWeight.BoneID, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4306     Перебор — for (const TTuple<BoneIndex, float>& AveragedWeight : AveragedWeights)
4308       Объявляет — const BoneIndex IndexOfBone = AveragedWeight.Key;
4309       Объявляет — constexpr bool bPruneInfluence = false;
4310       Объявляет — const float NewWeight = AveragedWeight.Value;
4311       Вызывает WeightEditsFromAveraging.MergeSingleEdit(IndexOfBone, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4314   Иначе
4317     Объявляет — const float OldWeightStrength = 1.0f - Strength;
4318     Объявляет — const float NewWeightStrength = Strength;
4321     Объявляет — TMap<BoneIndex, float> BlendedWeights;
4324     Перебор — for (const FVertexBoneWeight& BoneWeight : Weights.PreChangeWeights[VertexID])
4326       Если (!GetFinalLockedBoneIndices().Contains(BoneWeight.BoneID))
4328         Вызывает BlendedWeights.Add(BoneWeight.BoneID, BoneWeight.Weight * OldWeightStrength)
4333     Перебор — for (const TTuple<BoneIndex, float>& AveragedWeight : AveragedWeights)
4335       Если (BlendedWeights.Contains(AveragedWeight.Key))
4337         Обновляет BlendedWeights[AveragedWeight.Key] операцией += с AveragedWeight.Value * NewWeightStrength
4339       Иначе
4341         Вызывает BlendedWeights.Add(AveragedWeight.Key, AveragedWeight.Value * NewWeightStrength)
4346     Вызывает TruncateWeightMap(BlendedWeights, NumLockedBones)
4347     Вызывает NormalizeWeightMap(BlendedWeights, 1.0f - TotalLockedWeight)
4350     Перебор — for (const TTuple<BoneIndex, float>& BlendedWeight : BlendedWeights)
4352       Объявляет — const BoneIndex BoneID = BlendedWeight.Key;
4353       Объявляет — constexpr bool bPruneInfluence = false;
4354       Объявляет — const float NewWeight = BlendedWeight.Value;
4355       Вызывает WeightEditsFromAveraging.MergeSingleEdit(BoneID, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4361 Объявляет — const FText TransactionLabel = LOCTEXT("AverageWeightValuesChange", "Average skin weights.");
4362 Вызывает ApplyWeightEditsAsTransaction(WeightEditsFromAveraging, TransactionLabel)
```

<a id="sym-670348"></a>

## USkinWeightsPaintTool::NormalizeWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4365 · function

```
void USkinWeightsPaintTool::NormalizeWeights()
```

AST · строки 4365–4391

```
4368 Объявляет — FMultiBoneWeightEdits WeightEditsFromNormalization;
4369 Объявляет — const TArray<VertexIndex> VerticesToNormalize = MeshSelector->GetSelectedVertices();
4370 Перебор — for (const VertexIndex VertexID : VerticesToNormalize)
4372   Объявляет — const VertexWeights& VertexWeights = Weights.CurrentWeights[VertexID];
4373   Если (VertexWeights.IsEmpty())
4376     Объявляет — constexpr BoneIndex RootBoneIndex = 0;
4377     Объявляет — constexpr float FullWeight = 1.f;
4378     Вызывает Weights.CreateWeightEditForVertex(RootBoneIndex, VertexID, FullWeight,WeightEditsFromNormalization)
4380   Иначе
4383     Объявляет — const FVertexBoneWeight& BoneWeight = VertexWeights[0];
4384     Вызывает Weights.CreateWeightEditForVertex(BoneWeight.BoneID, VertexID, BoneWeight.Weight,WeightEditsFromNormalization)
4389 Объявляет — const FText TransactionLabel = LOCTEXT("NormalizeWeightValuesChange", "Normalize skin weights.");
4390 Вызывает ApplyWeightEditsAsTransaction(WeightEditsFromNormalization, TransactionLabel)
```

<a id="sym-670349"></a>

## USkinWeightsPaintTool::HammerWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4393 · function

```
void USkinWeightsPaintTool::HammerWeights()
```

AST · строки 4393–4470

```
4396 Объявляет — const TArray<VertexIndex> SelectedVerts = MeshSelector->GetSelectedVertices();
4397 Если (SelectedVerts.IsEmpty())
4399   Завершает вызов без значения
4402 Если (!ShouldProceedWithAllBonesUnlocked())
4404   Завершает вызов без значения
4408 Вызывает Weights.Deformer.SetToRefPose(this)
4411 Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetMesh();
4412 Объявляет — TSet<int32> SurroundingVertices;
4413 Перебор — for (const int32 SelectedVertex : SelectedVerts)
4415   Перебор — for (const int32 NeighborIndex : Mesh->VtxVerticesItr(SelectedVertex))
4417     Если (!SelectedVerts.Contains(NeighborIndex))
4419       Вызывает SurroundingVertices.Add(NeighborIndex)
4425 Объявляет — UE::Geometry::TMeshDijkstra<FDynamicMesh3> PathFinder(Mesh);
4426 Объявляет — TArray<UE::Geometry::TMeshDijkstra<FDynamicMesh3>::FSeedPoint> SeedPoints;
4427 Перебор — for (const int32 SurroundingVertex : SurroundingVertices)
4429   Вызывает SeedPoints.Add({ SurroundingVertex, SurroundingVertex, 0 })
4431 Вызывает PathFinder.ComputeToMaxDistance(SeedPoints, TNumericLimits<double>::Max())
4434 Объявляет — FMultiBoneWeightEdits HammerWeightEdits;
4437 Объявляет — TArray<int32> VertexPath;
4438 Перебор — for (const int32 SelectedVertex : SelectedVerts)
4441   Если (!PathFinder.FindPathToNearestSeed(SelectedVertex, VertexPath))
4443     Переходит к следующей итерации — continue;
4445   Объявляет — const int32 ClosestVertex = VertexPath.Last();
4448   Перебор — for (const FVertexBoneWeight& BoneWeight : Weights.PreChangeWeights[SelectedVertex])
4450     Объявляет — constexpr float NewWeight = 0.f;
4451     Объявляет — constexpr bool bPruneInfluence = true;
4452     Вызывает HammerWeightEdits.MergeSingleEdit(BoneWeight.BoneID, SelectedVertex, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4456   Перебор — for (const FVertexBoneWeight& BoneWeight : Weights.PreChangeWeights[ClosestVertex])
4458     Объявляет — const float NewWeight = BoneWeight.Weight;
4459     Объявляет — constexpr bool bPruneInfluence = false;
4460     Вызывает HammerWeightEdits.MergeSingleEdit(BoneWeight.BoneID, SelectedVertex, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4465 Объявляет — const FText TransactionLabel = LOCTEXT("HammerWeightsChange", "Hammer skin weights.");
4466 Вызывает ApplyWeightEditsAsTransaction(HammerWeightEdits, TransactionLabel)
4469 Вызывает Weights.Deformer.SetAllVerticesToBeUpdated()
```

<a id="sym-670350"></a>

## USkinWeightsPaintTool::ClampInfluences

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4472 · function

```
void USkinWeightsPaintTool::ClampInfluences(const int32 MaxInfluences)
```

AST · строки 4472–4548

```
4474 Если (!ensure(MaxInfluences >= 1))
4476   Завершает вызов без значения
4480 Объявляет — const TArray<VertexIndex>& VerticesToClamp = MeshSelector->GetSelectedVertices();
4481 Если (VerticesToClamp.IsEmpty())
4483   Объявляет — const FText NotificationText = FText::FromString(TEXT("No vertices were selected. No weights were clamped."));
4484   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
4485   Завершает вызов без значения
4488 Если (!ShouldProceedWithAllBonesUnlocked())
4490   Завершает вызов без значения
4494 Объявляет — FMultiBoneWeightEdits ClampedWeightEdits;
4497 Перебор — for (const VertexIndex VertexID : VerticesToClamp)
4499   Если (Weights.PreChangeWeights[VertexID].Num() <= MaxInfluences)
4501     Переходит к следующей итерации — continue;
4504   Объявляет — VertexWeights WeightsToClamp = Weights.PreChangeWeights[VertexID];
4507   Вызывает Algo::Sort(WeightsToClamp, [](const FVertexBoneWeight& A, const FVertexBoneWeight& B) { return A.Weight > B.Weight; })
4512   Вызывает WeightsToClamp.SetNum(MaxInfluences)
4515   Объявляет — float TotalWeight = 0.f;
4516   Перебор — for (const FVertexBoneWeight& VertexWeight : WeightsToClamp)
4518     Обновляет TotalWeight операцией += с VertexWeight.Weight
4520   Перебор — for (FVertexBoneWeight& VertexWeight : WeightsToClamp)
4522     Обновляет VertexWeight.Weight операцией /= с TotalWeight > SMALL_NUMBER ? TotalWeight : 1.f
4526   Перебор — for (const FVertexBoneWeight& BoneWeight : Weights.PreChangeWeights[VertexID])
4528     Объявляет — constexpr float NewWeight = 0.f;
4529     Объявляет — constexpr bool bPruneInfluence = true;
4530     Вызывает ClampedWeightEdits.MergeSingleEdit(BoneWeight.BoneID, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4534   Перебор — for (const FVertexBoneWeight& ClampedBoneWeight : WeightsToClamp)
4536     Объявляет — const float NewWeight = ClampedBoneWeight.Weight;
4537     Объявляет — constexpr bool bPruneInfluence = false;
4538     Вызывает ClampedWeightEdits.MergeSingleEdit(ClampedBoneWeight.BoneID, VertexID, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4543 Объявляет — const FText TransactionLabel = LOCTEXT("ClampInfluencesChange", "Clamped influences.");
4544 Вызывает ApplyWeightEditsAsTransaction(ClampedWeightEdits, TransactionLabel)
4547 Вызывает Weights.Deformer.SetAllVerticesToBeUpdated()
```

<a id="sym-670351"></a>

## USkinWeightsPaintTool::ClampInfluences::__anon352ad0f92102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4508 · function

```
USkinWeightsPaintTool::ClampInfluences::__anon352ad0f92102(const FVertexBoneWeight& A, const FVertexBoneWeight& B)
```

Лямбда AST · строки 4508–4510

```
4507 Захват лямбды — []
4509 Возвращает A.Weight > B.Weight
```

<a id="sym-670352"></a>

## USkinWeightsPaintTool::CopyWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4552 · function

```
void USkinWeightsPaintTool::CopyWeights()
```

AST · строки 4552–4597

```
4555 Объявляет — const TArray<VertexIndex>& VerticesToCopy = MeshSelector->GetSelectedVertices();
4556 Если (VerticesToCopy.IsEmpty())
4558   Объявляет — const FText NotificationText = FText::FromString(TEXT("No vertices were selected. No weights were copied to the clipboard."));
4559   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
4560   Завершает вызов без значения
4564 Объявляет — TMap<BoneIndex, float> WeightsToCopy;
4565 Вызывает AccumulateWeights(Weights.PreChangeWeights, VerticesToCopy, {}, WeightsToCopy)
4566 Вызывает TruncateWeightMap(WeightsToCopy)
4567 Вызывает NormalizeWeightMap(WeightsToCopy)
4574 Объявляет — TArray<TSharedPtr<FJsonValue>> JSONArray;
4575 Перебор — for (const TPair<BoneIndex, float>& BoneWeight : WeightsToCopy)
4577   Объявляет — TSharedPtr<FJsonObject> WeightJSON = MakeShared<FJsonObject>();
4578   Вызывает WeightJSON->SetStringField(TEXT("BoneName"), GetBoneNameFromIndex(BoneWeight.Key).ToString())
4579   Вызывает WeightJSON->SetNumberField(TEXT("Weight"), BoneWeight.Value)
4580   Вызывает JSONArray.Add(MakeShared<FJsonValueObject>(WeightJSON))
4584 Объявляет — FString JSONString;
4585 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&JSONString);
4586 Вызывает FJsonSerializer::Serialize(JSONArray, Writer)
4589 Объявляет — const FString ClipboardString = CopyPasteWeightsIdentifier + JSONString;
4592 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
4595 Объявляет — const FText NotificationText = FText::FromString("Copied weights to clipboard.");
4596 Вызывает ShowEditorMessage(ELogVerbosity::Log, NotificationText)
```

<a id="sym-670353"></a>

## USkinWeightsPaintTool::PasteWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4599 · function

```
void USkinWeightsPaintTool::PasteWeights()
```

AST · строки 4599–4716

```
4601 Объявляет — const TArray<VertexIndex>& VerticesToPasteOn = MeshSelector->GetSelectedVertices();
4602 Если (VerticesToPasteOn.IsEmpty())
4604   Объявляет — const FText NotificationText = FText::FromString("No vertices were selected. No weights were pasted.");
4605   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
4606   Завершает вызов без значения
4610 Объявляет — FString ClipboardContent;
4611 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
4612 Если (!ClipboardContent.StartsWith(CopyPasteWeightsIdentifier))
4614   Объявляет — const FText NotificationText = FText::FromString("Failed to paste vertex weights from clipboard. Expected header not found.");
4615   Вызывает ShowEditorMessage(ELogVerbosity::Fatal, NotificationText)
4616   Завершает вызов без значения
4619 Если (!ShouldProceedWithAllBonesUnlocked())
4621   Завершает вызов без значения
4625 Объявляет — TMap<BoneIndex, float> LoadedWeights;
4626 Объявляет — const FString JsonString = ClipboardContent.RightChop(CopyPasteWeightsIdentifier.Len());
4627 Объявляет — TSharedPtr<FJsonValue> JsonParsed;
4628 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonString);
4629 Объявляет — bool bFoundImproperlyFormattedData = false;
4630 Объявляет — bool bFoundNonExistantBone = false;
4631 Если (FJsonSerializer::Deserialize(Reader, JsonParsed) && JsonParsed.IsValid())
4633   Объявляет — TArray<TSharedPtr<FJsonValue>> JsonArray = JsonParsed->AsArray();
4634   Перебор — for (const TSharedPtr<FJsonValue>& JsonValue : JsonArray)
4636     Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonValue->AsObject();
4637     Если (!JsonObject.IsValid())
4639       Переходит к следующей итерации — continue;
4641     Объявляет — FString NameString;
4642     Объявляет — double ValueAsDouble;
4643     Если (!(JsonObject->TryGetStringField(TEXT("BoneName"), NameString) && JsonObject->TryGetNumberField(TEXT("Weight"), ValueAsDouble)))
4645       Записывает в bFoundImproperlyFormattedData значение true
4646       Переходит к следующей итерации — continue;
4649     Объявляет — BoneIndex IndexOfBone = GetBoneIndexFromName(FName(NameString));
4650     Объявляет — float Weight = ValueAsDouble;
4651     Если (IndexOfBone == INDEX_NONE)
4653       Записывает в bFoundNonExistantBone значение true
4654       Вызывает UE_LOGF(LogMeshModelingToolsEditor, Warning, "Pasted weights referenced a missing bone: %ls", *NameString)
4655       Переходит к следующей итерации — continue;
4659     Вызывает LoadedWeights.Add(IndexOfBone, Weight)
4663 Если (bFoundNonExistantBone)
4665   Объявляет — const FText NotificationText = FText::FromString("Pasted weights referenced a missing bone. See output for details.");
4666   Вызывает ShowEditorMessage(ELogVerbosity::Warning, NotificationText)
4669 Если (bFoundImproperlyFormattedData)
4671   Объявляет — const FText NotificationText = FText::FromString("Found improperly formatted data while pasting weights from clipboard. Expected array of (BoneName,Weight) pairs.");
4672   Вызывает ShowEditorMessage(ELogVerbosity::Warning, NotificationText)
4675 Если (LoadedWeights.IsEmpty())
4677   Объявляет — const FText NotificationText = FText::FromString("No weights were loaded from the clipboard. Paste aborted.");
4678   Вызывает ShowEditorMessage(ELogVerbosity::Fatal, NotificationText)
4679   Завершает вызов без значения
4683 Вызывает TruncateWeightMap(LoadedWeights)
4684 Вызывает NormalizeWeightMap(LoadedWeights)
4687 Объявляет — FMultiBoneWeightEdits PasteWeightEdits;
4688 Перебор — for (const int32 SelectedVertex : VerticesToPasteOn)
4691   Перебор — for (const FVertexBoneWeight& BoneWeight : Weights.PreChangeWeights[SelectedVertex])
4694     Объявляет — constexpr bool bPruneInfluence = true;
4695     Объявляет — constexpr float ZeroWeight = 0.f;
4696     Вызывает PasteWeightEdits.MergeSingleEdit(BoneWeight.BoneID, SelectedVertex, ZeroWeight, bPruneInfluence, Weights.PreChangeWeights)
4700   Перебор — for (const TPair<BoneIndex, float>& LoadedWeight : LoadedWeights)
4702     Объявляет — const BoneIndex BoneID = LoadedWeight.Key;
4703     Объявляет — const float NewWeight = LoadedWeight.Value;
4704     Объявляет — constexpr bool bPruneInfluence = false;
4705     Вызывает PasteWeightEdits.MergeSingleEdit(BoneID, SelectedVertex, NewWeight, bPruneInfluence, Weights.PreChangeWeights)
4710 Объявляет — const FText TransactionLabel = LOCTEXT("PasteWeightsChange", "Paste skin weights.");
4711 Вызывает ApplyWeightEditsAsTransaction(PasteWeightEdits, TransactionLabel)
4714 Объявляет — const FText NotificationText = FText::FromString("Pasted weights.");
4715 Вызывает ShowEditorMessage(ELogVerbosity::Log, NotificationText)
```

<a id="sym-670354"></a>

## USkinWeightsPaintTool::TruncateWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4718 · function

```
void USkinWeightsPaintTool::TruncateWeightMap(TMap<BoneIndex,float> & InOutWeights,int32 NumLockedBones)
```

AST · строки 4718–4739

```
4721 Вызывает InOutWeights.ValueSort([](const float& A, const float& B) { return A > B; })
4727 Объявляет — int32 Index = 0;
4728 Цикл — for (TMap<BoneIndex, float>::TIterator It(InOutWeights); It; ++It)
4730   Если (Index >= MAX_TOTAL_INFLUENCES - NumLockedBones)
4732     Вызывает It.RemoveCurrent()
4734   Иначе
4736     Операция — ++Index
```

<a id="sym-670355"></a>

## USkinWeightsPaintTool::TruncateWeightMap::__anon352ad0f92202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4722 · function

```
USkinWeightsPaintTool::TruncateWeightMap::__anon352ad0f92202(const float& A, const float& B)
```

Лямбда AST · строки 4722–4724

```
4721 Захват лямбды — []
4723 Возвращает A > B
```

<a id="sym-670356"></a>

## USkinWeightsPaintTool::NormalizeWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4741 · function

```
void USkinWeightsPaintTool::NormalizeWeightMap(TMap<BoneIndex,float> & InOutWeights,float ExpectedSum)
```

AST · строки 4741–4755

```
4744 Объявляет — float TotalWeight = 0.f;
4745 Перебор — for (const TTuple<BoneIndex, float>& Weight : InOutWeights)
4747   Обновляет TotalWeight операцией += с Weight.Value
4750 Перебор — for (TTuple<BoneIndex, float>& Weight : InOutWeights)
4752   Обновляет Weight.Value операцией /= с TotalWeight > SMALL_NUMBER ? TotalWeight : 1.f
4753   Обновляет Weight.Value операцией *= с ExpectedSum
```

<a id="sym-670357"></a>

## USkinWeightsPaintTool::AccumulateWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4757 · function

```
void USkinWeightsPaintTool::AccumulateWeights(const TArray<SkinPaintTool::VertexWeights> & AllWeights,const TArray<VertexIndex> & VerticesToAccumulate,const TSet<BoneIndex> & ExcludedBones,TMap<BoneIndex,float> & OutAccumulatedWeights)
```

AST · строки 4757–4774

```
4763 Перебор — for (const VertexIndex VertexID : VerticesToAccumulate)
4765   Перебор — for (const FVertexBoneWeight& BoneWeight : AllWeights[VertexID])
4767     Если (!ExcludedBones.Contains(BoneWeight.BoneID))
4769       Объявляет — float& AccumulatedWeight = OutAccumulatedWeights.FindOrAdd(BoneWeight.BoneID);
4770       Обновляет AccumulatedWeight операцией += с BoneWeight.Weight
```

<a id="sym-670358"></a>

## USkinWeightsPaintTool::GetLockedWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4776 · function

```
void USkinWeightsPaintTool::GetLockedWeight(const TArray<VertexWeights> & AllWeights,VertexIndex InVertexID,const TSet<BoneIndex> & LockedBones,float & OutTotalLockedWeight,int32 & OutNumLockedBones)
```

AST · строки 4776–4794

```
4783 Записывает в OutTotalLockedWeight значение 0
4784 Записывает в OutNumLockedBones значение 0
4786 Перебор — for (const FVertexBoneWeight& BoneWeight : AllWeights[InVertexID])
4788   Если (LockedBones.Contains(BoneWeight.BoneID))
4790     Обновляет OutTotalLockedWeight операцией += с BoneWeight.Weight
4791     Операция — OutNumLockedBones++
```

<a id="sym-670359"></a>

## USkinWeightsPaintTool::HandleSkeletalMeshModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4796 · function

```
void USkinWeightsPaintTool::HandleSkeletalMeshModified(const TArray<FName> & InBoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 4796–4831

```
4798 Выбор ветви — switch (InNotifyType)
4800   Ветка ESkeletalMeshNotifyType::BonesAdded
4801     Выходит из ближайшего цикла или switch — break;
4802   Ветка ESkeletalMeshNotifyType::BonesRemoved
4803     Выходит из ближайшего цикла или switch — break;
4804   Ветка ESkeletalMeshNotifyType::BonesMoved
4807     Вызывает Weights.Deformer.SetAllVerticesToBeUpdated()
4808     Выходит из ближайшего цикла или switch — break;
4810   Ветка ESkeletalMeshNotifyType::BonesSelected
4813     Записывает в SelectedBoneNames значение InBoneNames
4814     Записывает в PendingCurrentBone значение InBoneNames.IsEmpty() ? NAME_None : InBoneNames[0]
4817     Вызывает SelectedBoneIndices.Reset()
4818     Перебор — for (const FName SelectedBoneName : SelectedBoneNames)
4820       Вызывает SelectedBoneIndices.Add(GetBoneIndexFromName(SelectedBoneName))
4823     Выходит из ближайшего цикла или switch — break;
4824   Ветка ESkeletalMeshNotifyType::BonesRenamed
4825     Выходит из ближайшего цикла или switch — break;
4826   Ветка ESkeletalMeshNotifyType::HierarchyChanged
4827     Выходит из ближайшего цикла или switch — break;
4828   Ветка default
4829     Вызывает checkNoEntry()
```

<a id="sym-670360"></a>

## USkinWeightsPaintTool::GetCustomSkeletonTreeWidget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4833 · function

```
TSharedPtr<SWidget> USkinWeightsPaintTool::GetCustomSkeletonTreeWidget(TSharedPtr<ISkeletalMeshEditorBinding> EditorBinding)
```

AST · строки 4833–4918

```
4835 Если (!SkeletonReader)
4837   Возвращает nullptr
4840 Объявляет — FRefSkeletonTreeDelegates Delegates;
4841 Вызывает Delegates.OnGetRowWidget.BindUObject(this,&USkinWeightsPaintTool::OnGetLockWidget)
4842 Вызывает Delegates.OnExtendCommandList.BindLambda([this]( TSharedPtr<FUICommandList> InOutCommandList) { FSkinWeightsPaintToolCommands Commands = FSkinWeightsPaintToolCommands::Get(); InOutCommandList->MapAction( Commands.IsolateSelectedBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::IsolateSelectedBones), FCanExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::HasSelectedBone)); InOutCommandList->MapAction( Commands.ToggleSelectedBonesLockState, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::ToggleSelectedBonesLockState), FCanExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::HasSelectedBone)); InOutCommandList->MapAction( Commands.LockSelectedBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::SetLockSelectedBones, true), FCanExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::HasSelectedBone)); InOutCommandList->MapAction( Commands.UnlockSelectedBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::SetLockSelectedBones, false), FCanExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::HasSelectedBone)); InOutCommandList->MapAction( Commands.LockAllBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::SetLockAllBones, true)); InOutCommandList->MapAction( Commands.UnlockAllBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::SetLockAllBones, false)); InOutCommandList->MapAction( Commands.BypassLocks, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::ToggleBypassLocks), FCanExecuteAction(), FIsActionChecked::CreateUObject(this, &USkinWeightsPaintTool::IsBypassingAllLocks)); })
4868 Вызывает Delegates.OnExtendContextMenu.BindLambda([](FMenuBuilder& MenuBuilder) { FSkinWeightsPaintToolCommands Commands = FSkinWeightsPaintToolCommands::Get(); MenuBuilder.BeginSection("Common", LOCTEXT("CommonSection", "Common")); { MenuBuilder.AddMenuEntry(Commands.IsolateSelectedBones); MenuBuilder.AddMenuEntry(Commands.ToggleSelectedBonesLockState); } MenuBuilder.EndSection(); MenuBuilder.BeginSection("Lock", LOCTEXT("LockSection", "Lock")); { MenuBuilder.AddMenuEntry(Commands.LockSelectedBones); MenuBuilder.AddMenuEntry(Commands.LockAllBones); } MenuBuilder.EndSection(); MenuBuilder.BeginSection("Unlock", LOCTEXT("UnlockSection", "Unlock")); { MenuBuilder.AddMenuEntry(Commands.UnlockSelectedBones); MenuBuilder.AddMenuEntry(Commands.UnlockAllBones); } MenuBuilder.EndSection(); MenuBuilder.BeginSection("Bypass", LOCTEXT("BypassSection", "Bypass")); { MenuBuilder.AddMenuEntry(Commands.BypassLocks); } MenuBuilder.EndSection(); return true; })
4904 Записывает в ToolSkeletonTree значение SNew(SReferenceSkeletonTree) .Modifier(SkeletonReader) .Delegates(Delegates)
4909 Вызывает SkeletonTreeNotifierBindScope.Reset( new FSkeletalMeshNotifierBindScope( EditorBinding->GetNotifier(), ToolSkeletonTree->GetNotifier()))
4914 Объявляет — TArray<FName> SelectedBones = EditorBinding->GetSelectedBones();
4915 Вызывает ToolSkeletonTree->GetNotifier()->HandleNotification(SelectedBones, ESkeletalMeshNotifyType::BonesSelected)
4917 Возвращает ToolSkeletonTree
```

<a id="sym-670361"></a>

## USkinWeightsPaintTool::GetCustomSkeletonTreeWidget::__anon352ad0f92302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4843 · function

```
USkinWeightsPaintTool::GetCustomSkeletonTreeWidget::__anon352ad0f92302( TSharedPtr<FUICommandList> InOutCommandList)
```

Лямбда AST · строки 4843–4867

```
4842 Захват лямбды — [this]
4844 Объявляет — FSkinWeightsPaintToolCommands Commands = FSkinWeightsPaintToolCommands::Get();
4845 Вызывает InOutCommandList->MapAction( Commands.IsolateSelectedBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::IsolateSelectedBones), FCanExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::HasSelectedBone))
4849 Вызывает InOutCommandList->MapAction( Commands.ToggleSelectedBonesLockState, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::ToggleSelectedBonesLockState), FCanExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::HasSelectedBone))
4853 Вызывает InOutCommandList->MapAction( Commands.LockSelectedBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::SetLockSelectedBones, true), FCanExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::HasSelectedBone))
4856 Вызывает InOutCommandList->MapAction( Commands.UnlockSelectedBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::SetLockSelectedBones, false), FCanExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::HasSelectedBone))
4860 Вызывает InOutCommandList->MapAction( Commands.LockAllBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::SetLockAllBones, true))
4861 Вызывает InOutCommandList->MapAction( Commands.UnlockAllBones, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::SetLockAllBones, false))
4863 Вызывает InOutCommandList->MapAction( Commands.BypassLocks, FExecuteAction::CreateUObject(this, &USkinWeightsPaintTool::ToggleBypassLocks), FCanExecuteAction(), FIsActionChecked::CreateUObject(this, &USkinWeightsPaintTool::IsBypassingAllLocks))
```

<a id="sym-670362"></a>

## USkinWeightsPaintTool::GetCustomSkeletonTreeWidget::__anon352ad0f92402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4869 · function

```
USkinWeightsPaintTool::GetCustomSkeletonTreeWidget::__anon352ad0f92402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 4869–4902

```
4868 Захват лямбды — []
4870 Объявляет — FSkinWeightsPaintToolCommands Commands = FSkinWeightsPaintToolCommands::Get();
4874 Вызывает MenuBuilder.BeginSection("Common", LOCTEXT("CommonSection", "Common"))
4876 Вызывает MenuBuilder.AddMenuEntry(Commands.IsolateSelectedBones)
4877 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleSelectedBonesLockState)
4879 Вызывает MenuBuilder.EndSection()
4881 Вызывает MenuBuilder.BeginSection("Lock", LOCTEXT("LockSection", "Lock"))
4883 Вызывает MenuBuilder.AddMenuEntry(Commands.LockSelectedBones)
4884 Вызывает MenuBuilder.AddMenuEntry(Commands.LockAllBones)
4886 Вызывает MenuBuilder.EndSection()
4888 Вызывает MenuBuilder.BeginSection("Unlock", LOCTEXT("UnlockSection", "Unlock"))
4890 Вызывает MenuBuilder.AddMenuEntry(Commands.UnlockSelectedBones)
4891 Вызывает MenuBuilder.AddMenuEntry(Commands.UnlockAllBones)
4893 Вызывает MenuBuilder.EndSection()
4895 Вызывает MenuBuilder.BeginSection("Bypass", LOCTEXT("BypassSection", "Bypass"))
4897 Вызывает MenuBuilder.AddMenuEntry(Commands.BypassLocks)
4899 Вызывает MenuBuilder.EndSection()
4901 Возвращает true
```

<a id="sym-670363"></a>

## USkinWeightsPaintTool::OnGetLockWidget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4920 · function

```
TSharedRef<SWidget> USkinWeightsPaintTool::OnGetLockWidget(FName BoneName)
```

AST · строки 4920–4990

```
4922 Объявляет — int32 BoneIndex = GetBoneIndexFromName(BoneName);
4924 Объявляет — auto GetColorAndOpacity = [this, BoneIndex] () { const bool bIsLockByUser = GetRawLockedBoneIndices().Contains(BoneIndex); const bool bIsHovered = LockButtons[BoneIndex]->IsHovered(); FLinearColor OutColor = FLinearColor::White; if (IsBypassingAllLocks()) { OutColor = FLinearColor::Green; } float Opacity = 0.0f; if (bIsLockByUser) { // Directly active, full opacity Opacity = 1.0f; } else if (bIsHovered) { // Mouse is over widget and it is not directly active. Opacity = .8f; } else { // Not active in any way and mouse is not over widget or item. Opacity = 0.1f; } OutColor.A = Opacity; return OutColor; };
4956 Объявляет — TSharedPtr<SButton> LockButton = SNew(SButton) .IsFocusable(false) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ButtonColorAndOpacity_Lambda(GetColorAndOpacity) .OnClicked_Lambda([this, BoneIndex]() { if (LockedBoneIndices.Contains(BoneIndex)) { SetLockBone(BoneIndex, false); } else { SetLockBone(BoneIndex, true); } return FReply::Handled(); }) .ContentPadding(1.f) .ToolTipText(LOCTEXT("BoneWeightLockToolTip", "Skin weights for locked bones cannot be changed")) [ SNew(SImage) .ColorAndOpacity_Lambda(GetColorAndOpacity) .Image_Lambda([this]() { if (bBypassLocks) { return FAppStyle::GetBrush("Icons.Unlock"); } return FAppStyle::GetBrush("Icons.Lock"); }) ];
4987 Вызывает LockButtons.Emplace(BoneIndex, LockButton)
4989 Возвращает LockButton.ToSharedRef()
```

<a id="sym-670364"></a>

## USkinWeightsPaintTool::OnGetLockWidget::__anon352ad0f92502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4925 · function

```
USkinWeightsPaintTool::OnGetLockWidget::__anon352ad0f92502()
```

Лямбда AST · строки 4925–4954

```
4924 Захват лямбды — [this, BoneIndex]
4926 Объявляет — const bool bIsLockByUser = GetRawLockedBoneIndices().Contains(BoneIndex);
4927 Объявляет — const bool bIsHovered = LockButtons[BoneIndex]->IsHovered();
4929 Объявляет — FLinearColor OutColor = FLinearColor::White;
4930 Если (IsBypassingAllLocks())
4932   Записывает в OutColor значение FLinearColor::Green
4935 Объявляет — float Opacity = 0.0f;
4937 Если (bIsLockByUser)
4940   Записывает в Opacity значение 1.0f
4942 Иначе
4942   Если (bIsHovered)
4945     Записывает в Opacity значение .8f
4947   Иначе
4950     Записывает в Opacity значение 0.1f
4952 Записывает в OutColor.A значение Opacity
4953 Возвращает OutColor
```

<a id="sym-670365"></a>

## USkinWeightsPaintTool::OnGetLockWidget::__anon352ad0f92602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4961 · function

```
USkinWeightsPaintTool::OnGetLockWidget::__anon352ad0f92602()
```

Лямбда AST · строки 4961–4971

```
4960 Захват лямбды — [this, BoneIndex]
4962 Если (LockedBoneIndices.Contains(BoneIndex))
4964   Вызывает SetLockBone(BoneIndex, false)
4966 Иначе
4968   Вызывает SetLockBone(BoneIndex, true)
4970 Возвращает FReply::Handled()
```

<a id="sym-670366"></a>

## USkinWeightsPaintTool::OnGetLockWidget::__anon352ad0f92702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4978 · function

```
USkinWeightsPaintTool::OnGetLockWidget::__anon352ad0f92702()
```

Лямбда AST · строки 4978–4984

```
4977 Захват лямбды — [this]
4979 Если (bBypassLocks)
4981   Возвращает FAppStyle::GetBrush("Icons.Unlock")
4983 Возвращает FAppStyle::GetBrush("Icons.Lock")
```

<a id="sym-670367"></a>

## USkinWeightsPaintTool::SetLockAllBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 4992 · function

```
void USkinWeightsPaintTool::SetLockAllBones(bool bLock)
```

AST · строки 4992–5002

```
4994 Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(Target);
4995 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletonProvider->GetSkeleton();
4996 Объявляет — int32 NumBones = RefSkeleton.GetRawBoneNum();
4998 Цикл — for (BoneIndex BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
5000   Вызывает SetLockBone(BoneIndex, bLock)
```

<a id="sym-670368"></a>

## USkinWeightsPaintTool::SetLockSelectedBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5004 · function

```
void USkinWeightsPaintTool::SetLockSelectedBones(bool bLock)
```

AST · строки 5004–5010

```
5006 Перебор — for (int32 BoneIndex : SelectedBoneIndices)
5008   Вызывает SetLockBone(BoneIndex, bLock)
```

<a id="sym-670369"></a>

## USkinWeightsPaintTool::IsolateSelectedBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5012 · function

```
void USkinWeightsPaintTool::IsolateSelectedBones()
```

AST · строки 5012–5016

```
5014 Вызывает SetLockAllBones(true)
5015 Вызывает SetLockSelectedBones(false)
```

<a id="sym-670370"></a>

## USkinWeightsPaintTool::ToggleSelectedBonesLockState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5018 · function

```
void USkinWeightsPaintTool::ToggleSelectedBonesLockState()
```

AST · строки 5018–5031

```
5020 Перебор — for (int32 BoneIndex : SelectedBoneIndices)
5022   Если (GetRawLockedBoneIndices().Contains(BoneIndex))
5024     Вызывает SetLockBone(BoneIndex,false)
5026   Иначе
5028     Вызывает SetLockBone(BoneIndex, true)
```

<a id="sym-670371"></a>

## USkinWeightsPaintTool::ToggleBypassLocks

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5033 · function

```
void USkinWeightsPaintTool::ToggleBypassLocks()
```

AST · строки 5033–5036

```
5035 Записывает в bBypassLocks значение !bBypassLocks
```

<a id="sym-670372"></a>

## USkinWeightsPaintTool::SetLockBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5038 · function

```
void USkinWeightsPaintTool::SetLockBone(BoneIndex InBoneIndex,bool bLock)
```

AST · строки 5038–5048

```
5040 Если (bLock)
5042   Вызывает LockedBoneIndices.Add(InBoneIndex)
5044 Иначе
5046   Вызывает LockedBoneIndices.Remove(InBoneIndex)
```

<a id="sym-670373"></a>

## USkinWeightsPaintTool::ShouldProceedWithAllBonesUnlocked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5050 · function

```
bool USkinWeightsPaintTool::ShouldProceedWithAllBonesUnlocked()
```

AST · строки 5050–5066

```
5052 Если (GetFinalLockedBoneIndices().IsEmpty())
5054   Возвращает true
5057 Объявляет — FText Message = LOCTEXT("UnlockAllBonesDialog", "The current operation does not support skin weight locking, unlock weights for all bones and continue?");
5058 Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::OkCancel, Message);
5060 Если (Response == EAppReturnType::Ok)
5062   Вызывает SetLockAllBones(false)
5065 Возвращает Response == EAppReturnType::Ok
```

<a id="sym-670374"></a>

## USkinWeightsPaintTool::OnActiveSkinWeightProfileChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5068 · function

```
void USkinWeightsPaintTool::OnActiveSkinWeightProfileChanged()
```

AST · строки 5068–5092

```
5070 Объявляет — FScopedSuspendIsolation RetainIsolationScope(this);
5072 Записывает в WeightToolProperties->bShowNewProfileName значение WeightToolProperties->SkinWeightProfileOption == CreateNewName()
5074 Объявляет — FName DesiredSkinWeightProfileName = WeightToolProperties->GetDesiredSkinWeightProfileForTool();
5076 Вызывает GetOrCreateSkinWeightsAttribute(EditedMesh, DesiredSkinWeightProfileName)
5078 Вызывает check(IsProfileValid(DesiredSkinWeightProfileName))
5080 Если ( DesiredSkinWeightProfileName == ActiveSkinWeightProfileName)
5082   Завершает вызов без значения
5085 Записывает в ActiveSkinWeightProfileName значение DesiredSkinWeightProfileName
5088 Записывает в Weights значение FSkinToolWeights()
5089 Записывает в Weights.Profile значение ActiveSkinWeightProfileName
5090 Вызывает Weights.InitializeSkinWeights(this, EditedMesh)
5091 Записывает в bVertexColorsNeedUpdated значение true
```

<a id="sym-670375"></a>

## USkinWeightsPaintTool::OnNewSkinWeightProfileChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5094 · function

```
void USkinWeightsPaintTool::OnNewSkinWeightProfileChanged()
```

AST · строки 5094–5111

```
5107 Если (ensure(WeightToolProperties->bShowNewProfileName))
5109   Записывает в WeightToolProperties->NewSkinWeightProfile значение GetValidNewProfileName(WeightToolProperties->NewSkinWeightProfile)
```

<a id="sym-670376"></a>

## USkinWeightsPaintTool::IsProfileValid

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5113 · function

```
bool USkinWeightsPaintTool::IsProfileValid(const FName InProfileName)
```

AST · строки 5113–5116

```
5115 Возвращает EditedMesh.Attributes()->HasSkinWeightsAttribute(InProfileName)
```

<a id="sym-670377"></a>

## USkinWeightsPaintTool::FScopedSuspendIsolation::FScopedSuspendIsolation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5118 · function

```
USkinWeightsPaintTool::FScopedSuspendIsolation::FScopedSuspendIsolation(USkinWeightsPaintTool * InTool)
```

Границы Ctags · строки 5118–5133

```
5122 Если (!Tool->GetSelectionIsolator()->IsMeshIsolated())
5125   Вызывает Tool->GetWeights().ApplyCurrentWeightsToMesh(Tool->GetMesh())
5127 Иначе
5129   Записывает в SavedIsolatedTriangles значение Tool->GetSelectionIsolator()->GetIsolatedTriangles()
5131   Вызывает Tool->GetSelectionIsolator()->RestoreFullMesh()
```

<a id="sym-670378"></a>

## USkinWeightsPaintTool::FScopedSuspendIsolation::~FScopedSuspendIsolation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5135 · function

```
USkinWeightsPaintTool::FScopedSuspendIsolation::~FScopedSuspendIsolation()
```

Границы Ctags · строки 5135–5143

```
5137 Если (!SavedIsolatedTriangles.IsEmpty())
5140   Вызывает Tool->GetSelectionIsolator()->SetTrianglesToIsolate(SavedIsolatedTriangles)
5141   Вызывает Tool->GetSelectionIsolator()->UpdateIsolatedSelection()
```

<a id="sym-670379"></a>

## USkinWeightsPaintTool::GetValidNewProfileName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5145 · function

```
FName USkinWeightsPaintTool::GetValidNewProfileName(const FName & InProposedName) const
```

AST · строки 5145–5157

```
5147 Объявляет — FName ValidName = InProposedName;
5148 Объявляет — TArray<FName> Profiles;
5149 Вызывает EditedMesh.Attributes()->GetSkinWeightsAttributes().GenerateKeyArray(Profiles)
5151 Цикл с условием — while (Profiles.Contains(ValidName))
5153   Вызывает ValidName.SetNumber(ValidName.GetNumber() + 1)
5156 Возвращает ValidName
```

<a id="sym-670380"></a>

## USkinWeightsPaintTool::ToggleEditingMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5159 · function

```
void USkinWeightsPaintTool::ToggleEditingMode()
```

AST · строки 5159–5171

```
5161 Вызывает Weights.Deformer.SetAllVerticesToBeUpdated()
5163 Вызывает UpdateBrushIndicators()
5166 Вызывает UpdateSelectorState()
5168 Вызывает ToggleBoneManipulation( WeightToolProperties->EditingMode == EWeightEditMode::Bones)
5170 Вызывает SetFocusInViewport()
```

<a id="sym-670381"></a>

## USkinWeightsPaintTool::UpdateSelectorState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5173 · function

```
void USkinWeightsPaintTool::UpdateSelectorState() const
```

AST · строки 5173–5193

```
5175 Объявляет — const USkinWeightsPaintToolProperties* ToolProperties = GetWeightToolProperties();
5177 Объявляет — const bool bIsMeshEditing = ToolProperties->EditingMode == EWeightEditMode::Mesh;
5178 Объявляет — const bool bHasSourceMesh = TransferManager->GetPreviewMesh() != nullptr;
5179 Объявляет — const bool bWasSetToSelectSource = ToolProperties->MeshSelectMode == EMeshTransferOption::Source;
5180 Объявляет — const bool bEnableSourceMeshSelector = bIsMeshEditing && bWasSetToSelectSource && bHasSourceMesh;
5181 Объявляет — const bool bEnableTargetMeshSelector = bIsMeshEditing && !bWasSetToSelectSource;
5184 Объявляет — UToolMeshSelector* SourceMeshSelector = TransferManager->GetMeshSelector();
5185 Вызывает SourceMeshSelector->SetIsEnabled(bEnableSourceMeshSelector)
5188 Вызывает MeshSelector->SetIsEnabled(bEnableTargetMeshSelector)
5191 Вызывает MeshSelector->SetComponentSelectionMode(WeightToolProperties->ComponentSelectionMode)
5192 Вызывает SourceMeshSelector->SetComponentSelectionMode(WeightToolProperties->ComponentSelectionMode)
```

<a id="sym-670382"></a>

## USkinWeightsPaintTool::GetMainMeshSelector

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5195 · function

```
UToolMeshSelector * USkinWeightsPaintTool::GetMainMeshSelector()
```

AST · строки 5195–5198

```
5197 Возвращает MeshSelector
```

<a id="sym-670383"></a>

## USkinWeightsPaintTool::GetActiveMeshSelector

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5200 · function

```
UToolMeshSelector * USkinWeightsPaintTool::GetActiveMeshSelector()
```

AST · строки 5200–5208

```
5202 Если (WeightToolProperties->MeshSelectMode == EMeshTransferOption::Source)
5204   Возвращает GetWeightTransferManager()->GetMeshSelector()
5207 Возвращает MeshSelector
```

<a id="sym-670384"></a>

## UWeightToolSelectionIsolator::InitialSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5210 · function

```
void UWeightToolSelectionIsolator::InitialSetup(USkinWeightsPaintTool * InTool)
```

Выполняет присваивание WeightTool из InTool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5210–5213

```
5212 Записывает в WeightTool значение InTool
```

<a id="sym-670385"></a>

## UWeightToolSelectionIsolator::UpdateIsolatedSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5215 · function

```
void UWeightToolSelectionIsolator::UpdateIsolatedSelection()
```

AST · строки 5215–5231

```
5218 Если (bIsolatedMeshNeedsUpdated)
5220   Если (CurrentlyIsolatedTriangles.IsEmpty())
5222     Вызывает RestoreFullMesh()
5224   Иначе
5226     Вызывает CreatePartialMesh()
5229   Записывает в bIsolatedMeshNeedsUpdated значение false
```

<a id="sym-670386"></a>

## UWeightToolSelectionIsolator::CanIsolate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5233 · function

```
bool UWeightToolSelectionIsolator::CanIsolate() const
```

AST · строки 5233–5238

```
5237 Возвращает CurrentlyIsolatedTriangles.Num() == WeightTool->GetDefaultIsolationTriangles().Num()
```

<a id="sym-670387"></a>

## UWeightToolSelectionIsolator::IsMeshIsolated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5240 · function

```
bool UWeightToolSelectionIsolator::IsMeshIsolated() const
```

AST · строки 5240–5243

```
5242 Возвращает PartialSubMesh.GetBaseMesh() != nullptr
```

<a id="sym-670388"></a>

## UWeightToolSelectionIsolator::IsolateSelectionAsTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5245 · function

```
void UWeightToolSelectionIsolator::IsolateSelectionAsTransaction()
```

AST · строки 5245–5269

```
5247 Объявляет — const FText& TransactionLabel = LOCTEXT("IsolateSelectTransaction", "Isolate Selection");
5249 Объявляет — TUniquePtr<FIsolateSelectionChange> ActiveChange = MakeUnique<FIsolateSelectionChange>();
5250 Записывает в ActiveChange->IsolatedTrianglesBefore значение GetIsolatedTriangles()
5251 Вызывает WeightTool->GetMainMeshSelector()->GetSelectedTriangles(ActiveChange->IsolatedTrianglesAfter)
5254 Если (IsMeshIsolated())
5256   Перебор — for (int32& TriID : ActiveChange->IsolatedTrianglesAfter)
5258     Записывает в TriID значение PartialSubMesh.MapTriangleToBaseMesh(TriID)
5262 Вызывает UpdateIsolatedSelection()
5263 Вызывает SetTrianglesToIsolate(ActiveChange->IsolatedTrianglesAfter)
5265 Объявляет — UInteractiveToolManager* ToolManager = WeightTool->GetToolManager();
5266 Вызывает ToolManager->BeginUndoTransaction(TransactionLabel)
5267 Вызывает ToolManager->EmitObjectChange(WeightTool, MoveTemp(ActiveChange), TransactionLabel)
5268 Вызывает ToolManager->EndUndoTransaction()
```

<a id="sym-670389"></a>

## UWeightToolSelectionIsolator::UnIsolateSelectionAsTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5271 · function

```
void UWeightToolSelectionIsolator::UnIsolateSelectionAsTransaction()
```

AST · строки 5271–5287

```
5273 Объявляет — const FText& TransactionLabel = LOCTEXT("ShowAllTransaction", "Show All");
5275 Объявляет — TUniquePtr<FIsolateSelectionChange> ActiveChange = MakeUnique<FIsolateSelectionChange>();
5276 Записывает в ActiveChange->IsolatedTrianglesBefore значение GetIsolatedTriangles()
5278 Записывает в ActiveChange->IsolatedTrianglesAfter значение WeightTool->GetDefaultIsolationTriangles()
5280 Вызывает UpdateIsolatedSelection()
5281 Вызывает SetTrianglesToIsolate(ActiveChange->IsolatedTrianglesAfter)
5283 Объявляет — UInteractiveToolManager* ToolManager = WeightTool->GetToolManager();
5284 Вызывает ToolManager->BeginUndoTransaction(TransactionLabel)
5285 Вызывает ToolManager->EmitObjectChange(WeightTool, MoveTemp(ActiveChange), TransactionLabel)
5286 Вызывает ToolManager->EndUndoTransaction()
```

<a id="sym-670390"></a>

## UWeightToolSelectionIsolator::SetTrianglesToIsolate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5289 · function

```
void UWeightToolSelectionIsolator::SetTrianglesToIsolate(const TArray<int32> & TrianglesToIsolate)
```

AST · строки 5289–5302

```
5291 Если (bIsolatedMeshNeedsUpdated)
5295   Завершает вызов без значения
5299 Записывает в CurrentlyIsolatedTriangles значение TrianglesToIsolate
5301 Записывает в bIsolatedMeshNeedsUpdated значение true
```

<a id="sym-670391"></a>

## UWeightToolSelectionIsolator::RestoreFullMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5304 · function

```
void UWeightToolSelectionIsolator::RestoreFullMesh()
```

AST · строки 5304–5328

```
5306 Объявляет — using namespace UE::MeshModelingToolsEditorOnly::SelectionUtils;
5308 Если (!IsMeshIsolated())
5311   Завершает вызов без значения
5314 Объявляет — FDynamicMesh3& FullMesh = WeightTool->GetMesh();
5317 Вызывает ApplyWeightsToFullMesh()
5320 Объявляет — const FWeightToolScopedRetainSelection RetainSelectionScope(*this);
5324 Вызывает WeightTool->UpdateCurrentlyEditedMesh(FullMesh)
5326 Записывает в PartialSubMesh значение {}
5327 Вызывает CurrentlyIsolatedTriangles.Reset()
```

<a id="sym-670392"></a>

## UWeightToolSelectionIsolator::ApplyWeightsToFullMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5330 · function

```
void UWeightToolSelectionIsolator::ApplyWeightsToFullMesh() const
```

AST · строки 5330–5345

```
5333 Объявляет — FSkinToolWeights& Weights = WeightTool->GetWeights();
5334 Объявляет — FDynamicMesh3& FullMesh = WeightTool->GetMesh();
5336 Если (IsMeshIsolated())
5338   Объявляет — auto PartialToFull = [this](int32 Idx) { return PartialSubMesh.MapVertexToBaseMesh(Idx); };
5339   Вызывает Weights.ApplyCurrentWeightsToMesh(FullMesh, PartialToFull)
5341 Иначе
5343   Вызывает Weights.ApplyCurrentWeightsToMesh(FullMesh)
```

<a id="sym-670393"></a>

## UWeightToolSelectionIsolator::ApplyWeightsToFullMesh::__anon352ad0f92802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5338 · function

```
UWeightToolSelectionIsolator::ApplyWeightsToFullMesh::__anon352ad0f92802(int32 Idx)
```

Лямбда AST · строки 5338–5338

```
5338 Захват лямбды — [this]
5338 Возвращает PartialSubMesh.MapVertexToBaseMesh(Idx)
```

<a id="sym-670394"></a>

## UWeightToolSelectionIsolator::PartialToFullMeshVertexIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5347 · function

```
int32 UWeightToolSelectionIsolator::PartialToFullMeshVertexIndex(int32 PartialMeshVertexIndex) const
```

AST · строки 5347–5355

```
5349 Если (!IsMeshIsolated())
5351   Возвращает PartialMeshVertexIndex
5354 Возвращает PartialSubMesh.MapVertexToBaseMesh(PartialMeshVertexIndex)
```

<a id="sym-670395"></a>

## UWeightToolSelectionIsolator::FullToPartialMeshVertexIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5357 · function

```
int32 UWeightToolSelectionIsolator::FullToPartialMeshVertexIndex(int32 FullMeshVertexIndex) const
```

AST · строки 5357–5365

```
5359 Если (!IsMeshIsolated())
5361   Возвращает FullMeshVertexIndex
5364 Возвращает PartialSubMesh.MapVertexToSubmesh(FullMeshVertexIndex)
```

<a id="sym-670396"></a>

## UWeightToolSelectionIsolator::GetPartialMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5367 · function

```
const FDynamicMesh3 & UWeightToolSelectionIsolator::GetPartialMesh() const
```

Границы Ctags · строки 5367–5371

```
5369 Объявляет — static const FDynamicMesh3 Dummy;
5370 Возвращает IsMeshIsolated() ? PartialSubMesh.GetSubmesh() : Dummy
```

<a id="sym-670397"></a>

## UWeightToolSelectionIsolator::CreatePartialMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5373 · function

```
void UWeightToolSelectionIsolator::CreatePartialMesh()
```

AST · строки 5373–5399

```
5375 Объявляет — using namespace UE::MeshModelingToolsEditorOnly::SelectionUtils;
5377 Объявляет — UPolygonSelectionMechanic* SelectionMechanic = WeightTool->GetMainMeshSelector()->GetSelectionMechanic();
5378 Если (!ensure(SelectionMechanic))
5380   Завершает вызов без значения
5383 Если (!ensure(!CurrentlyIsolatedTriangles.IsEmpty()))
5385   Завершает вызов без значения
5388 Вызывает ApplyWeightsToFullMesh()
5391 Объявляет — const FWeightToolScopedRetainSelection RetainSelectionScope(*this);
5393 Объявляет — FDynamicMesh3& FullMesh = WeightTool->GetMesh();
5395 Записывает в PartialSubMesh значение UE::Geometry::FDynamicSubmesh3(&FullMesh, CurrentlyIsolatedTriangles)
5398 Вызывает WeightTool->UpdateCurrentlyEditedMesh(PartialSubMesh.GetSubmesh())
```

<a id="sym-670398"></a>

## USkinWeightsPaintTool::HasActiveSelectionOnMainMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5402 · function

```
bool USkinWeightsPaintTool::HasActiveSelectionOnMainMesh()
```

AST · строки 5402–5418

```
5404 Если (!WeightToolProperties)
5406   Возвращает false
5409 Объявляет — UToolMeshSelector* MainMeshSelector = GetMainMeshSelector();
5410 Если (!MainMeshSelector)
5412   Возвращает false
5415 Объявляет — const bool bSelectingTargetMesh = WeightToolProperties->MeshSelectMode == EMeshTransferOption::Target;
5416 Объявляет — const bool bTargetMeshHasSelection = GetMainMeshSelector()->IsAnyComponentSelected();
5417 Возвращает bSelectingTargetMesh && bTargetMeshHasSelection
```

<a id="sym-670399"></a>

## USkinWeightsPaintTool::SelectAffected

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5420 · function

```
void USkinWeightsPaintTool::SelectAffected() const
```

AST · строки 5420–5482

```
5422 Объявляет — UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic();
5423 Если (!ensure(SelectionMechanic))
5425   Завершает вызов без значения
5428 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("AffectedSelectionChange", "Select Affected"))
5429 Вызывает SelectionMechanic->BeginChange()
5432 Объявляет — TSet<int32> AffectedVertices;
5433 Перебор — for (const BoneIndex SelectedBone : SelectedBoneIndices)
5435   Вызывает GetVerticesAffectedByBone(SelectedBone, AffectedVertices)
5439 Объявляет — FGroupTopologySelection Selection;
5442 Объявляет — const FGroupTopologySelection& CurrentSelection = SelectionMechanic->GetActiveSelection();
5444 Объявляет — const bool bIsShiftDown = FSlateApplication::IsInitialized() ? FSlateApplication::Get().GetModifierKeys().IsShiftDown() : false;
5445 Объявляет — const bool bIsControlDown = FSlateApplication::IsInitialized() ? FSlateApplication::Get().GetModifierKeys().IsControlDown() : false;
5446 Если (bIsShiftDown)
5449   Вызывает Selection.SelectedCornerIDs.Append(CurrentSelection.SelectedCornerIDs)
5450   Вызывает Selection.SelectedCornerIDs.Append(AffectedVertices)
5452 Иначе
5452   Если (bIsControlDown)
5456     Объявляет — const bool bRemoveFromSelection = Algo::AllOf(AffectedVertices, [&CurrentSelection](const int32 VertexIndex) { return CurrentSelection.SelectedCornerIDs.Contains(VertexIndex); });
5461     Если (bRemoveFromSelection)
5463       Записывает в Selection.SelectedCornerIDs значение CurrentSelection.SelectedCornerIDs.Difference(AffectedVertices)
5465     Иначе
5467       Вызывает Selection.SelectedCornerIDs.Append(CurrentSelection.SelectedCornerIDs)
5468       Вызывает Selection.SelectedCornerIDs.Append(AffectedVertices)
5471   Иначе
5474     Записывает в Selection.SelectedCornerIDs значение MoveTemp(AffectedVertices)
5478 Объявляет — constexpr bool bBroadcast = true;
5479 Вызывает SelectionMechanic->SetSelection(Selection, bBroadcast)
5480 Вызывает SelectionMechanic->EndChangeAndEmitIfModified()
5481 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-670400"></a>

## USkinWeightsPaintTool::SelectAffected::__anon352ad0f92902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5457 · function

```
USkinWeightsPaintTool::SelectAffected::__anon352ad0f92902(const int32 VertexIndex)
```

Лямбда AST · строки 5457–5459

```
5456 Захват лямбды — [&CurrentSelection]
5458 Возвращает CurrentSelection.SelectedCornerIDs.Contains(VertexIndex)
```

<a id="sym-670401"></a>

## USkinWeightsPaintTool::SelectByInfluenceCount

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5484 · function

```
void USkinWeightsPaintTool::SelectByInfluenceCount(const int32 MinInfluences) const
```

AST · строки 5484–5513

```
5486 Объявляет — UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic();
5487 Если (!ensure(SelectionMechanic))
5489   Завершает вызов без значения
5492 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("InfluenceCountSelectionChange", "Select by Influence Count"))
5493 Вызывает SelectionMechanic->BeginChange()
5496 Объявляет — FGroupTopologySelection Selection;
5499 Цикл — for (VertexIndex VertexID=0; VertexID<Weights.PreChangeWeights.Num(); ++VertexID)
5501   Объявляет — const VertexWeights& SingleVertexWeights = Weights.PreChangeWeights[VertexID];
5502   Если (SingleVertexWeights.Num() >= MinInfluences)
5504     Вызывает Selection.SelectedCornerIDs.Add(VertexID)
5509 Объявляет — constexpr bool bBroadcast = true;
5510 Вызывает SelectionMechanic->SetSelection(Selection, bBroadcast)
5511 Вызывает SelectionMechanic->EndChangeAndEmitIfModified()
5512 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-670402"></a>

## USkinWeightsPaintTool::GetVerticesAffectedByBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5515 · function

```
void USkinWeightsPaintTool::GetVerticesAffectedByBone(BoneIndex IndexOfBone,TSet<int32> & OutVertexIndices) const
```

AST · строки 5515–5537

```
5517 Объявляет — VertexIndex VertexID = 0;
5518 Перебор — for (const VertexWeights& VertWeights : Weights.PreChangeWeights)
5520   Перебор — for (const FVertexBoneWeight& BoneWeight : VertWeights)
5522     Если (BoneWeight.BoneID != IndexOfBone)
5524       Переходит к следующей итерации — continue;
5527     Если (BoneWeight.Weight < MinimumWeightThreshold)
5529       Переходит к следующей итерации — continue;
5532     Вызывает OutVertexIndices.Add(VertexID)
5535   Операция — ++VertexID
```

<a id="sym-670403"></a>

## USkinWeightsPaintTool::GetInfluences

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5539 · function

```
void USkinWeightsPaintTool::GetInfluences(const TArray<int32> & VertexIndices,TArray<BoneIndex> & OutBoneIndices)
```

AST · строки 5539–5551

```
5541 Перебор — for (const int32 SelectedVertex : VertexIndices)
5543   Перебор — for (const FVertexBoneWeight& VertexBoneData : Weights.CurrentWeights[SelectedVertex])
5545     Вызывает OutBoneIndices.AddUnique(VertexBoneData.BoneID)
5550 Вызывает OutBoneIndices.Sort([](BoneIndex A, BoneIndex B) {return A < B;})
```

<a id="sym-670404"></a>

## USkinWeightsPaintTool::GetInfluences::__anon352ad0f92a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5550 · function

```
USkinWeightsPaintTool::GetInfluences::__anon352ad0f92a02(BoneIndex A, BoneIndex B)
```

Лямбда AST · строки 5550–5550

```
5550 Захват лямбды — []
5550 Возвращает A < B
```

<a id="sym-670405"></a>

## USkinWeightsPaintTool::GetAverageWeightOnBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5553 · function

```
float USkinWeightsPaintTool::GetAverageWeightOnBone(const BoneIndex InBoneIndex,const TArray<int32> & VertexIndices)
```

AST · строки 5553–5578

```
5557 Объявляет — float TotalWeight = 0.f;
5558 Объявляет — float NumVerticesInfluencedByBone = 0.f;
5560 Перебор — for (const VertexIndex VertexID : VertexIndices)
5562   Если (!Weights.CurrentWeights.IsValidIndex(VertexID))
5564     Переходит к следующей итерации — continue;
5567   Перебор — for (const FVertexBoneWeight& VertexBoneData : Weights.CurrentWeights[VertexID])
5569     Если (VertexBoneData.BoneID == InBoneIndex)
5571       Операция — ++NumVerticesInfluencedByBone
5572       Обновляет TotalWeight операцией += с VertexBoneData.Weight
5577 Возвращает NumVerticesInfluencedByBone > 0 ? TotalWeight / NumVerticesInfluencedByBone : TotalWeight
```

<a id="sym-670406"></a>

## USkinWeightsPaintTool::GetBoneNameFromIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5580 · function

```
FName USkinWeightsPaintTool::GetBoneNameFromIndex(BoneIndex InIndex) const
```

AST · строки 5580–5589

```
5582 Объявляет — const TArray<FName>& Names = Weights.Deformer.BoneNames;
5583 Если (Names.IsValidIndex(InIndex))
5585   Возвращает Names[InIndex]
5588 Возвращает NAME_None
```

<a id="sym-670407"></a>

## USkinWeightsPaintTool::GetCurrentBoneIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5592 · function

```
BoneIndex USkinWeightsPaintTool::GetCurrentBoneIndex() const
```

Возвращает результат GetBoneIndexFromName с аргументами CurrentBone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5592–5595

```
5594 Возвращает GetBoneIndexFromName(CurrentBone)
```

<a id="sym-670408"></a>

## USkinWeightsPaintTool::SetDisplayVertexColors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5597 · function

```
void USkinWeightsPaintTool::SetDisplayVertexColors(bool bShowVertexColors)
```

AST · строки 5597–5609

```
5599 Если (bShowVertexColors)
5601   Объявляет — UMaterialInterface* VtxColorMaterial = GetToolManager()->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial);
5602   Вызывает PreviewMesh->SetOverrideRenderMaterial(VtxColorMaterial)
5603   Записывает в bVertexColorsNeedUpdated значение true
5605 Иначе
5607   Вызывает PreviewMesh->ClearOverrideRenderMaterial()
```

<a id="sym-670409"></a>

## USkinWeightsPaintTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/SkeletalMesh/SkinWeightsPaintTool.cpp, строка 5611 · function

```
void USkinWeightsPaintTool::OnPropertyModified(UObject * ModifiedObject,FProperty * ModifiedProperty)
```

AST · строки 5611–5647

```
5613 Вызывает Super::OnPropertyModified(ModifiedObject, ModifiedProperty)
5615 Если (ModifiedProperty)
5617   Если (ModifiedProperty->GetName() == GET_MEMBER_NAME_STRING_CHECKED(USkinWeightsPaintToolProperties, BrushStrength))
5619     Записывает в WeightToolProperties->GetBrushConfig().Strength значение WeightToolProperties->BrushStrength
5621   Иначе
5621     Если (ModifiedProperty->GetName() == GET_MEMBER_NAME_STRING_CHECKED(USkinWeightsPaintToolProperties, BrushRadius))
5624       Если (WeightToolProperties->bSyncBrushRadiusAcrossModes)
5626         Вызывает WeightToolProperties->SetSharedRadius(WeightToolProperties->BrushRadius)
5628       Иначе
5630         Записывает в WeightToolProperties->GetBrushConfig().Radius значение WeightToolProperties->BrushRadius
5633     Иначе
5633       Если (ModifiedProperty->GetName() == GET_MEMBER_NAME_STRING_CHECKED(USkinWeightsPaintToolProperties, BrushFalloffAmount))
5635         Записывает в WeightToolProperties->GetBrushConfig().Falloff значение WeightToolProperties->BrushFalloffAmount
5637       Иначе
5637         Если (ModifiedProperty->GetName() == GET_MEMBER_NAME_STRING_CHECKED(USkinWeightsPaintToolProperties, ColorMode))
5639           Записывает в bVertexColorsNeedUpdated значение true
5643   Вызывает TransferManager->OnPropertyModified(WeightToolProperties, ModifiedProperty)
5645   Вызывает SetFocusInViewport()
```

<a id="sym-670410"></a>

## UToolMeshSelector::InitialSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 18 · function

```
void UToolMeshSelector::InitialSetup(UWorld * InWorld,UInteractiveTool * InParentTool,FEditorViewportClient * InViewportClient,TFunction<void ()> OnSelectionChangedFunc)
```

Передаёт управление InitialSetup с аргументами InWorld, InParentTool, OnSelectionChangedFunc. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает InitialSetup(InWorld, InParentTool, OnSelectionChangedFunc)
```

<a id="sym-670411"></a>

## UToolMeshSelector::InitialSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 23 · function

```
void UToolMeshSelector::InitialSetup(UWorld * InWorld,UInteractiveTool * InParentTool,TFunction<void ()> OnSelectionChangedFunc)
```

AST · строки 23–50

```
25 Записывает в World значение InWorld
28 Записывает в PolygonSelectionMechanic значение NewObject<UToolMeshSelectorSelectionMechanic>(this)
29 Записывает в PolygonSelectionMechanic->bAddSelectionFilterPropertiesToParentTool значение false
30 Вызывает PolygonSelectionMechanic->Setup(InParentTool)
31 Вызывает PolygonSelectionMechanic->SetIsEnabled(false, false)
32 Вызывает PolygonSelectionMechanic->OnSelectionChanged.AddLambda(OnSelectionChangedFunc)
35 Объявляет — constexpr FLinearColor VertexSelectedPurple = FLinearColor(0.78f, 0.f, 0.78f);
36 Объявляет — constexpr FLinearColor VertexSelectedYellow = FLinearColor(1.f, 1.f, 0.f);
38 Записывает в PolygonSelectionMechanic->HilightRenderer.PointColor значение FLinearColor::Blue
39 Записывает в PolygonSelectionMechanic->HilightRenderer.PointSize значение 10.0f
41 Записывает в PolygonSelectionMechanic->SelectionRenderer.LineThickness значение 1.0f
42 Записывает в PolygonSelectionMechanic->SelectionRenderer.PointColor значение VertexSelectedYellow
43 Записывает в PolygonSelectionMechanic->SelectionRenderer.PointSize значение 5.0f
44 Записывает в PolygonSelectionMechanic->SelectionRenderer.DepthBias значение 2.0f
46 Записывает в PolygonSelectionMechanic->PolyEdgesRenderer.PointColor значение VertexSelectedPurple
47 Записывает в PolygonSelectionMechanic->PolyEdgesRenderer.PointSize значение 5.0f
48 Записывает в PolygonSelectionMechanic->PolyEdgesRenderer.DepthBias значение 2.0f
49 Записывает в PolygonSelectionMechanic->PolyEdgesRenderer.LineThickness значение 1.0f
```

<a id="sym-670412"></a>

## UToolMeshSelector::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 52 · function

```
void UToolMeshSelector::SetMesh(UPreviewMesh * InPreviewMesh,const FTransform3d & InMeshTransform)
```

AST · строки 52–126

```
57 Записывает в PreviewMesh значение InPreviewMesh
59 Если (!ensure(World))
61   Завершает вызов без значения
64 Если (!PreviewMesh)
66   Вызывает SetIsEnabled(false)
67   Завершает вызов без значения
71 Объявляет — static constexpr bool bAutoBuild = true;
72 Объявляет — const FDynamicMesh3* DynamicMesh = PreviewMesh->GetMesh();
73 Записывает в SelectionTopology значение MakeUnique<UE::Geometry::FTriangleGroupTopology>(DynamicMesh, bAutoBuild)
74 Записывает в PolygroupTopology значение MakeUnique<UE::Geometry::FGroupTopology>(DynamicMesh, bAutoBuild)
75 Записывает в MeshSpatial значение MakeUnique<FDynamicMeshAABBTree3>(DynamicMesh, bAutoBuild)
78 Вызывает PolygonSelectionMechanic->Initialize( DynamicMesh, InMeshTransform, World, SelectionTopology.Get(), [this]() { return MeshSpatial.Get(); } )
85 Если (UToolMeshSelectorSelectionMechanic* SelectorMechanic = Cast<UToolMeshSelectorSelectionMechanic>(PolygonSelectionMechanic))
87   Вызывает SelectorMechanic->SetPolygroupTopology(PolygroupTopology.Get())
88   Вызывает SelectorMechanic->ClearLastSingleClickedVertex()
92 Вызывает PolygonSelectionMechanic->ClearSelection()
93 Вызывает PolygonSelectionMechanic->ClearHighlight()
96 Объявляет — constexpr FLinearColor FaceSelectedOrange = FLinearColor(0.886f, 0.672f, 0.473f);
99 Если (UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial")))
101   Если (UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, World))
103     Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), FaceSelectedOrange)
104     Вызывает PreviewMesh->SetSecondaryRenderMaterial(MatInstance)
109 Вызывает PreviewMesh->EnableSecondaryTriangleBuffers([this](const FDynamicMesh3* Mesh, int32 TriangleID) { if (!PolygonSelectionMechanic) { return false; } return PolygonSelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, SelectionTopology.Get(), TriangleID); })
118 Вызывает PolygonSelectionMechanic->OnSelectionChanged.AddWeakLambda(this, [this]() { PreviewMesh->FastNotifySecondaryTrianglesChanged(); })
122 Вызывает PolygonSelectionMechanic->OnFaceSelectionPreviewChanged.AddWeakLambda(this, [this]() { PreviewMesh->FastNotifySecondaryTrianglesChanged(); })
```

<a id="sym-670413"></a>

## UToolMeshSelector::SetMesh::__anon723f7baa0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 83 · function

```
UToolMeshSelector::SetMesh::__anon723f7baa0102()
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [this]
83 Возвращает MeshSpatial.Get()
```

<a id="sym-670414"></a>

## UToolMeshSelector::SetMesh::__anon723f7baa0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 110 · function

```
UToolMeshSelector::SetMesh::__anon723f7baa0202(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 110–116

```
109 Захват лямбды — [this]
111 Если (!PolygonSelectionMechanic)
113   Возвращает false
115 Возвращает PolygonSelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, SelectionTopology.Get(), TriangleID)
```

<a id="sym-670415"></a>

## UToolMeshSelector::SetMesh::__anon723f7baa0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 119 · function

```
UToolMeshSelector::SetMesh::__anon723f7baa0302()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this]
120 Вызывает PreviewMesh->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-670416"></a>

## UToolMeshSelector::SetMesh::__anon723f7baa0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 123 · function

```
UToolMeshSelector::SetMesh::__anon723f7baa0402()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [this]
124 Вызывает PreviewMesh->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-670417"></a>

## UToolMeshSelector::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 128 · function

```
void UToolMeshSelector::Shutdown()
```

AST · строки 128–136

```
130 Если (PolygonSelectionMechanic)
132   Вызывает PolygonSelectionMechanic->Shutdown()
135 Записывает в PolygonSelectionMechanic значение nullptr
```

<a id="sym-670418"></a>

## UToolMeshSelector::SetIsEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 138 · function

```
void UToolMeshSelector::SetIsEnabled(bool bIsEnabled)
```

AST · строки 138–149

```
140 Если (!PolygonSelectionMechanic)
142   Завершает вызов без значения
146 Записывает в bIsEnabled значение PreviewMesh ? bIsEnabled : false
148 Вызывает PolygonSelectionMechanic->SetIsEnabled(bIsEnabled, bIsEnabled)
```

<a id="sym-670419"></a>

## UToolMeshSelector::SetSelectionTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 151 · function

```
void UToolMeshSelector::SetSelectionTool(EMeshSelectorTool InTool)
```

AST · строки 151–173

```
153 Если (!PolygonSelectionMechanic || !PolygonSelectionMechanic->Properties)
155   Завершает вызов без значения
158 Выбор ветви — switch (InTool)
160   Ветка EMeshSelectorTool::Marquee
161     Записывает в PolygonSelectionMechanic->Properties->SelectionDragTool значение EMeshTopologySelectionMechanicDragTool::Marquee
162     Выходит из ближайшего цикла или switch — break;
164   Ветка EMeshSelectorTool::Lasso
165     Записывает в PolygonSelectionMechanic->Properties->SelectionDragTool значение EMeshTopologySelectionMechanicDragTool::Lasso
166     Выходит из ближайшего цикла или switch — break;
168   Ветка EMeshSelectorTool::Ray
169   Ветка default
170     Записывает в PolygonSelectionMechanic->Properties->SelectionDragTool значение EMeshTopologySelectionMechanicDragTool::None
171     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-670420"></a>

## UToolMeshSelector::GetSelectionTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 175 · function

```
EMeshSelectorTool UToolMeshSelector::GetSelectionTool() const
```

AST · строки 175–190

```
177 Если (!PolygonSelectionMechanic || !PolygonSelectionMechanic->Properties)
179   Возвращает EMeshSelectorTool::Ray
181 Выбор ветви — switch (PolygonSelectionMechanic->Properties->SelectionDragTool)
183   Ветка EMeshTopologySelectionMechanicDragTool::Marquee
184     Возвращает EMeshSelectorTool::Marquee
185   Ветка EMeshTopologySelectionMechanicDragTool::Lasso
186     Возвращает EMeshSelectorTool::Lasso
187   Ветка default
188     Возвращает EMeshSelectorTool::Ray
```

<a id="sym-670421"></a>

## UToolMeshSelector::SetComponentSelectionMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 192 · function

```
void UToolMeshSelector::SetComponentSelectionMode(EComponentSelectionMode InMode)
```

AST · строки 192–204

```
194 Если (!(PolygonSelectionMechanic))
196   Завершает вызов без значения
199 Записывает в PolygonSelectionMechanic->Properties->bSelectVertices значение InMode == EComponentSelectionMode::Vertices
200 Записывает в PolygonSelectionMechanic->Properties->bSelectEdges значение InMode == EComponentSelectionMode::Edges
201 Записывает в PolygonSelectionMechanic->Properties->bSelectFaces значение InMode == EComponentSelectionMode::Faces
202 Вызывает PolygonSelectionMechanic->SetShowSelectableCorners(InMode == EComponentSelectionMode::Vertices)
203 Вызывает PolygonSelectionMechanic->SetShowEdges(InMode == EComponentSelectionMode::Edges)
```

<a id="sym-670422"></a>

## UToolMeshSelector::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 206 · function

```
void UToolMeshSelector::SetTransform(const FTransform3d & InTargetTransform)
```

AST · строки 206–212

```
208 Если (PolygonSelectionMechanic)
210   Вызывает PolygonSelectionMechanic->SetTransform(InTargetTransform)
```

<a id="sym-670423"></a>

## UToolMeshSelector::UpdateAfterMeshDeformation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 214 · function

```
void UToolMeshSelector::UpdateAfterMeshDeformation()
```

AST · строки 214–220

```
216 Вызывает MeshSpatial->Build()
217 Объявляет — constexpr bool bTopologyDeformed = true;
218 Объявляет — constexpr bool bTopologyModified = false;
219 Вызывает PolygonSelectionMechanic->GetTopologySelector()->Invalidate(bTopologyDeformed, bTopologyModified)
```

<a id="sym-670424"></a>

## UToolMeshSelector::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 222 · function

```
void UToolMeshSelector::Tick(float DeltaTime)
```

AST · строки 222–228

```
224 Если (PolygonSelectionMechanic)
226   Вызывает PolygonSelectionMechanic->Tick(DeltaTime)
```

<a id="sym-670425"></a>

## UToolMeshSelector::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 230 · function

```
void UToolMeshSelector::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 230–238

```
232 Если (!PolygonSelectionMechanic)
234   Завершает вызов без значения
237 Вызывает PolygonSelectionMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-670426"></a>

## UToolMeshSelector::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 240 · function

```
void UToolMeshSelector::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 240–248

```
242 Если (!(PolygonSelectionMechanic && PreviewMesh))
244   Завершает вызов без значения
247 Вызывает PolygonSelectionMechanic->Render(RenderAPI)
```

<a id="sym-670427"></a>

## UToolMeshSelector::GetSelectedVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 250 · function

```
const TArray<int32> & UToolMeshSelector::GetSelectedVertices()
```

Границы Ctags · строки 250–301

```
252 Вызывает SelectedVerticesInternal.Empty()
253 Если (!(PolygonSelectionMechanic && PreviewMesh))
255   Возвращает SelectedVerticesInternal
258 Объявляет — const FGroupTopologySelection& Selection = PolygonSelectionMechanic->GetActiveSelection();
259 Объявляет — const FDynamicMesh3* DynamicMesh = PreviewMesh->GetMesh();
262 Объявляет — auto AddVertices = [this](const TSet<int32>& VerticesToAdd) { for (const int32 VertexToAdd : VerticesToAdd) { SelectedVerticesInternal.Add(VertexToAdd); } };
271 Вызывает AddVertices(Selection.SelectedCornerIDs)
275 Объявляет — TSet<int32> VerticesInSelectedEdges;
276 Перебор — for (const int32 SelectedEdgeIndex : Selection.SelectedEdgeIDs)
278   Объявляет — FDynamicMesh3::FEdge CurrentEdge = DynamicMesh->GetEdge(SelectedEdgeIndex);
279   Вызывает VerticesInSelectedEdges.Add(CurrentEdge.Vert.A)
280   Вызывает VerticesInSelectedEdges.Add(CurrentEdge.Vert.B)
283 Вызывает AddVertices(VerticesInSelectedEdges)
288 Объявляет — TSet<int32> VerticesInSelectedFaces;
289 Перебор — for (const int32 SelectedFaceIndex : Selection.SelectedGroupIDs)
291   Объявляет — UE::Geometry::FIndex3i TriangleVertices = DynamicMesh->GetTriangleRef(SelectedFaceIndex);
292   Вызывает VerticesInSelectedFaces.Add(TriangleVertices[0])
293   Вызывает VerticesInSelectedFaces.Add(TriangleVertices[1])
294   Вызывает VerticesInSelectedFaces.Add(TriangleVertices[2])
297 Вызывает AddVertices(VerticesInSelectedFaces)
300 Возвращает SelectedVerticesInternal
```

<a id="sym-670428"></a>

## UToolMeshSelector::GetSelectedVertices::__anon723f7baa0502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 263 · function

```
UToolMeshSelector::GetSelectedVertices::__anon723f7baa0502(const TSet<int32>& VerticesToAdd)
```

Лямбда AST · строки 263–268

```
262 Захват лямбды — [this]
264 Перебор — for (const int32 VertexToAdd : VerticesToAdd)
266   Вызывает SelectedVerticesInternal.Add(VertexToAdd)
```

<a id="sym-670429"></a>

## UToolMeshSelector::IsAnyComponentSelected

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 303 · function

```
bool UToolMeshSelector::IsAnyComponentSelected() const
```

AST · строки 303–311

```
305 Если (!PolygonSelectionMechanic)
307   Возвращает false
310 Возвращает PolygonSelectionMechanic->HasSelection()
```

<a id="sym-670430"></a>

## UToolMeshSelector::GetSelectedTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 313 · function

```
void UToolMeshSelector::GetSelectedTriangles(TArray<int32> & OutTriangleIndices) const
```

AST · строки 313–347

```
315 Вызывает OutTriangleIndices.Empty()
316 Если (!ensure(PolygonSelectionMechanic))
318   Завершает вызов без значения
321 Объявляет — const FGroupTopologySelection& Selection = PolygonSelectionMechanic->GetActiveSelection();
322 Объявляет — const FDynamicMesh3* DynamicMesh = PreviewMesh->GetMesh();
323 Объявляет — TSet<int32> TriangleSet;
326 Перебор — for (const int32 VertexIndex : Selection.SelectedCornerIDs)
328   Вызывает DynamicMesh->EnumerateVertexTriangles(VertexIndex, [&TriangleSet](int32 TriangleIndex) { TriangleSet.Add(TriangleIndex); })
335 Перебор — for (const int32 EdgeIndex : Selection.SelectedEdgeIDs)
337   Вызывает DynamicMesh->EnumerateEdgeTriangles(EdgeIndex, [&TriangleSet](int32 TriangleIndex) { TriangleSet.Add(TriangleIndex); })
344 Вызывает TriangleSet.Append(Selection.SelectedGroupIDs)
346 Записывает в OutTriangleIndices значение TriangleSet.Array()
```

<a id="sym-670431"></a>

## UToolMeshSelector::GetSelectedTriangles::__anon723f7baa0602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 329 · function

```
UToolMeshSelector::GetSelectedTriangles::__anon723f7baa0602(int32 TriangleIndex)
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — [&TriangleSet]
330 Вызывает TriangleSet.Add(TriangleIndex)
```

<a id="sym-670432"></a>

## UToolMeshSelector::GetSelectedTriangles::__anon723f7baa0702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 338 · function

```
UToolMeshSelector::GetSelectedTriangles::__anon723f7baa0702(int32 TriangleIndex)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [&TriangleSet]
339 Вызывает TriangleSet.Add(TriangleIndex)
```

<a id="sym-670433"></a>

## UToolMeshSelector::GrowSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 349 · function

```
void UToolMeshSelector::GrowSelection() const
```

AST · строки 349–357

```
351 Если (!ensure(PolygonSelectionMechanic))
353   Завершает вызов без значения
356 Вызывает PolygonSelectionMechanic->GrowSelection(/*bAsTriangleTopology*/ true)
```

<a id="sym-670434"></a>

## UToolMeshSelector::ShrinkSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 359 · function

```
void UToolMeshSelector::ShrinkSelection() const
```

AST · строки 359–367

```
361 Если (!ensure(PolygonSelectionMechanic))
363   Завершает вызов без значения
366 Вызывает PolygonSelectionMechanic->ShrinkSelection(/*bAsTriangleTopology*/ true)
```

<a id="sym-670435"></a>

## UToolMeshSelector::InvertSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 369 · function

```
void UToolMeshSelector::InvertSelection() const
```

AST · строки 369–377

```
371 Если (!ensure(PolygonSelectionMechanic))
373   Завершает вызов без значения
376 Вызывает PolygonSelectionMechanic->InvertSelection(/*bAsTriangleTopology*/ true)
```

<a id="sym-670436"></a>

## UToolMeshSelector::FloodSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 379 · function

```
void UToolMeshSelector::FloodSelection() const
```

AST · строки 379–387

```
381 Если (!ensure(PolygonSelectionMechanic))
383   Завершает вызов без значения
386 Вызывает PolygonSelectionMechanic->FloodSelection()
```

<a id="sym-670437"></a>

## UToolMeshSelector::SelectBorder

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 389 · function

```
void UToolMeshSelector::SelectBorder() const
```

AST · строки 389–397

```
391 Если (!ensure(PolygonSelectionMechanic))
393   Завершает вызов без значения
396 Вызывает PolygonSelectionMechanic->ConvertSelectionToBorderVertices(/*bAsTriangleTopology*/ true)
```

<a id="sym-670438"></a>

## UToolMeshSelectorSelectionMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 400 · function

```
void UToolMeshSelectorSelectionMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 400–424

```
402 Вызывает Super::Setup(ParentToolIn)
404 Записывает в EdgeLoopDoubleClickBehavior значение NewObject<ULocalDoubleClickInputBehavior>(this)
405 Вызывает EdgeLoopDoubleClickBehavior->Initialize()
407 Вызывает EdgeLoopDoubleClickBehavior->SetDefaultPriority( BasePriority.MakeHigher(FInputCapturePriority::BINDING_COMPLEXITY_PRIORITY_STEP * 3))
409 Записывает в EdgeLoopDoubleClickBehavior->ModifierCheckFunc значение [](const FInputDeviceState& Input) { return Input.bShiftKeyDown; }
414 Вызывает EdgeLoopDoubleClickBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsShiftKeyDown)
415 Записывает в EdgeLoopDoubleClickBehavior->IsHitByClickFunc значение [this](const FInputDeviceRay& Click) { return OnEdgeLoopDoubleClickHit(Click); }
419 Записывает в EdgeLoopDoubleClickBehavior->OnClickedFunc значение [this](const FInputDeviceRay& Click) { OnEdgeLoopDoubleClicked(Click); }
423 Вызывает ParentToolIn->AddInputBehavior(EdgeLoopDoubleClickBehavior, this)
```

<a id="sym-670439"></a>

## UToolMeshSelectorSelectionMechanic::Setup::__anon723f7baa0802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 410 · function

```
UToolMeshSelectorSelectionMechanic::Setup::__anon723f7baa0802(const FInputDeviceState& Input)
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — []
411 Возвращает Input.bShiftKeyDown
```

<a id="sym-670440"></a>

## UToolMeshSelectorSelectionMechanic::Setup::__anon723f7baa0902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 416 · function

```
UToolMeshSelectorSelectionMechanic::Setup::__anon723f7baa0902(const FInputDeviceRay& Click)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — [this]
417 Возвращает OnEdgeLoopDoubleClickHit(Click)
```

<a id="sym-670441"></a>

## UToolMeshSelectorSelectionMechanic::Setup::__anon723f7baa0a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 420 · function

```
UToolMeshSelectorSelectionMechanic::Setup::__anon723f7baa0a02(const FInputDeviceRay& Click)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — [this]
421 Вызывает OnEdgeLoopDoubleClicked(Click)
```

<a id="sym-670442"></a>

## UToolMeshSelectorSelectionMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 426 · function

```
void UToolMeshSelectorSelectionMechanic::Shutdown()
```

AST · строки 426–435

```
428 Если (UInteractiveTool* ParentToolPtr = GetParentTool())
430   Вызывает ParentToolPtr->RemoveInputBehaviorsBySource(this)
432 Записывает в EdgeLoopDoubleClickBehavior значение nullptr
434 Вызывает Super::Shutdown()
```

<a id="sym-670443"></a>

## UToolMeshSelectorSelectionMechanic::OnEdgeLoopDoubleClickHit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 437 · function

```
FInputRayHit UToolMeshSelectorSelectionMechanic::OnEdgeLoopDoubleClickHit(const FInputDeviceRay & ClickPos)
```

AST · строки 437–454

```
439 Если (!bIsEnabled)
441   Возвращает FInputRayHit()
443 Если (!Properties || !Properties->bSelectVertices)
445   Возвращает FInputRayHit()
447 Объявляет — FHitResult OutHit;
448 Объявляет — FGroupTopologySelection HitSelection;
449 Если (!TopologyHitTest(ClickPos.WorldRay, OutHit, HitSelection) || HitSelection.SelectedCornerIDs.IsEmpty())
451   Возвращает FInputRayHit()
453 Возвращает FInputRayHit(0.f)
```

<a id="sym-670444"></a>

## UToolMeshSelectorSelectionMechanic::OnEdgeLoopDoubleClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 456 · function

```
void UToolMeshSelectorSelectionMechanic::OnEdgeLoopDoubleClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 456–536

```
458 Объявляет — using namespace UE::Geometry;
460 Если (!ensure(bIsEnabled))
462   Завершает вызов без значения
464 Если (!Mesh)
466   Завершает вызов без значения
468 Объявляет — FHitResult OutHit;
469 Объявляет — FGroupTopologySelection HitSelection;
470 Если (!TopologyHitTest(ClickPos.WorldRay, OutHit, HitSelection) || HitSelection.SelectedCornerIDs.IsEmpty())
472   Завершает вызов без значения
474 Объявляет — const int32 ClickedVid = *HitSelection.SelectedCornerIDs.CreateConstIterator();
482 Объявляет — int32 SeedMeshEdgeID = INDEX_NONE;
483 Если (LoopWalkTopology && PreviousSingleClickedVertexID != INDEX_NONE && PreviousSingleClickedVertexID != ClickedVid && PersistentSelection.SelectedCornerIDs.Contains(PreviousSingleClickedVertexID))
488   Объявляет — const int32 EdgeID = Mesh->FindEdge(PreviousSingleClickedVertexID, ClickedVid);
489   Если (EdgeID != IndexConstants::InvalidID)
491     Записывает в SeedMeshEdgeID значение EdgeID
495 Объявляет — TSet<int32> NewVerts = PersistentSelection.SelectedCornerIDs;
496 Вызывает NewVerts.Add(ClickedVid)
498 Если (SeedMeshEdgeID != INDEX_NONE)
500   Объявляет — const int32 SeedGroupEdgeID = LoopWalkTopology->FindGroupEdgeID(SeedMeshEdgeID);
501   Если (SeedGroupEdgeID != IndexConstants::InvalidID)
503     Объявляет — FGroupTopologySelection ExpandedEdges;
504     Вызывает ExpandedEdges.SelectedEdgeIDs.Add(SeedGroupEdgeID)
505     Объявляет — FGroupTopologySelector LoopSelector(Mesh, LoopWalkTopology);
506     Вызывает LoopSelector.ExpandSelectionByEdgeLoops(ExpandedEdges)
507     Вызывает LoopSelector.ExpandSelectionByBoundaryLoops(ExpandedEdges)
509     Перебор — for (const int32 GroupEdgeID : ExpandedEdges.SelectedEdgeIDs)
511       Перебор — for (int32 V : LoopWalkTopology->GetGroupEdgeVertices(GroupEdgeID))
513         Вызывает NewVerts.Add(V)
519 Если (NewVerts.Num() == PersistentSelection.SelectedCornerIDs.Num())
521   Завершает вызов без значения
524 Объявляет — FGeometrySelection NewSelection;
525 Записывает в NewSelection.TopologyType значение EGeometryTopologyType::Triangle
526 Записывает в NewSelection.ElementType значение EGeometryElementType::Vertex
527 Перебор — for (int32 V : NewVerts)
529   Вызывает NewSelection.Selection.Add(static_cast<uint64>(V))
532 Вызывает BeginChange()
533 Объявляет — constexpr bool bBroadcast = true;
534 Вызывает SetSelection_AsTriangleTopology(NewSelection, bBroadcast)
535 Вызывает EndChangeAndEmitIfModified()
```

<a id="sym-670445"></a>

## UToolMeshSelectorSelectionMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 538 · function

```
void UToolMeshSelectorSelectionMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 538–580

```
540 Если (!ensure(bIsEnabled))
542   Завершает вызов без значения
548 Объявляет — int32 ClickedCornerID = INDEX_NONE;
549 Если (Properties && Properties->bSelectVertices)
551   Объявляет — FHitResult OutHit;
552   Объявляет — FGroupTopologySelection HitSelection;
553   Если (TopologyHitTest(ClickPos.WorldRay, OutHit, HitSelection, CameraState.bIsOrthographic) && HitSelection.SelectedCornerIDs.Num() == 1)
556     Записывает в ClickedCornerID значение *HitSelection.SelectedCornerIDs.CreateConstIterator()
560 Вызывает Super::OnClicked(ClickPos)
564 Объявляет — const int32 NewLast = (ClickedCornerID != INDEX_NONE && PersistentSelection.SelectedCornerIDs.Contains(ClickedCornerID)) ? ClickedCornerID : INDEX_NONE;
570 Записывает в PreviousSingleClickedVertexID значение LastSingleClickedVertexID
571 Записывает в LastSingleClickedVertexID значение NewLast
575 Если (PreviousSingleClickedVertexID != INDEX_NONE && !PersistentSelection.SelectedCornerIDs.Contains(PreviousSingleClickedVertexID))
578   Записывает в PreviousSingleClickedVertexID значение INDEX_NONE
```

<a id="sym-670446"></a>

## UToolMeshSelectorSelectionMechanic::SetPolygroupTopology

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 582 · function

```
void UToolMeshSelectorSelectionMechanic::SetPolygroupTopology(const UE::Geometry::FGroupTopology * InPolygroupTopology)
```

Выполняет присваивание LoopWalkTopology из InPolygroupTopology. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 582–585

```
584 Записывает в LoopWalkTopology значение InPolygroupTopology
```

<a id="sym-670447"></a>

## UToolMeshSelectorSelectionMechanic::ClearLastSingleClickedVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Private/ToolMeshSelector.cpp, строка 587 · function

```
void UToolMeshSelectorSelectionMechanic::ClearLastSingleClickedVertex()
```

AST · строки 587–591

```
589 Записывает в LastSingleClickedVertexID значение INDEX_NONE
590 Записывает в PreviousSingleClickedVertexID значение INDEX_NONE
```

<a id="sym-670448"></a>

## UAttributeEditorToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 28 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UAttributeEditorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669735)

<a id="sym-670449"></a>

## UAttributeEditorToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 29 · prototype

```
UE_API bool UAttributeEditorToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669736)

<a id="sym-670450"></a>

## UAttributeEditorToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 32 · prototype

```
UE_API const FToolTargetTypeRequirements & UAttributeEditorToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669738)

<a id="sym-670451"></a>

## UAttributeEditorActionPropertySet::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 127 · function

```
void UAttributeEditorActionPropertySet::Initialize(UAttributeEditorTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-670452"></a>

## UAttributeEditorActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 128 · prototype

```
UE_API void UAttributeEditorActionPropertySet::PostAction(EAttributeEditorToolActions Action)
```

[Разбор связанной реализации](symbols-0670.md#sym-669739)

<a id="sym-670453"></a>

## UAttributeEditorNormalsActions::ResetHardNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 140 · function

```
void UAttributeEditorNormalsActions::ResetHardNormals()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::ClearNormals. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает PostAction(EAttributeEditorToolActions::ClearNormals)
```

<a id="sym-670454"></a>

## UAttributeEditorNormalsActions::DiscardTangents

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 147 · function

```
void UAttributeEditorNormalsActions::DiscardTangents()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::DiscardTangents. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает PostAction(EAttributeEditorToolActions::DiscardTangents)
```

<a id="sym-670455"></a>

## UAttributeEditorUVActions::GetUVLayerNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 165 · prototype

```
UE_API TArray<FString> UAttributeEditorUVActions::GetUVLayerNamesFunc()
```

[Разбор связанной реализации](symbols-0670.md#sym-669740)

<a id="sym-670456"></a>

## UAttributeEditorUVActions::ClearAll

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 172 · function

```
void UAttributeEditorUVActions::ClearAll()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::ClearAllUVs. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает PostAction(EAttributeEditorToolActions::ClearAllUVs)
```

<a id="sym-670457"></a>

## UAttributeEditorUVActions::AddNew

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 179 · function

```
void UAttributeEditorUVActions::AddNew()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::AddUVSet. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает PostAction(EAttributeEditorToolActions::AddUVSet)
```

<a id="sym-670458"></a>

## UAttributeEditorUVActions::DeleteSelected

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 186 · function

```
void UAttributeEditorUVActions::DeleteSelected()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::DeleteSelectedUVSet. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает PostAction(EAttributeEditorToolActions::DeleteSelectedUVSet)
```

<a id="sym-670459"></a>

## UAttributeEditorUVActions::DuplicateSelected

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 193 · function

```
void UAttributeEditorUVActions::DuplicateSelected()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::DuplicateSelectedUVSet. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает PostAction(EAttributeEditorToolActions::DuplicateSelectedUVSet)
```

<a id="sym-670460"></a>

## UAttributeEditorLightmapUVActions::Enable

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 220 · function

```
void UAttributeEditorLightmapUVActions::Enable()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::EnableLightmapUVs. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает PostAction(EAttributeEditorToolActions::EnableLightmapUVs)
```

<a id="sym-670461"></a>

## UAttributeEditorLightmapUVActions::Disable

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 226 · function

```
void UAttributeEditorLightmapUVActions::Disable()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::DisableLightmapUVs. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает PostAction(EAttributeEditorToolActions::DisableLightmapUVs)
```

<a id="sym-670462"></a>

## UAttributeEditorLightmapUVActions::Reset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 233 · function

```
void UAttributeEditorLightmapUVActions::Reset()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::ResetLightmapUVChannels. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает PostAction(EAttributeEditorToolActions::ResetLightmapUVChannels)
```

<a id="sym-670463"></a>

## UAttributeEditorNewAttributeActions::AddWeightMapLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 264 · function

```
void UAttributeEditorNewAttributeActions::AddWeightMapLayer()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::AddWeightMapLayer. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает PostAction(EAttributeEditorToolActions::AddWeightMapLayer)
```

<a id="sym-670464"></a>

## UAttributeEditorNewAttributeActions::AddPolyGroupLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 271 · function

```
void UAttributeEditorNewAttributeActions::AddPolyGroupLayer()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::AddPolyGroupLayer. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает PostAction(EAttributeEditorToolActions::AddPolyGroupLayer)
```

<a id="sym-670465"></a>

## UAttributeEditorModifyAttributeActions::GetAttributeNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 288 · prototype

```
UE_API TArray<FString> UAttributeEditorModifyAttributeActions::GetAttributeNamesFunc()
```

[Разбор связанной реализации](symbols-0670.md#sym-669741)

<a id="sym-670466"></a>

## UAttributeEditorModifyAttributeActions::DeleteSelected

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 295 · function

```
void UAttributeEditorModifyAttributeActions::DeleteSelected()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::DeleteAttribute. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает PostAction(EAttributeEditorToolActions::DeleteAttribute)
```

<a id="sym-670467"></a>

## UAttributeEditorCopyAttributeActions::CopyFromTo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 321 · function

```
void UAttributeEditorCopyAttributeActions::CopyFromTo()
```

Передаёт управление PostAction с аргументами EAttributeEditorToolActions::CopyAttributeFromTo. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает PostAction(EAttributeEditorToolActions::CopyAttributeFromTo)
```

<a id="sym-670468"></a>

## UAttributeEditorTool::UAttributeEditorTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 342 · prototype

```
UE_API UAttributeEditorTool::UAttributeEditorTool()
```

[Разбор связанной реализации](symbols-0670.md#sym-669742)

<a id="sym-670469"></a>

## UAttributeEditorTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 344 · prototype

```
UE_API void UAttributeEditorTool::Setup()
```

[Разбор связанной реализации](symbols-0670.md#sym-669743)

<a id="sym-670470"></a>

## UAttributeEditorTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 345 · prototype

```
UE_API void UAttributeEditorTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669753)

<a id="sym-670471"></a>

## UAttributeEditorTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 346 · prototype

```
UE_API void UAttributeEditorTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0670.md#sym-669755)

<a id="sym-670472"></a>

## UAttributeEditorTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 348 · function

```
bool UAttributeEditorTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 348–348

```
348 Возвращает false
```

<a id="sym-670473"></a>

## UAttributeEditorTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 349 · function

```
bool UAttributeEditorTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 349–349

```
349 Возвращает false
```

<a id="sym-670474"></a>

## UAttributeEditorTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 350 · function

```
bool UAttributeEditorTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 350–350

```
350 Возвращает false
```

<a id="sym-670475"></a>

## UAttributeEditorTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 352 · prototype

```
UE_API void UAttributeEditorTool::RequestAction(EAttributeEditorToolActions ActionType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669754)

<a id="sym-670476"></a>

## UAttributeEditorTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 355 · function

```
bool UAttributeEditorTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 355–358

```
357 Возвращает true
```

<a id="sym-670477"></a>

## UAttributeEditorTool::InitializeAttributeLists

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 389 · prototype

```
UE_API void UAttributeEditorTool::InitializeAttributeLists()
```

[Разбор связанной реализации](symbols-0670.md#sym-669752)

<a id="sym-670478"></a>

## UAttributeEditorTool::UpdateAutoGeneratedLightmapUVChannel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 391 · prototype

```
UE_API void UAttributeEditorTool::UpdateAutoGeneratedLightmapUVChannel(UPrimitiveComponent * TargetComponent,int32 NewMaxUVChannels)
```

[Разбор связанной реализации](symbols-0670.md#sym-669770)

<a id="sym-670479"></a>

## UAttributeEditorTool::ClearNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 394 · prototype

```
UE_API void UAttributeEditorTool::ClearNormals()
```

[Разбор связанной реализации](symbols-0670.md#sym-669756)

<a id="sym-670480"></a>

## UAttributeEditorTool::DiscardTangents

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 395 · prototype

```
UE_API void UAttributeEditorTool::DiscardTangents()
```

[Разбор связанной реализации](symbols-0670.md#sym-669757)

<a id="sym-670481"></a>

## UAttributeEditorTool::ClearUVs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 396 · prototype

```
UE_API void UAttributeEditorTool::ClearUVs()
```

[Разбор связанной реализации](symbols-0670.md#sym-669758)

<a id="sym-670482"></a>

## UAttributeEditorTool::DeleteSelectedUVSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 397 · prototype

```
UE_API void UAttributeEditorTool::DeleteSelectedUVSet()
```

[Разбор связанной реализации](symbols-0670.md#sym-669759)

<a id="sym-670483"></a>

## UAttributeEditorTool::DuplicateSelectedUVSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 398 · prototype

```
UE_API void UAttributeEditorTool::DuplicateSelectedUVSet()
```

[Разбор связанной реализации](symbols-0670.md#sym-669761)

<a id="sym-670484"></a>

## UAttributeEditorTool::AddUVSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 399 · prototype

```
UE_API void UAttributeEditorTool::AddUVSet()
```

[Разбор связанной реализации](symbols-0670.md#sym-669760)

<a id="sym-670485"></a>

## UAttributeEditorTool::AddNewAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 400 · prototype

```
UE_API void UAttributeEditorTool::AddNewAttribute()
```

[Разбор связанной реализации](symbols-0670.md#sym-669763)

<a id="sym-670486"></a>

## UAttributeEditorTool::AddNewWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 401 · prototype

```
UE_API void UAttributeEditorTool::AddNewWeightMap()
```

[Разбор связанной реализации](symbols-0670.md#sym-669764)

<a id="sym-670487"></a>

## UAttributeEditorTool::AddNewGroupsLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 402 · prototype

```
UE_API void UAttributeEditorTool::AddNewGroupsLayer()
```

[Разбор связанной реализации](symbols-0670.md#sym-669765)

<a id="sym-670488"></a>

## UAttributeEditorTool::DeleteAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 403 · prototype

```
UE_API void UAttributeEditorTool::DeleteAttribute()
```

[Разбор связанной реализации](symbols-0670.md#sym-669767)

<a id="sym-670489"></a>

## UAttributeEditorTool::ClearAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 404 · prototype

```
UE_API void UAttributeEditorTool::ClearAttribute()
```

[Разбор связанной реализации](symbols-0670.md#sym-669766)

<a id="sym-670490"></a>

## UAttributeEditorTool::SetLightmapUVsEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 405 · prototype

```
UE_API void UAttributeEditorTool::SetLightmapUVsEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0670.md#sym-669768)

<a id="sym-670491"></a>

## UAttributeEditorTool::ResetLightmapUVsChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 406 · prototype

```
UE_API void UAttributeEditorTool::ResetLightmapUVsChannels()
```

[Разбор связанной реализации](symbols-0670.md#sym-669769)

<a id="sym-670492"></a>

## UAttributeEditorTool::AddNewAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 408 · prototype

```
UE_API void UAttributeEditorTool::AddNewAttribute(EAttributeEditorElementType ElemType,EAttributeEditorAttribType AttribType,FName AttributeName)
```

[Разбор связанной реализации](symbols-0670.md#sym-669762)

<a id="sym-670493"></a>

## UAttributeEditorTool::EmitAttributesChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 411 · prototype

```
UE_API void UAttributeEditorTool::EmitAttributesChange()
```

[Разбор связанной реализации](symbols-0670.md#sym-669771)

<a id="sym-670494"></a>

## FAttributeEditor_AttributeListsChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 418 · prototype

```
UE_API void FAttributeEditor_AttributeListsChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0670.md#sym-669772)

<a id="sym-670495"></a>

## FAttributeEditor_AttributeListsChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 419 · prototype

```
UE_API void FAttributeEditor_AttributeListsChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0670.md#sym-669773)

<a id="sym-670496"></a>

## FAttributeEditor_AttributeListsChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/AttributeEditorTool.h, строка 420 · prototype

```
UE_API FString FAttributeEditor_AttributeListsChange::ToString() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669774)

<a id="sym-670497"></a>

## FRecomputeUVsToolDetails::MakeInstance

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/DetailsCustomizations/UVUnwrapToolCustomizations.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FRecomputeUVsToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0670.md#sym-669776)

<a id="sym-670498"></a>

## FRecomputeUVsToolDetails::CustomizeDetails

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/DetailsCustomizations/UVUnwrapToolCustomizations.h, строка 16 · prototype

```
void FRecomputeUVsToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0670.md#sym-669777)

<a id="sym-670499"></a>

## FRecomputeUVsToolDetails::EvaluateLayoutTypeRestrictions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/DetailsCustomizations/UVUnwrapToolCustomizations.h, строка 19 · prototype

```
void FRecomputeUVsToolDetails::EvaluateLayoutTypeRestrictions(TSharedRef<IPropertyHandle> IslandGenerationModeHandle,TSharedRef<IPropertyHandle> UnwrapTypeHandle,TSharedRef<IPropertyHandle> LayoutTypeHandle)
```

[Разбор связанной реализации](symbols-0670.md#sym-669778)

<a id="sym-670500"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/MeshModelingToolsEditorOnly.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshModelingToolsEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-670501"></a>

## FMeshModelingToolsEditorOnlyModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/MeshModelingToolsEditorOnly.h, строка 15 · prototype

```
void FMeshModelingToolsEditorOnlyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0670.md#sym-669780)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-670502"></a>

## FMeshModelingToolsEditorOnlyModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/MeshModelingToolsEditorOnly.h, строка 16 · prototype

```
void FMeshModelingToolsEditorOnlyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0670.md#sym-669781)

<a id="sym-670503"></a>

## FMeshModelingToolsEditorOnlyModule::OnPostEngineInit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/MeshModelingToolsEditorOnly.h, строка 17 · prototype

```
void FMeshModelingToolsEditorOnlyModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0670.md#sym-669782)

<a id="sym-670504"></a>

## UParameterizeMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 34 · prototype

```
UE_API USingleSelectionMeshEditingTool * UParameterizeMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669783)

<a id="sym-670505"></a>

## UParameterizeMeshToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 35 · prototype

```
UE_API bool UParameterizeMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669784)

<a id="sym-670506"></a>

## UParameterizeMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 49 · prototype

```
UE_API void UParameterizeMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0670.md#sym-669786)

<a id="sym-670507"></a>

## UParameterizeMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 50 · prototype

```
UE_API void UParameterizeMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669794)

<a id="sym-670508"></a>

## UParameterizeMeshTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 52 · prototype

```
UE_API void UParameterizeMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0670.md#sym-669795)

<a id="sym-670509"></a>

## UParameterizeMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 53 · prototype

```
UE_API void UParameterizeMeshTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0670.md#sym-669796)

<a id="sym-670510"></a>

## UParameterizeMeshTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 55 · function

```
bool UParameterizeMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-670511"></a>

## UParameterizeMeshTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 56 · function

```
bool UParameterizeMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-670512"></a>

## UParameterizeMeshTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 57 · prototype

```
UE_API bool UParameterizeMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669797)

<a id="sym-670513"></a>

## UParameterizeMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 59 · prototype

```
UE_API void UParameterizeMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0670.md#sym-669792)

<a id="sym-670514"></a>

## UParameterizeMeshTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 62 · function

```
bool UParameterizeMeshTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-670515"></a>

## UParameterizeMeshTool::OnMethodTypeChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 103 · prototype

```
UE_API void UParameterizeMeshTool::OnMethodTypeChanged()
```

[Разбор связанной реализации](symbols-0670.md#sym-669793)

<a id="sym-670516"></a>

## UParameterizeMeshTool::OnPreviewMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ParameterizeMeshTool.h, строка 105 · prototype

```
UE_API void UParameterizeMeshTool::OnPreviewMeshUpdated()
```

[Разбор связанной реализации](symbols-0670.md#sym-669798)

<a id="sym-670517"></a>

## UPolygonOnMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 41 · prototype

```
UE_API USingleSelectionMeshEditingTool * UPolygonOnMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669800)

<a id="sym-670518"></a>

## UPolygonOnMeshToolActionPropertySet::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 145 · function

```
void UPolygonOnMeshToolActionPropertySet::Initialize(UPolygonOnMeshTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-670519"></a>

## UPolygonOnMeshToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 147 · prototype

```
UE_API void UPolygonOnMeshToolActionPropertySet::PostAction(EPolygonOnMeshToolActions Action)
```

[Разбор связанной реализации](symbols-0670.md#sym-669801)

<a id="sym-670520"></a>

## UPolygonOnMeshToolActionPropertySet::DrawPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 151 · function

```
void UPolygonOnMeshToolActionPropertySet::DrawPolygon()
```

Передаёт управление PostAction с аргументами EPolygonOnMeshToolActions::DrawPolygon. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает PostAction(EPolygonOnMeshToolActions::DrawPolygon)
```

<a id="sym-670521"></a>

## UPolygonOnMeshTool::UPolygonOnMeshTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 170 · prototype

```
UE_API UPolygonOnMeshTool::UPolygonOnMeshTool()
```

[Разбор связанной реализации](symbols-0670.md#sym-669802)

<a id="sym-670522"></a>

## UPolygonOnMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 172 · prototype

```
UE_API void UPolygonOnMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0670.md#sym-669804)

<a id="sym-670523"></a>

## UPolygonOnMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 173 · prototype

```
UE_API void UPolygonOnMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669812)

<a id="sym-670524"></a>

## UPolygonOnMeshTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 175 · prototype

```
UE_API void UPolygonOnMeshTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0670.md#sym-669803)

<a id="sym-670525"></a>

## UPolygonOnMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 177 · prototype

```
UE_API void UPolygonOnMeshTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0670.md#sym-669815)

<a id="sym-670526"></a>

## UPolygonOnMeshTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 178 · prototype

```
UE_API void UPolygonOnMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0670.md#sym-669814)

<a id="sym-670527"></a>

## UPolygonOnMeshTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 180 · function

```
bool UPolygonOnMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–180

```
180 Возвращает true
```

<a id="sym-670528"></a>

## UPolygonOnMeshTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 181 · function

```
bool UPolygonOnMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–181

```
181 Возвращает true
```

<a id="sym-670529"></a>

## UPolygonOnMeshTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 182 · prototype

```
UE_API bool UPolygonOnMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669821)

<a id="sym-670530"></a>

## UPolygonOnMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 184 · prototype

```
UE_API void UPolygonOnMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0670.md#sym-669816)

<a id="sym-670531"></a>

## UPolygonOnMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 187 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UPolygonOnMeshTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-670532"></a>

## UPolygonOnMeshTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 190 · prototype

```
UE_API void UPolygonOnMeshTool::RequestAction(EPolygonOnMeshToolActions ActionType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669817)

<a id="sym-670533"></a>

## UPolygonOnMeshTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 198 · prototype

```
UE_API bool UPolygonOnMeshTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0670.md#sym-669823)

<a id="sym-670534"></a>

## UPolygonOnMeshTool::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 201 · prototype

```
UE_API FInputRayHit UPolygonOnMeshTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0670.md#sym-669824)

Комментарий исходника

```
IClickBehaviorTarget API
```

<a id="sym-670535"></a>

## UPolygonOnMeshTool::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 202 · prototype

```
UE_API void UPolygonOnMeshTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0670.md#sym-669825)

<a id="sym-670536"></a>

## UPolygonOnMeshTool::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 205 · prototype

```
UE_API FInputRayHit UPolygonOnMeshTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0670.md#sym-669826)

Комментарий исходника

```
IHoverBehaviorTarget API
```

<a id="sym-670537"></a>

## UPolygonOnMeshTool::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 206 · function

```
void UPolygonOnMeshTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-670538"></a>

## UPolygonOnMeshTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 207 · prototype

```
UE_API bool UPolygonOnMeshTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0670.md#sym-669827)

<a id="sym-670539"></a>

## UPolygonOnMeshTool::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 208 · function

```
void UPolygonOnMeshTool::OnEndHover()
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-670540"></a>

## UPolygonOnMeshTool::UpdatePolygonType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 249 · prototype

```
UE_API void UPolygonOnMeshTool::UpdatePolygonType()
```

[Разбор связанной реализации](symbols-0670.md#sym-669809)

<a id="sym-670541"></a>

## UPolygonOnMeshTool::SetupPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 251 · prototype

```
UE_API void UPolygonOnMeshTool::SetupPreview()
```

[Разбор связанной реализации](symbols-0670.md#sym-669811)

<a id="sym-670542"></a>

## UPolygonOnMeshTool::UpdateDrawPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 252 · prototype

```
UE_API void UPolygonOnMeshTool::UpdateDrawPlane()
```

[Разбор связанной реализации](symbols-0670.md#sym-669810)

<a id="sym-670543"></a>

## UPolygonOnMeshTool::BeginDrawPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 254 · prototype

```
UE_API void UPolygonOnMeshTool::BeginDrawPolygon()
```

[Разбор связанной реализации](symbols-0670.md#sym-669818)

<a id="sym-670544"></a>

## UPolygonOnMeshTool::CompleteDrawPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 255 · prototype

```
UE_API void UPolygonOnMeshTool::CompleteDrawPolygon()
```

[Разбор связанной реализации](symbols-0670.md#sym-669820)

<a id="sym-670545"></a>

## UPolygonOnMeshTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 257 · prototype

```
UE_API void UPolygonOnMeshTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0670.md#sym-669808)

<a id="sym-670546"></a>

## UPolygonOnMeshTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/PolygonOnMeshTool.h, строка 259 · prototype

```
UE_API void UPolygonOnMeshTool::GenerateAsset(const TArray<FDynamicMeshOpResult> & Results)
```

[Разбор связанной реализации](symbols-0670.md#sym-669822)

<a id="sym-670547"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 18 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-670548"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 19 · prototype

```
PREDECLARE_GEOMETRY(typedef TMeshAABBTree3<FDynamicMesh3> FDynamicMeshAABBTree3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-670549"></a>

## USimplifyMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 30 · prototype

```
UE_API USingleSelectionMeshEditingTool * USimplifyMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669829)

<a id="sym-670550"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 44 · prototype

```
ENUM_CLASS_FLAGS(EApplyWeightMapToSimplifyMeasure)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-670551"></a>

## USimplifyMeshToolProperties::USimplifyMeshToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 54 · prototype

```
UE_API USimplifyMeshToolProperties::USimplifyMeshToolProperties()
```

[Разбор связанной реализации](symbols-0670.md#sym-669830)

<a id="sym-670552"></a>

## USimplifyMeshToolProperties::IsPreventNormalFlipsEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 133 · function

```
bool USimplifyMeshToolProperties::IsPreventNormalFlipsEnabled() const
```

AST · строки 133–139

```
135 Возвращает SimplifierType == ESimplifyType::QEM || SimplifierType == ESimplifyType::MinimalExistingVertex || SimplifierType == ESimplifyType::Attribute || SimplifierType == ESimplifyType::MinimalPlanar
```

<a id="sym-670553"></a>

## USimplifyMeshToolProperties::IsPreventTinyTrianglesEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 141 · function

```
bool USimplifyMeshToolProperties::IsPreventTinyTrianglesEnabled() const
```

AST · строки 141–147

```
143 Возвращает SimplifierType == ESimplifyType::QEM || SimplifierType == ESimplifyType::MinimalExistingVertex || SimplifierType == ESimplifyType::Attribute || SimplifierType == ESimplifyType::MinimalPlanar
```

<a id="sym-670554"></a>

## USimplifyMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 163 · prototype

```
UE_API void USimplifyMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0670.md#sym-669831)

<a id="sym-670555"></a>

## USimplifyMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 164 · prototype

```
UE_API void USimplifyMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669839)

<a id="sym-670556"></a>

## USimplifyMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 166 · prototype

```
UE_API void USimplifyMeshTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0670.md#sym-669840)

<a id="sym-670557"></a>

## USimplifyMeshTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 168 · function

```
bool USimplifyMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–168

```
168 Возвращает true
```

<a id="sym-670558"></a>

## USimplifyMeshTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 169 · function

```
bool USimplifyMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–169

```
169 Возвращает true
```

<a id="sym-670559"></a>

## USimplifyMeshTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 170 · prototype

```
UE_API bool USimplifyMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669838)

<a id="sym-670560"></a>

## USimplifyMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 172 · prototype

```
UE_API void USimplifyMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0670.md#sym-669845)

<a id="sym-670561"></a>

## USimplifyMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 175 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> USimplifyMeshTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-670562"></a>

## USimplifyMeshTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SimplifyMeshTool.h, строка 199 · prototype

```
UE_API void USimplifyMeshTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0670.md#sym-669846)

<a id="sym-670563"></a>

## IHotkeyHintProvider::GetHotkeyHints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/IHotkeyHintProvider.h, строка 33 · prototype

```
void IHotkeyHintProvider::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-670564"></a>

## IHotkeyHintProvider::TryAppendCommandHint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/IHotkeyHintProvider.h, строка 38 · function

```
bool IHotkeyHintProvider::TryAppendCommandHint(TArray<FHotkeyHint> & OutHints,const TSharedPtr<const FUICommandInfo> & Command,const TSharedPtr<const FUICommandList> & CommandList=nullptr)
```

AST · строки 38–60

```
42 Если (!Command.IsValid())
44   Возвращает false
46 Если (CommandList.IsValid())
48   Объявляет — const FUIAction* Action = CommandList->GetActionForCommand(Command);
49   Если (!Action || !Action->CanExecute())
51     Возвращает false
54 Объявляет — const TSharedRef<const FInputChord> Chord = Command->GetActiveChord(EMultipleKeyBindingIndex::Primary);
55 Объявляет — const FText ChordText = Chord->IsValidChord() ? Chord->GetInputText() : NSLOCTEXT("HotkeyHintProvider", "UnboundChord", "Unbound");
58 Вызывает OutHints.Add({ Command->GetLabel(), ChordText })
59 Возвращает true
```

<a id="sym-670565"></a>

## IHotkeyHintProvider::TryAppendCommandHint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/IHotkeyHintProvider.h, строка 62 · function

```
bool IHotkeyHintProvider::TryAppendCommandHint(TArray<FHotkeyHint> & OutHints,const FName ContextName,const FName CommandName,const TSharedPtr<const FUICommandList> & CommandList=nullptr)
```

AST · строки 62–69

```
66 Возвращает TryAppendCommandHint(OutHints, FInputBindingManager::Get().FindCommandInContext(ContextName, CommandName), CommandList)
```

<a id="sym-670566"></a>

## ISkeletalMeshGeometryIsolationAwareTool::IsInputIsolationValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/ISkeletalMeshGeometryIsolationAwareTool.h, строка 23 · prototype

```
bool ISkeletalMeshGeometryIsolationAwareTool::IsInputIsolationValidOnOutput() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-670567"></a>

## URefSkeletonPoser::SetRefSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 20 · prototype

```
UE_API void URefSkeletonPoser::SetRefSkeleton(const FReferenceSkeleton & InRefSkeleton)
```

[Разбор связанной реализации](symbols-0670.md#sym-669853)

<a id="sym-670568"></a>

## URefSkeletonPoser::GetRefSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 21 · prototype

```
UE_API const FReferenceSkeleton & URefSkeletonPoser::GetRefSkeleton() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669854)

<a id="sym-670569"></a>

## URefSkeletonPoser::ModifyBoneAdditiveTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 23 · prototype

```
UE_API void URefSkeletonPoser::ModifyBoneAdditiveTransform(int32 BoneIndex,TFunctionRef<void (FTransform &)> InModifyFunc)
```

[Разбор связанной реализации](symbols-0670.md#sym-669855)

<a id="sym-670570"></a>

## URefSkeletonPoser::ClearBoneAdditiveTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 24 · prototype

```
UE_API void URefSkeletonPoser::ClearBoneAdditiveTransform(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-0670.md#sym-669856)

<a id="sym-670571"></a>

## URefSkeletonPoser::ClearAllBoneAdditiveTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 25 · prototype

```
UE_API void URefSkeletonPoser::ClearAllBoneAdditiveTransforms()
```

[Разбор связанной реализации](symbols-0670.md#sym-669857)

<a id="sym-670572"></a>

## URefSkeletonPoser::GetBoneAdditiveTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 27 · prototype

```
UE_API TOptional<FTransform> URefSkeletonPoser::GetBoneAdditiveTransform(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-0670.md#sym-669858)

<a id="sym-670573"></a>

## URefSkeletonPoser::GetComponentSpaceTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 29 · prototype

```
UE_API const TArray<FTransform> & URefSkeletonPoser::GetComponentSpaceTransforms()
```

[Разбор связанной реализации](symbols-0670.md#sym-669859)

<a id="sym-670574"></a>

## URefSkeletonPoser::GetComponentSpaceTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 31 · prototype

```
UE_API const FTransform & URefSkeletonPoser::GetComponentSpaceTransform(const uint32 Index)
```

[Разбор связанной реализации](symbols-0670.md#sym-669860)

<a id="sym-670575"></a>

## URefSkeletonPoser::GetComponentSpaceTransformsRefPose

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 33 · prototype

```
UE_API const TArray<FTransform> & URefSkeletonPoser::GetComponentSpaceTransformsRefPose()
```

[Разбор связанной реализации](symbols-0670.md#sym-669862)

<a id="sym-670576"></a>

## URefSkeletonPoser::BeginPoseChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 35 · prototype

```
UE_API void URefSkeletonPoser::BeginPoseChange()
```

[Разбор связанной реализации](symbols-0670.md#sym-669863)

<a id="sym-670577"></a>

## URefSkeletonPoser::EndPoseChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 36 · prototype

```
UE_API void URefSkeletonPoser::EndPoseChange()
```

[Разбор связанной реализации](symbols-0670.md#sym-669864)

<a id="sym-670578"></a>

## URefSkeletonPoser::IsRecordingPoseChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 37 · prototype

```
UE_API bool URefSkeletonPoser::IsRecordingPoseChange()
```

[Разбор связанной реализации](symbols-0670.md#sym-669865)

<a id="sym-670579"></a>

## URefSkeletonPoser::Invalidate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 40 · prototype

```
void URefSkeletonPoser::Invalidate(const uint32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0670.md#sym-669861)

<a id="sym-670580"></a>

## URefSkeletonPoser::FPoseChange::FPoseChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 53 · prototype

```
URefSkeletonPoser::FPoseChange::FPoseChange(URefSkeletonPoser * InPoser)
```

[Разбор связанной реализации](symbols-0670.md#sym-669848)

<a id="sym-670581"></a>

## URefSkeletonPoser::FPoseChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 58 · prototype

```
FString URefSkeletonPoser::FPoseChange::ToString() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669849)

<a id="sym-670582"></a>

## URefSkeletonPoser::FPoseChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 60 · prototype

```
void URefSkeletonPoser::FPoseChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0670.md#sym-669850)

<a id="sym-670583"></a>

## URefSkeletonPoser::FPoseChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 62 · prototype

```
void URefSkeletonPoser::FPoseChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0670.md#sym-669851)

<a id="sym-670584"></a>

## URefSkeletonPoser::FPoseChange::Close

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/RefSkeletonPoser.h, строка 64 · prototype

```
void URefSkeletonPoser::FPoseChange::Close(URefSkeletonPoser * InPoser)
```

[Разбор связанной реализации](symbols-0670.md#sym-669852)

<a id="sym-670585"></a>

## ReferenceSkeletonTreeLocals::FSkeletonModifierChange::FSkeletonModifierChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 30 · prototype

```
ReferenceSkeletonTreeLocals::FSkeletonModifierChange::FSkeletonModifierChange(const USkeletonModifier * InModifier)
```

[Разбор связанной реализации](symbols-0670.md#sym-669866)

<a id="sym-670586"></a>

## ReferenceSkeletonTreeLocals::FSkeletonModifierChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 32 · function

```
FString ReferenceSkeletonTreeLocals::FSkeletonModifierChange::ToString() const
```

AST · строки 32–35

```
34 Возвращает FString(TEXT("Edit Skeleton"))
```

<a id="sym-670587"></a>

## ReferenceSkeletonTreeLocals::FSkeletonModifierChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 37 · prototype

```
void ReferenceSkeletonTreeLocals::FSkeletonModifierChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0670.md#sym-669868)

<a id="sym-670588"></a>

## ReferenceSkeletonTreeLocals::FSkeletonModifierChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 38 · prototype

```
void ReferenceSkeletonTreeLocals::FSkeletonModifierChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0670.md#sym-669869)

<a id="sym-670589"></a>

## ReferenceSkeletonTreeLocals::FSkeletonModifierChange::StoreSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 40 · prototype

```
void ReferenceSkeletonTreeLocals::FSkeletonModifierChange::StoreSkeleton(const USkeletonModifier * InModifier)
```

[Разбор связанной реализации](symbols-0670.md#sym-669867)

<a id="sym-670590"></a>

## FBoneElement::FBoneElement

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 62 · prototype

```
FBoneElement::FBoneElement(const FName & InBoneName,TWeakObjectPtr<USkeletonModifier> InModifier)
```

[Разбор связанной реализации](symbols-0670.md#sym-669873)

<a id="sym-670591"></a>

## FBoneElement::RequestRename

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 72 · prototype

```
void FBoneElement::RequestRename(const ReferenceSkeletonTreeLocals::EBoneRenameType InRenameType) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669874)

<a id="sym-670592"></a>

## FBoneElement::DECLARE_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 74 · prototype

```
FBoneElement::DECLARE_DELEGATE_OneParam(FOnRenameRequested,const ReferenceSkeletonTreeLocals::EBoneRenameType)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested,const ReferenceSkeletonTreeLocals::EBoneRenameType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-670593"></a>

## FBoneElement::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 77 · prototype

```
FBoneElement::DECLARE_DELEGATE_TwoParams(FOnRenamed,const FName,const FName)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenamed,const FName,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-670594"></a>

## FRefSkeletonTreeDelegates::FRefSkeletonTreeDelegates

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 92 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRefSkeletonTreeDelegates::FRefSkeletonTreeDelegates()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-670595"></a>

## FRefSkeletonTreeDelegates::FRefSkeletonTreeDelegates

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 93 · prototype

```
FRefSkeletonTreeDelegates::FRefSkeletonTreeDelegates(const FRefSkeletonTreeDelegates &)
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-670596"></a>

## FRefSkeletonTreeDelegates::FRefSkeletonTreeDelegates

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 94 · prototype

```
FRefSkeletonTreeDelegates::FRefSkeletonTreeDelegates(FRefSkeletonTreeDelegates &&)
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-670597"></a>

## FRefSkeletonTreeDelegates::operator =

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 95 · prototype

```
FRefSkeletonTreeDelegates & FRefSkeletonTreeDelegates::operator =(const FRefSkeletonTreeDelegates &)
```

Явное объявление · строки 95–95

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-670598"></a>

## FRefSkeletonTreeDelegates::operator =

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 96 · prototype

```
FRefSkeletonTreeDelegates & FRefSkeletonTreeDelegates::operator =(FRefSkeletonTreeDelegates &&)
```

Явное объявление · строки 96–96

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-670599"></a>

## FRefSkeletonTreeDelegates::DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 106 · prototype

```
FRefSkeletonTreeDelegates::DECLARE_DELEGATE_ThreeParams(FOnBoneElementNameCommitted,const FText &,ETextCommit::Type,TSharedRef<FBoneElement>)
```

Явное объявление · строки 106–106

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBoneElementNameCommitted,const FText &,ETextCommit::Type,TSharedRef<FBoneElement>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-670600"></a>

## FRefSkeletonTreeDelegates::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 110 · prototype

```
FRefSkeletonTreeDelegates::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGetRowWidget,FName)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGetRowWidget,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-670601"></a>

## FRefSkeletonTreeDelegates::DECLARE_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 113 · prototype

```
FRefSkeletonTreeDelegates::DECLARE_DELEGATE_OneParam(FOnExtendCommandList,TSharedPtr<FUICommandList>)
```

Явное объявление · строки 113–113

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExtendCommandList,TSharedPtr<FUICommandList>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-670602"></a>

## FRefSkeletonTreeDelegates::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 116 · prototype

```
FRefSkeletonTreeDelegates::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnExtendContextMenu,FMenuBuilder &)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnExtendContextMenu,FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-670603"></a>

## SBoneItem::SLATE_BEGIN_ARGS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 122 · function

```
SBoneItem::SLATE_BEGIN_ARGS(SBoneItem)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-670604"></a>

## SBoneItem::SLATE_ARGUMENT

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 123 · prototype

```
SBoneItem::SLATE_ARGUMENT(TWeakPtr<FBoneElement>,TreeElement)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-670605"></a>

## SBoneItem::Construct

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 133 · prototype

```
void SBoneItem::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0670.md#sym-669876)

Комментарий исходника

```
Slate construction function
```

<a id="sym-670606"></a>

## SBoneItem::HandleOnRenameRequested

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 135 · prototype

```
void SBoneItem::HandleOnRenameRequested(const ReferenceSkeletonTreeLocals::EBoneRenameType InType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669879)

<a id="sym-670607"></a>

## SBoneItem::OnVerifyNameChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 139 · prototype

```
bool SBoneItem::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669880)

<a id="sym-670608"></a>

## SBoneItem::OnTextCommitted

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 140 · prototype

```
void SBoneItem::OnTextCommitted(const FText & Text,ETextCommit::Type TextCommitType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669881)

<a id="sym-670609"></a>

## SBoneItem::OnEnterEditingMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 142 · prototype

```
void SBoneItem::OnEnterEditingMode()
```

[Разбор связанной реализации](symbols-0670.md#sym-669882)

<a id="sym-670610"></a>

## SBoneItem::OnExitEditingMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 143 · prototype

```
void SBoneItem::OnExitEditingMode()
```

[Разбор связанной реализации](symbols-0670.md#sym-669883)

<a id="sym-670611"></a>

## SBoneItem::GetTextColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 145 · prototype

```
FSlateColor SBoneItem::GetTextColor(FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0670.md#sym-669878)

<a id="sym-670612"></a>

## SBoneItem::GetName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 147 · prototype

```
FText SBoneItem::GetName() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669884)

<a id="sym-670613"></a>

## FBoneItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 163 · prototype

```
FBoneItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FBoneItemDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-670614"></a>

## FBoneItemDragDropOp::GetDefaultDecorator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 168 · prototype

```
TSharedPtr<SWidget> FBoneItemDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669888)

Комментарий исходника

```
FDecoratedDragDropOp interface
```

<a id="sym-670615"></a>

## SReferenceSkeletonRow::SLATE_BEGIN_ARGS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 177 · function

```
SReferenceSkeletonRow::SLATE_BEGIN_ARGS(SReferenceSkeletonRow)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-670616"></a>

## SReferenceSkeletonRow::SLATE_ARGUMENT

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 178 · prototype

```
SReferenceSkeletonRow::SLATE_ARGUMENT(TWeakObjectPtr<USkeletonModifier>,WeakModifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-670617"></a>

## SReferenceSkeletonRow::GenerateWidgetForColumn

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 188 · prototype

```
TSharedRef<SWidget> SReferenceSkeletonRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0670.md#sym-669886)

Комментарий исходника

```
SMultiColumnTableRow interface
```

<a id="sym-670618"></a>

## FReferenceSkeletonWidgetNotifier::FReferenceSkeletonWidgetNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 203 · prototype

```
FReferenceSkeletonWidgetNotifier::FReferenceSkeletonWidgetNotifier(TSharedRef<SReferenceSkeletonTree> InTree)
```

[Разбор связанной реализации](symbols-0670.md#sym-669939)

<a id="sym-670619"></a>

## FReferenceSkeletonWidgetNotifier::HandleNotification

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 204 · prototype

```
void FReferenceSkeletonWidgetNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669940)

<a id="sym-670620"></a>

## SReferenceSkeletonTree::SLATE_BEGIN_ARGS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 215 · function

```
SReferenceSkeletonTree::SLATE_BEGIN_ARGS(SReferenceSkeletonTree)
```

AST · строки 215–217

```
216 Инициализирует — : _bIsReadOnly(false)
217 Пустое тело функции.
```

<a id="sym-670621"></a>

## SReferenceSkeletonTree::SLATE_ARGUMENT

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 218 · prototype

```
SReferenceSkeletonTree::SLATE_ARGUMENT(TWeakObjectPtr<USkeletonModifier>,Modifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-670622"></a>

## SReferenceSkeletonTree::~SReferenceSkeletonTree

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 224 · prototype

```
UE_API SReferenceSkeletonTree::~SReferenceSkeletonTree()
```

[Разбор связанной реализации](symbols-0670.md#sym-669891)

<a id="sym-670623"></a>

## SReferenceSkeletonTree::Construct

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 227 · prototype

```
UE_API void SReferenceSkeletonTree::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0670.md#sym-669892)

Комментарий исходника

```
Slate construction function
```

<a id="sym-670624"></a>

## SReferenceSkeletonTree::PostUndo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 229 · prototype

```
void SReferenceSkeletonTree::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0670.md#sym-669894)

<a id="sym-670625"></a>

## SReferenceSkeletonTree::PostRedo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 230 · prototype

```
void SReferenceSkeletonTree::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0670.md#sym-669895)

<a id="sym-670626"></a>

## SReferenceSkeletonTree::GetSelectedBoneNames

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 233 · prototype

```
UE_API void SReferenceSkeletonTree::GetSelectedBoneNames(TArray<FName> & OutSelectedBoneNames) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669914)

Комментарий исходника

```
Selection
```

<a id="sym-670627"></a>

## SReferenceSkeletonTree::GetSelectedItems

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 234 · prototype

```
TArray<TSharedPtr<FBoneElement>> SReferenceSkeletonTree::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669899)

<a id="sym-670628"></a>

## SReferenceSkeletonTree::HasSelectedItems

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 235 · prototype

```
bool SReferenceSkeletonTree::HasSelectedItems() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669900)

<a id="sym-670629"></a>

## SReferenceSkeletonTree::SelectItemFromNames

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 236 · prototype

```
UE_API void SReferenceSkeletonTree::SelectItemFromNames(const TArray<FName> & InBoneNames,bool bFrameSelection=false)
```

[Разбор связанной реализации](symbols-0670.md#sym-669916)

<a id="sym-670630"></a>

## SReferenceSkeletonTree::GetNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 238 · prototype

```
UE_API TSharedPtr<ISkeletalMeshNotifier> SReferenceSkeletonTree::GetNotifier()
```

[Разбор связанной реализации](symbols-0670.md#sym-669917)

<a id="sym-670631"></a>

## SReferenceSkeletonTree::OnKeyDown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 242 · prototype

```
FReply SReferenceSkeletonTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0670.md#sym-669935)

Комментарий исходника

```
SWidget interface
```

<a id="sym-670632"></a>

## SReferenceSkeletonTree::BindCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 245 · prototype

```
void SReferenceSkeletonTree::BindCommands()
```

[Разбор связанной реализации](symbols-0670.md#sym-669901)

<a id="sym-670633"></a>

## SReferenceSkeletonTree::AddItemToSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 247 · prototype

```
void SReferenceSkeletonTree::AddItemToSelection(const TSharedPtr<FBoneElement> & InItem)
```

[Разбор связанной реализации](symbols-0670.md#sym-669896)

<a id="sym-670634"></a>

## SReferenceSkeletonTree::RemoveItemFromSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 248 · prototype

```
void SReferenceSkeletonTree::RemoveItemFromSelection(const TSharedPtr<FBoneElement> & InItem)
```

[Разбор связанной реализации](symbols-0670.md#sym-669897)

<a id="sym-670635"></a>

## SReferenceSkeletonTree::ReplaceItemInSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 249 · prototype

```
void SReferenceSkeletonTree::ReplaceItemInSelection(const FText & OldName,const FText & NewName)
```

[Разбор связанной реализации](symbols-0670.md#sym-669898)

<a id="sym-670636"></a>

## SReferenceSkeletonTree::HandleNewBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 252 · prototype

```
void SReferenceSkeletonTree::HandleNewBone()
```

[Разбор связанной реализации](symbols-0670.md#sym-669902)

Комментарий исходника

```
Create, Rename, Delete, Parent bones
```

<a id="sym-670637"></a>

## SReferenceSkeletonTree::CanAddNewBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 253 · prototype

```
bool SReferenceSkeletonTree::CanAddNewBone() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669903)

<a id="sym-670638"></a>

## SReferenceSkeletonTree::HandleRenameBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 254 · prototype

```
void SReferenceSkeletonTree::HandleRenameBone(const ReferenceSkeletonTreeLocals::EBoneRenameType InRenameType) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669918)

<a id="sym-670639"></a>

## SReferenceSkeletonTree::CanRenameBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 255 · prototype

```
bool SReferenceSkeletonTree::CanRenameBone() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669919)

<a id="sym-670640"></a>

## SReferenceSkeletonTree::HandleDeleteBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 256 · prototype

```
void SReferenceSkeletonTree::HandleDeleteBone()
```

[Разбор связанной реализации](symbols-0670.md#sym-669904)

<a id="sym-670641"></a>

## SReferenceSkeletonTree::CanDeleteBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 257 · prototype

```
bool SReferenceSkeletonTree::CanDeleteBone() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669905)

<a id="sym-670642"></a>

## SReferenceSkeletonTree::HandleUnParentBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 258 · prototype

```
void SReferenceSkeletonTree::HandleUnParentBone()
```

[Разбор связанной реализации](symbols-0670.md#sym-669906)

<a id="sym-670643"></a>

## SReferenceSkeletonTree::CanUnParentBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 259 · prototype

```
bool SReferenceSkeletonTree::CanUnParentBone() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669907)

<a id="sym-670644"></a>

## SReferenceSkeletonTree::HandleCopyBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 262 · prototype

```
void SReferenceSkeletonTree::HandleCopyBones() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669908)

Комментарий исходника

```
Copy & Paste
```

<a id="sym-670645"></a>

## SReferenceSkeletonTree::CanCopyBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 263 · prototype

```
bool SReferenceSkeletonTree::CanCopyBones() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669909)

<a id="sym-670646"></a>

## SReferenceSkeletonTree::HandlePasteBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 264 · prototype

```
void SReferenceSkeletonTree::HandlePasteBones(const bool bUsingGlobalTransforms)
```

[Разбор связанной реализации](symbols-0670.md#sym-669910)

<a id="sym-670647"></a>

## SReferenceSkeletonTree::CanPasteBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 265 · prototype

```
bool SReferenceSkeletonTree::CanPasteBones() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669911)

<a id="sym-670648"></a>

## SReferenceSkeletonTree::HandleDuplicateBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 266 · prototype

```
void SReferenceSkeletonTree::HandleDuplicateBones()
```

[Разбор связанной реализации](symbols-0670.md#sym-669912)

<a id="sym-670649"></a>

## SReferenceSkeletonTree::CanDuplicateBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 267 · prototype

```
bool SReferenceSkeletonTree::CanDuplicateBones() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669913)

<a id="sym-670650"></a>

## SReferenceSkeletonTree::OnFilterTextChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 270 · prototype

```
void SReferenceSkeletonTree::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0670.md#sym-669924)

Комментарий исходника

```
Filter
```

<a id="sym-670651"></a>

## SReferenceSkeletonTree::RefreshTreeView

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 273 · prototype

```
void SReferenceSkeletonTree::RefreshTreeView(bool IsInitialSetup=false)
```

[Разбор связанной реализации](symbols-0670.md#sym-669925)

Комментарий исходника

```
Callbacks
```

<a id="sym-670652"></a>

## SReferenceSkeletonTree::HandleGetChildrenForTree

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 274 · prototype

```
void SReferenceSkeletonTree::HandleGetChildrenForTree(TSharedPtr<FBoneElement> InItem,TArray<TSharedPtr<FBoneElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0670.md#sym-669927)

<a id="sym-670653"></a>

## SReferenceSkeletonTree::OnSelectionChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 275 · prototype

```
void SReferenceSkeletonTree::OnSelectionChanged(TSharedPtr<FBoneElement> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0670.md#sym-669928)

<a id="sym-670654"></a>

## SReferenceSkeletonTree::CreateAddNewMenu

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 277 · prototype

```
TSharedRef<SWidget> SReferenceSkeletonTree::CreateAddNewMenu()
```

[Разбор связанной реализации](symbols-0670.md#sym-669929)

<a id="sym-670655"></a>

## SReferenceSkeletonTree::GetAddNewButtonVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 278 · prototype

```
EVisibility SReferenceSkeletonTree::GetAddNewButtonVisibility() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669930)

<a id="sym-670656"></a>

## SReferenceSkeletonTree::CreateContextMenu

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 279 · prototype

```
TSharedPtr<SWidget> SReferenceSkeletonTree::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0670.md#sym-669931)

<a id="sym-670657"></a>

## SReferenceSkeletonTree::OnItemDoubleClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 281 · prototype

```
void SReferenceSkeletonTree::OnItemDoubleClicked(TSharedPtr<FBoneElement> InItem)
```

[Разбор связанной реализации](symbols-0670.md#sym-669932)

<a id="sym-670658"></a>

## SReferenceSkeletonTree::OnSetExpansionRecursive

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 282 · prototype

```
void SReferenceSkeletonTree::OnSetExpansionRecursive(TSharedPtr<FBoneElement> InItem,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0670.md#sym-669933)

<a id="sym-670659"></a>

## SReferenceSkeletonTree::SetExpansionRecursive

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 283 · prototype

```
void SReferenceSkeletonTree::SetExpansionRecursive(TSharedPtr<FBoneElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0670.md#sym-669934)

<a id="sym-670660"></a>

## SReferenceSkeletonTree::OnDragDetected

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 286 · prototype

```
FReply SReferenceSkeletonTree::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0670.md#sym-669936)

Комментарий исходника

```
Delegates
```

<a id="sym-670661"></a>

## SReferenceSkeletonTree::OnCanAcceptDrop

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 287 · prototype

```
TOptional<EItemDropZone> SReferenceSkeletonTree::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FBoneElement> TargetItem)
```

[Разбор связанной реализации](symbols-0670.md#sym-669937)

<a id="sym-670662"></a>

## SReferenceSkeletonTree::OnAcceptDrop

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 288 · prototype

```
FReply SReferenceSkeletonTree::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FBoneElement> TargetItem)
```

[Разбор связанной реализации](symbols-0670.md#sym-669938)

<a id="sym-670663"></a>

## SReferenceSkeletonTree::OnBoneRenamed

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 289 · prototype

```
void SReferenceSkeletonTree::OnBoneRenamed(const FName InOldName,const FName InNewName) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669920)

<a id="sym-670664"></a>

## SReferenceSkeletonTree::OnBoneElementNameCommitted

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 291 · prototype

```
void SReferenceSkeletonTree::OnBoneElementNameCommitted(const FText & InText,ETextCommit::Type InCommitType,TSharedRef<FBoneElement> BoneElement)
```

[Разбор связанной реализации](symbols-0670.md#sym-669921)

<a id="sym-670665"></a>

## SReferenceSkeletonTree::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 299 · prototype

```
void SReferenceSkeletonTree::BeginChange()
```

[Разбор связанной реализации](symbols-0670.md#sym-669941)

Комментарий исходника

```
undo
```

<a id="sym-670666"></a>

## SReferenceSkeletonTree::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 300 · prototype

```
void SReferenceSkeletonTree::EndChange()
```

[Разбор связанной реализации](symbols-0670.md#sym-669942)

<a id="sym-670667"></a>

## SReferenceSkeletonTree::CancelChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SReferenceSkeletonTree.h, строка 301 · prototype

```
void SReferenceSkeletonTree::CancelChange()
```

[Разбор связанной реализации](symbols-0670.md#sym-669943)

<a id="sym-670668"></a>

## ISkeletalMeshEditingInterface::GetNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 48 · prototype

```
UE_API TSharedPtr<ISkeletalMeshNotifier> ISkeletalMeshEditingInterface::GetNotifier()
```

[Разбор связанной реализации](symbols-0670.md#sym-669944)

<a id="sym-670669"></a>

## ISkeletalMeshEditingInterface::NeedsNotification

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 49 · prototype

```
UE_API bool ISkeletalMeshEditingInterface::NeedsNotification() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669945)

<a id="sym-670670"></a>

## ISkeletalMeshEditingInterface::CanModifySkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 51 · prototype

```
UE_API bool ISkeletalMeshEditingInterface::CanModifySkeleton() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669946)

<a id="sym-670671"></a>

## ISkeletalMeshEditingInterface::GetCustomSkeletonTreeWidget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 52 · prototype

```
UE_API TSharedPtr<SWidget> ISkeletalMeshEditingInterface::GetCustomSkeletonTreeWidget(TSharedPtr<ISkeletalMeshEditorBinding> EditorBinding)
```

[Разбор связанной реализации](symbols-0670.md#sym-669947)

<a id="sym-670672"></a>

## ISkeletalMeshEditingInterface::HandleSkeletalMeshModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 56 · prototype

```
void ISkeletalMeshEditingInterface::HandleSkeletalMeshModified(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-670673"></a>

## FSkeletalMeshToolNotifier::FSkeletalMeshToolNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 71 · prototype

```
FSkeletalMeshToolNotifier::FSkeletalMeshToolNotifier(TWeakInterfacePtr<ISkeletalMeshEditingInterface> InInterface)
```

[Разбор связанной реализации](symbols-0670.md#sym-669948)

<a id="sym-670674"></a>

## FSkeletalMeshToolNotifier::HandleNotification

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 72 · prototype

```
void FSkeletalMeshToolNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0670.md#sym-669949)

<a id="sym-670675"></a>

## HBoneHitProxy::DECLARE_HIT_PROXY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 84 · prototype

```
HBoneHitProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-670676"></a>

## HBoneHitProxy::HBoneHitProxy

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 89 · function

```
HBoneHitProxy::HBoneHitProxy(int32 InBoneIndex,FName InBoneName)
```

AST · строки 89–93

```
90 Инициализирует — : HHitProxy(HPP_Foreground) , BoneIndex(InBoneIndex) , BoneName(InBoneName)
93 Пустое тело функции.
```

<a id="sym-670677"></a>

## HBoneHitProxy::GetMouseCursor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 95 · function

```
EMouseCursor::Type HBoneHitProxy::GetMouseCursor()
```

AST · строки 95–95

```
95 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-670678"></a>

## USkeletalMeshGizmoContextObjectBase::GetNewWrapper

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 108 · prototype

```
USkeletalMeshGizmoWrapperBase * USkeletalMeshGizmoContextObjectBase::GetNewWrapper(UInteractiveToolManager * InToolManager,UObject * Outer=nullptr,IGizmoStateTarget * InStateTarget=nullptr,const TScriptInterface<ITransformGizmoSource> & GizmoSource=nullptr)
```

Явное объявление · строки 108–108

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-670679"></a>

## USkeletalMeshGizmoWrapperBase::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 127 · prototype

```
void USkeletalMeshGizmoWrapperBase::Initialize(const FTransform & InTransform=FTransform::Identity,const EToolContextCoordinateSystem & InTransformMode=EToolContextCoordinateSystem::Local)
```

Явное объявление · строки 127–127

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-670680"></a>

## USkeletalMeshEditorContextObjectBase::GetEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 154 · prototype

```
EMeshLODIdentifier USkeletalMeshEditorContextObjectBase::GetEditingLOD()
```

Явное объявление · строки 154–154

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-670681"></a>

## USkeletalMeshEditorContextObjectBase::GetMorphTargetWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 161 · prototype

```
TMap<FName,float> USkeletalMeshEditorContextObjectBase::GetMorphTargetWeights()
```

Явное объявление · строки 161–161

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-670682"></a>

## USkeletalMeshEditorContextObjectBase::NotifyMorphTargetEdited

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 162 · prototype

```
void USkeletalMeshEditorContextObjectBase::NotifyMorphTargetEdited()
```

Явное объявление · строки 162–162

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-670683"></a>

## USkeletalMeshEditorContextObjectBase::GetBaseMeshSymmetry

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 166 · function

```
const UE::Geometry::FMeshPlanarSymmetry * USkeletalMeshEditorContextObjectBase::GetBaseMeshSymmetry()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 166–166

```
166 Возвращает nullptr
```

<a id="sym-670684"></a>

## USkeletalMeshEditorContextObjectBase::GetIsolatedTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshEditingInterface.h, строка 168 · function

```
const TArray<int32> & USkeletalMeshEditorContextObjectBase::GetIsolatedTriangles() const
```

Границы Ctags · строки 168–168

```
168 Объявляет — static const TArray<int32> Empty;
168 Возвращает Empty
```

<a id="sym-670685"></a>

## USkeletalMeshModelingToolsEditorSettings::SetLocalRotationAxisLength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshModelingToolsEditorSettings.h, строка 19 · function

```
UE_API void USkeletalMeshModelingToolsEditorSettings::SetLocalRotationAxisLength(const float InLocalRotationAxisLength)
```

Выполняет присваивание LocalRotationAxisLength из InLocalRotationAxisLength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–19

```
19 Записывает в LocalRotationAxisLength значение InLocalRotationAxisLength
```

<a id="sym-670686"></a>

## USkeletalMeshModelingToolsEditorSettings::GetLocalRotationAxisLength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshModelingToolsEditorSettings.h, строка 22 · function

```
UE_API float USkeletalMeshModelingToolsEditorSettings::GetLocalRotationAxisLength() const
```

AST · строки 22–22

```
22 Возвращает LocalRotationAxisLength
```

<a id="sym-670687"></a>

## USkeletalMeshModelingToolsEditorSettings::SetLocalRotationAxisThickness

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshModelingToolsEditorSettings.h, строка 25 · function

```
UE_API void USkeletalMeshModelingToolsEditorSettings::SetLocalRotationAxisThickness(const float InLocalRotationAxisThickness)
```

Выполняет присваивание LocalRotationAxisThickness из InLocalRotationAxisThickness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в LocalRotationAxisThickness значение InLocalRotationAxisThickness
```

<a id="sym-670688"></a>

## USkeletalMeshModelingToolsEditorSettings::GetLocalRotationAxisThickness

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshModelingToolsEditorSettings.h, строка 28 · function

```
UE_API float USkeletalMeshModelingToolsEditorSettings::GetLocalRotationAxisThickness() const
```

AST · строки 28–28

```
28 Возвращает LocalRotationAxisThickness
```

<a id="sym-670689"></a>

## USkeletalMeshModelingToolsEditorSettings::SetShowAllLocalRotationAxes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshModelingToolsEditorSettings.h, строка 31 · function

```
UE_API void USkeletalMeshModelingToolsEditorSettings::SetShowAllLocalRotationAxes(const bool InShowAllLocalRotationAxes)
```

Выполняет присваивание bShowAllLocalRotationAxes из InShowAllLocalRotationAxes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bShowAllLocalRotationAxes значение InShowAllLocalRotationAxes
```

<a id="sym-670690"></a>

## USkeletalMeshModelingToolsEditorSettings::GetShowAllLocalRotationAxes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshModelingToolsEditorSettings.h, строка 34 · function

```
UE_API bool USkeletalMeshModelingToolsEditorSettings::GetShowAllLocalRotationAxes() const
```

AST · строки 34–34

```
34 Возвращает bShowAllLocalRotationAxes
```

<a id="sym-670691"></a>

## SkeletalMeshToolsHelper::SetupPreviewTangentMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 31 · prototype

```
UE_API void SkeletalMeshToolsHelper::SetupPreviewTangentMode(UDynamicMeshComponent * Component)
```

[Разбор связанной реализации](symbols-0670.md#sym-669950)

Комментарий исходника

```
Sets tangent mode for the provided preview mesh based on if there is a valid tangent overlay.
```

<a id="sym-670692"></a>

## SkeletalMeshToolsHelper::GetUnposedMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 36 · prototype

```
UE_API void SkeletalMeshToolsHelper::GetUnposedMesh(TFunctionRef<void (FVertInfo,const FVector &)> WriteFunc,TFunctionRef<FVector (int32)> GetPosedVertexFunc,const FDynamicMesh3 & SourceMesh,const TArray<FMatrix> & BoneMatrices,FName SkinWeightProfile,const TMap<FName,float> & MorphTargetWeights,const TArray<int32> & VertArray={} )
```

[Разбор связанной реализации](symbols-0670.md#sym-669951)

Комментарий исходника

```
Unposes a mesh: for each SourceMesh vertex (or those in VertArray), reads the posed position
via GetPosedVertexFunc, removes skin transform, removes morph contributions in MorphTargetWeights
using deltas from SourceMesh, and emits the resulting ref-pose position via WriteFunc.
```

<a id="sym-670693"></a>

## SkeletalMeshToolsHelper::GetPosedMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 47 · prototype

```
UE_API void SkeletalMeshToolsHelper::GetPosedMesh(TFunctionRef<void (FVertInfo,const FVector &)> WriteFunc,const FDynamicMesh3 & SourceMesh,const TArray<FMatrix> & BoneMatrices,FName SkinWeightProfile,const TMap<FName,float> & MorphTargetWeights,const TArray<int32> & VertArray={} )
```

[Разбор связанной реализации](symbols-0670.md#sym-669953)

<a id="sym-670694"></a>

## SkeletalMeshToolsHelper::ComputeBoneMatrices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 56 · prototype

```
UE_API TArray<FMatrix> SkeletalMeshToolsHelper::ComputeBoneMatrices(const TArray<FTransform> & ComponentSpaceTransformsRefPose,const TArray<FTransform> & ComponentSpaceTransforms)
```

[Разбор связанной реализации](symbols-0670.md#sym-669955)

<a id="sym-670695"></a>

## SkeletalMeshToolsHelper::FMeshMorphTargetChange::FMeshMorphTargetChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 71 · prototype

```
SkeletalMeshToolsHelper::FMeshMorphTargetChange::FMeshMorphTargetChange()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-670696"></a>

## SkeletalMeshToolsHelper::FMeshMorphTargetChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 73 · prototype

```
UE_API FString SkeletalMeshToolsHelper::FMeshMorphTargetChange::ToString() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669959)

<a id="sym-670697"></a>

## SkeletalMeshToolsHelper::FMeshMorphTargetChange::ApplyChangeToMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 74 · prototype

```
UE_API void SkeletalMeshToolsHelper::FMeshMorphTargetChange::ApplyChangeToMesh(UE::Geometry::FDynamicMesh3 * Mesh,bool bRevert) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669960)

<a id="sym-670698"></a>

## SkeletalMeshToolsHelper::MirrorMorphTargetOnMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 84 · prototype

```
UE_API void SkeletalMeshToolsHelper::MirrorMorphTargetOnMesh(UE::Geometry::FDynamicMesh3 & Mesh,FName MorphTargetName,const UE::Geometry::FMeshPlanarSymmetry & Symmetry,FMeshMorphTargetChange * OutDeltaChange=nullptr)
```

[Разбор связанной реализации](symbols-0670.md#sym-669965)

Комментарий исходника

```
Mirror MorphTargetName's deltas on Mesh across Symmetry's plane in place. Positive side is the
source; negative side receives the reflected delta. On-plane vertices have their delta snapped
to the plane.

Pass OutDeltaChange to capture the per-vertex before/after for an undo record. Pass nullptr
when the caller has its own change tracking (e.g. USkeletalMeshBackedDynamicMeshComponent's
FChangeScope + MorphTargetChangeTracker).
```

<a id="sym-670699"></a>

## SkeletalMeshToolsHelper::FPoseChangeDetector::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 108 · prototype

```
SkeletalMeshToolsHelper::FPoseChangeDetector::DECLARE_MULTICAST_DELEGATE_OneParam(FNotifier,FPayload)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FNotifier,FPayload). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-670700"></a>

## SkeletalMeshToolsHelper::FPoseChangeDetector::CheckPose

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 110 · prototype

```
UE_API void SkeletalMeshToolsHelper::FPoseChangeDetector::CheckPose(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights)
```

[Разбор связанной реализации](symbols-0670.md#sym-669956)

<a id="sym-670701"></a>

## SkeletalMeshToolsHelper::FPoseChangeDetector::GetNotifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletalMeshToolsHelper.h, строка 111 · prototype

```
UE_API FNotifier & SkeletalMeshToolsHelper::FPoseChangeDetector::GetNotifier()
```

[Разбор связанной реализации](symbols-0670.md#sym-669958)

<a id="sym-670702"></a>

## SkeletonEditingTool::FRefSkeletonChange::FRefSkeletonChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 45 · prototype

```
UE_API SkeletonEditingTool::FRefSkeletonChange::FRefSkeletonChange(const USkeletonEditingTool * InTool)
```

[Разбор связанной реализации](symbols-0670.md#sym-669967)

<a id="sym-670703"></a>

## SkeletonEditingTool::FRefSkeletonChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 47 · function

```
FString SkeletonEditingTool::FRefSkeletonChange::ToString() const
```

AST · строки 47–50

```
49 Возвращает FString(TEXT("Edit Skeleton"))
```

<a id="sym-670704"></a>

## SkeletonEditingTool::FRefSkeletonChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 52 · prototype

```
UE_API void SkeletonEditingTool::FRefSkeletonChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0670.md#sym-669969)

<a id="sym-670705"></a>

## SkeletonEditingTool::FRefSkeletonChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 53 · prototype

```
UE_API void SkeletonEditingTool::FRefSkeletonChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0670.md#sym-669970)

<a id="sym-670706"></a>

## SkeletonEditingTool::FRefSkeletonChange::StoreSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 55 · prototype

```
UE_API void SkeletonEditingTool::FRefSkeletonChange::StoreSkeleton(const USkeletonEditingTool * InTool)
```

[Разбор связанной реализации](symbols-0670.md#sym-669968)

<a id="sym-670707"></a>

## FSkeletonEditingToolCommands::FSkeletonEditingToolCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 69 · prototype

```
FSkeletonEditingToolCommands::FSkeletonEditingToolCommands()
```

[Разбор связанной реализации](symbols-0670.md#sym-669971)

<a id="sym-670708"></a>

## FSkeletonEditingToolCommands::RegisterCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 71 · prototype

```
void FSkeletonEditingToolCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0670.md#sym-669972)

<a id="sym-670709"></a>

## USkeletonEditingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 109 · prototype

```
UE_API bool USkeletonEditingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669973)

Комментарий исходника

```
UInteractiveToolBuilder overrides
```

<a id="sym-670710"></a>

## USkeletonEditingToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 110 · prototype

```
UE_API UInteractiveTool * USkeletonEditingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0670.md#sym-669975)

<a id="sym-670711"></a>

## USkeletonEditingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 114 · prototype

```
UE_API const FToolTargetTypeRequirements & USkeletonEditingToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669974)

Комментарий исходника

```
UInteractiveToolWithToolTargetsBuilder overrides
```

<a id="sym-670712"></a>

## USkeletonEditingTool::Init

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 152 · prototype

```
UE_API void USkeletonEditingTool::Init(const FToolBuilderState & InSceneState)
```

[Разбор связанной реализации](symbols-0670.md#sym-669976)

<a id="sym-670713"></a>

## USkeletonEditingTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 155 · prototype

```
UE_API void USkeletonEditingTool::Setup()
```

[Разбор связанной реализации](symbols-0670.md#sym-669977)

Комментарий исходника

```
UInteractiveTool overrides
```

<a id="sym-670714"></a>

## USkeletonEditingTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 156 · prototype

```
UE_API void USkeletonEditingTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0671.md#sym-670001)

<a id="sym-670715"></a>

## USkeletonEditingTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 158 · prototype

```
UE_API void USkeletonEditingTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0671.md#sym-670101)

<a id="sym-670716"></a>

## USkeletonEditingTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 159 · prototype

```
UE_API void USkeletonEditingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0671.md#sym-670102)

<a id="sym-670717"></a>

## USkeletonEditingTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 161 · function

```
bool USkeletonEditingTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-670718"></a>

## USkeletonEditingTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 162 · function

```
bool USkeletonEditingTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–162

```
162 Возвращает true
```

<a id="sym-670719"></a>

## USkeletonEditingTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 163 · function

```
bool USkeletonEditingTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–163

```
163 Возвращает true
```

<a id="sym-670720"></a>

## USkeletonEditingTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 165 · prototype

```
UE_API void USkeletonEditingTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0671.md#sym-670103)

<a id="sym-670721"></a>

## USkeletonEditingTool::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 168 · prototype

```
UE_API FInputRayHit USkeletonEditingTool::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-0671.md#sym-670091)

Комментарий исходника

```
ICLickDragBehaviorTarget overrides
```

<a id="sym-670722"></a>

## USkeletonEditingTool::OnClickPress

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 170 · prototype

```
UE_API void USkeletonEditingTool::OnClickPress(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-0671.md#sym-670068)

<a id="sym-670723"></a>

## USkeletonEditingTool::OnClickDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 171 · prototype

```
UE_API void USkeletonEditingTool::OnClickDrag(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-0671.md#sym-670069)

<a id="sym-670724"></a>

## USkeletonEditingTool::OnClickRelease

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 172 · prototype

```
UE_API void USkeletonEditingTool::OnClickRelease(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-0671.md#sym-670088)

<a id="sym-670725"></a>

## USkeletonEditingTool::OnTerminateDragSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 173 · prototype

```
UE_API void USkeletonEditingTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0671.md#sym-670089)

<a id="sym-670726"></a>

## USkeletonEditingTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 175 · prototype

```
UE_API void USkeletonEditingTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0671.md#sym-670090)

<a id="sym-670727"></a>

## USkeletonEditingTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 178 · prototype

```
UE_API FBox USkeletonEditingTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0671.md#sym-670104)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI overrides
```

<a id="sym-670728"></a>

## USkeletonEditingTool::MirrorBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 181 · prototype

```
UE_API void USkeletonEditingTool::MirrorBones()
```

[Разбор связанной реализации](symbols-0671.md#sym-670044)

Комментарий исходника

```
Modifier functions
```

<a id="sym-670729"></a>

## USkeletonEditingTool::RenameBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 182 · prototype

```
UE_API void USkeletonEditingTool::RenameBones()
```

[Разбор связанной реализации](symbols-0671.md#sym-670054)

<a id="sym-670730"></a>

## USkeletonEditingTool::MoveBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 183 · prototype

```
UE_API void USkeletonEditingTool::MoveBones()
```

[Разбор связанной реализации](symbols-0671.md#sym-670052)

<a id="sym-670731"></a>

## USkeletonEditingTool::OrientBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 184 · prototype

```
UE_API void USkeletonEditingTool::OrientBones()
```

[Разбор связанной реализации](symbols-0671.md#sym-670070)

<a id="sym-670732"></a>

## USkeletonEditingTool::RemoveBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 185 · prototype

```
UE_API void USkeletonEditingTool::RemoveBones()
```

[Разбор связанной реализации](symbols-0671.md#sym-670045)

<a id="sym-670733"></a>

## USkeletonEditingTool::UnParentBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 186 · prototype

```
UE_API void USkeletonEditingTool::UnParentBones()
```

[Разбор связанной реализации](symbols-0671.md#sym-670047)

<a id="sym-670734"></a>

## USkeletonEditingTool::SnapBoneToComponentSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 187 · prototype

```
UE_API void USkeletonEditingTool::SnapBoneToComponentSelection(const bool bCreate)
```

[Разбор связанной реализации](symbols-0671.md#sym-670048)

<a id="sym-670735"></a>

## USkeletonEditingTool::GetSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 189 · prototype

```
UE_API const TArray<FName> & USkeletonEditingTool::GetSelection() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670105)

<a id="sym-670736"></a>

## USkeletonEditingTool::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 191 · prototype

```
UE_API const FTransform & USkeletonEditingTool::GetTransform(const FName InBoneName,const bool bWorld) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670106)

<a id="sym-670737"></a>

## USkeletonEditingTool::SetTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 192 · prototype

```
UE_API void USkeletonEditingTool::SetTransforms(const TArray<FName> & InBones,const TArray<FTransform> & InTransforms,const bool bWorld) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670107)

<a id="sym-670738"></a>

## USkeletonEditingTool::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 195 · prototype

```
UE_API void USkeletonEditingTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0671.md#sym-670072)

Комментарий исходника

```
IModifierToggleBehaviorTarget overrides
```

<a id="sym-670739"></a>

## USkeletonEditingTool::CanModifySkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 198 · prototype

```
UE_API bool USkeletonEditingTool::CanModifySkeleton() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670074)

Комментарий исходника

```
ISkeletalMeshEditingInterface overrides
```

<a id="sym-670740"></a>

## USkeletonEditingTool::GetCustomSkeletonTreeWidget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 199 · prototype

```
UE_API TSharedPtr<SWidget> USkeletonEditingTool::GetCustomSkeletonTreeWidget(TSharedPtr<ISkeletalMeshEditorBinding> EditorBinding)
```

[Разбор связанной реализации](symbols-0671.md#sym-670075)

<a id="sym-670741"></a>

## USkeletonEditingTool::GetOperation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 202 · prototype

```
UE_API EEditingOperation USkeletonEditingTool::GetOperation() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670078)

<a id="sym-670742"></a>

## USkeletonEditingTool::SetOperation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 203 · prototype

```
UE_API void USkeletonEditingTool::SetOperation(const EEditingOperation InOperation,const bool bUpdateGizmo=true)
```

[Разбор связанной реализации](symbols-0671.md#sym-670079)

<a id="sym-670743"></a>

## USkeletonEditingTool::HasSelectedComponent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 205 · prototype

```
UE_API bool USkeletonEditingTool::HasSelectedComponent() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670080)

<a id="sym-670744"></a>

## USkeletonEditingTool::IsInputIsolationValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 208 · prototype

```
UE_API bool USkeletonEditingTool::IsInputIsolationValidOnOutput() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670081)

Комментарий исходника

```
ISkeletalMeshGeometryIsolationAwareTool
```

<a id="sym-670745"></a>

## USkeletonEditingTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 211 · prototype

```
UE_API bool USkeletonEditingTool::IsInputSelectionValidOnOutput()
```

[Разбор связанной реализации](symbols-0671.md#sym-670082)

Комментарий исходника

```
IInteractiveToolManageGeometrySelectionAPI
```

<a id="sym-670746"></a>

## USkeletonEditingTool::GetHotkeyHints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 214 · prototype

```
UE_API void USkeletonEditingTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670083)

Комментарий исходника

```
IHotkeyHintProvider
```

<a id="sym-670747"></a>

## USkeletonEditingTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 218 · prototype

```
UE_API void USkeletonEditingTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0671.md#sym-670002)

Комментарий исходника

```
UInteractiveTool overrides
```

<a id="sym-670748"></a>

## USkeletonEditingTool::HandleSkeletalMeshModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 221 · prototype

```
UE_API void USkeletonEditingTool::HandleSkeletalMeshModified(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0671.md#sym-670098)

Комментарий исходника

```
ISkeletalMeshEditingInterface overrides
```

<a id="sym-670749"></a>

## USkeletonEditingTool::BuildTransformSource

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 224 · prototype

```
UE_API TScriptInterface<ITransformGizmoSource> USkeletonEditingTool::BuildTransformSource()
```

[Разбор связанной реализации](symbols-0670.md#sym-669983)

Комментарий исходника

```
Build a transform source to override the mode tools functionality
```

<a id="sym-670750"></a>

## USkeletonEditingTool::CreateNewBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 227 · prototype

```
UE_API void USkeletonEditingTool::CreateNewBone()
```

[Разбор связанной реализации](symbols-0671.md#sym-670043)

Комментарий исходника

```
Modifier functions
```

<a id="sym-670751"></a>

## USkeletonEditingTool::ParentBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 228 · prototype

```
UE_API void USkeletonEditingTool::ParentBones(const FName & InParentName)
```

[Разбор связанной реализации](symbols-0671.md#sym-670050)

<a id="sym-670752"></a>

## USkeletonEditingTool::GetBoneName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 230 · prototype

```
UE_API TOptional<FName> USkeletonEditingTool::GetBoneName(HHitProxy * InHitProxy)
```

[Разбор связанной реализации](symbols-0671.md#sym-670051)

<a id="sym-670753"></a>

## USkeletonEditingTool::UpdateGizmo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 279 · prototype

```
UE_API void USkeletonEditingTool::UpdateGizmo() const
```

[Разбор связанной реализации](symbols-0670.md#sym-669998)

<a id="sym-670754"></a>

## USkeletonEditingTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 282 · prototype

```
UE_API void USkeletonEditingTool::BeginChange()
```

[Разбор связанной реализации](symbols-0671.md#sym-670118)

Комментарий исходника

```
ref skeleton transactions
```

<a id="sym-670755"></a>

## USkeletonEditingTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 283 · prototype

```
UE_API void USkeletonEditingTool::EndChange()
```

[Разбор связанной реализации](symbols-0671.md#sym-670119)

<a id="sym-670756"></a>

## USkeletonEditingTool::CancelChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 284 · prototype

```
UE_API void USkeletonEditingTool::CancelChange()
```

[Разбор связанной реализации](symbols-0671.md#sym-670120)

<a id="sym-670757"></a>

## USkeletonEditingTool::HandleCopyBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 291 · prototype

```
void USkeletonEditingTool::HandleCopyBoneTransforms() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670109)

Комментарий исходника

```
Copies bone transforms to clipboard
```

<a id="sym-670758"></a>

## USkeletonEditingTool::CanCopyBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 294 · prototype

```
bool USkeletonEditingTool::CanCopyBoneTransforms() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670110)

Комментарий исходника

```
Returns true if bone transforms can be copied to the clipboard
```

<a id="sym-670759"></a>

## USkeletonEditingTool::HandlePasteBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 297 · prototype

```
void USkeletonEditingTool::HandlePasteBoneTransforms(const bool bUsingGlobalTransforms)
```

[Разбор связанной реализации](symbols-0671.md#sym-670111)

Комментарий исходника

```
Pastes bone transforms from the clipboard to selected bones
```

<a id="sym-670760"></a>

## USkeletonEditingTool::CanPasteBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 300 · prototype

```
bool USkeletonEditingTool::CanPasteBoneTransforms() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670113)

Комментарий исходника

```
Returns true if bone transforms can be pasted from the clipboard to selected bones
```

<a id="sym-670761"></a>

## USkeletonEditingTool::HandleImportBonesFromAssignedSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 303 · prototype

```
void USkeletonEditingTool::HandleImportBonesFromAssignedSkeleton()
```

[Разбор связанной реализации](symbols-0671.md#sym-670115)

Комментарий исходника

```
Merges bones from the assigned USkeleton asset into the mesh skeleton currently being edited.
```

<a id="sym-670762"></a>

## USkeletonEditingTool::CanImportBonesFromAssignedSkeleton

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 306 · prototype

```
bool USkeletonEditingTool::CanImportBonesFromAssignedSkeleton() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670114)

Комментарий исходника

```
Returns true if the target has an assigned USkeleton asset that can be merged in.
```

<a id="sym-670763"></a>

## USkeletonEditingTool::GetSelectedBoneIndexes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 308 · prototype

```
UE_API TArray<int32> USkeletonEditingTool::GetSelectedBoneIndexes() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670116)

<a id="sym-670764"></a>

## USkeletonEditingTool::FRIEND_ENUM_CLASS_FLAGS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 316 · prototype

```
USkeletonEditingTool::FRIEND_ENUM_CLASS_FLAGS(USkeletonEditingTool::EBoneSelectionMode)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-670765"></a>

## USkeletonEditingTool::SelectBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 326 · prototype

```
UE_API void USkeletonEditingTool::SelectBone(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-0671.md#sym-670084)

<a id="sym-670766"></a>

## USkeletonEditingTool::GetCurrentBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 327 · prototype

```
UE_API FName USkeletonEditingTool::GetCurrentBone() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670108)

<a id="sym-670767"></a>

## USkeletonEditingTool::NormalizeSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 329 · prototype

```
UE_API void USkeletonEditingTool::NormalizeSelection()
```

[Разбор связанной реализации](symbols-0671.md#sym-670085)

<a id="sym-670768"></a>

## USkeletonEditingTool::SetupModifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 332 · prototype

```
UE_API void USkeletonEditingTool::SetupModifier(ISkeletonCommitter * InCommitter)
```

[Разбор связанной реализации](symbols-0670.md#sym-669978)

Комментарий исходника

```
setup
```

<a id="sym-670769"></a>

## USkeletonEditingTool::SetupPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 333 · prototype

```
UE_API void USkeletonEditingTool::SetupPreviewMesh()
```

[Разбор связанной реализации](symbols-0670.md#sym-669979)

<a id="sym-670770"></a>

## USkeletonEditingTool::SetupProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 334 · prototype

```
UE_API void USkeletonEditingTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0670.md#sym-669980)

<a id="sym-670771"></a>

## USkeletonEditingTool::SetupBehaviors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 335 · prototype

```
UE_API void USkeletonEditingTool::SetupBehaviors()
```

[Разбор связанной реализации](symbols-0670.md#sym-669981)

<a id="sym-670772"></a>

## USkeletonEditingTool::SetupGizmo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 336 · prototype

```
UE_API void USkeletonEditingTool::SetupGizmo(USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-0670.md#sym-669984)

<a id="sym-670773"></a>

## USkeletonEditingTool::SetupWatchers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 337 · prototype

```
UE_API void USkeletonEditingTool::SetupWatchers()
```

[Разбор связанной реализации](symbols-0670.md#sym-669989)

<a id="sym-670774"></a>

## USkeletonEditingTool::SetupComponentsSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 338 · prototype

```
UE_API void USkeletonEditingTool::SetupComponentsSelection()
```

[Разбор связанной реализации](symbols-0670.md#sym-669992)

<a id="sym-670775"></a>

## USkeletonEditingTool::RegisterCreateAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 341 · prototype

```
UE_API void USkeletonEditingTool::RegisterCreateAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670004)

Комментарий исходника

```
actions
```

<a id="sym-670776"></a>

## USkeletonEditingTool::RegisterDeleteAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 342 · prototype

```
UE_API void USkeletonEditingTool::RegisterDeleteAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670006)

<a id="sym-670777"></a>

## USkeletonEditingTool::RegisterSelectAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 343 · prototype

```
UE_API void USkeletonEditingTool::RegisterSelectAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670008)

<a id="sym-670778"></a>

## USkeletonEditingTool::RegisterParentAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 344 · prototype

```
UE_API void USkeletonEditingTool::RegisterParentAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670010)

<a id="sym-670779"></a>

## USkeletonEditingTool::RegisterUnParentAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 345 · prototype

```
UE_API void USkeletonEditingTool::RegisterUnParentAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670012)

<a id="sym-670780"></a>

## USkeletonEditingTool::RegisterCopyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 346 · prototype

```
UE_API void USkeletonEditingTool::RegisterCopyAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670014)

<a id="sym-670781"></a>

## USkeletonEditingTool::RegisterPasteBonesLocalAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 347 · prototype

```
UE_API void USkeletonEditingTool::RegisterPasteBonesLocalAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670016)

<a id="sym-670782"></a>

## USkeletonEditingTool::RegisterPasteBonesGlobalAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 348 · prototype

```
UE_API void USkeletonEditingTool::RegisterPasteBonesGlobalAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670018)

<a id="sym-670783"></a>

## USkeletonEditingTool::RegisterCopyBoneTransformsAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 349 · prototype

```
UE_API void USkeletonEditingTool::RegisterCopyBoneTransformsAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670022)

<a id="sym-670784"></a>

## USkeletonEditingTool::RegisterPasteBoneTransformsLocalAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 350 · prototype

```
UE_API void USkeletonEditingTool::RegisterPasteBoneTransformsLocalAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670024)

<a id="sym-670785"></a>

## USkeletonEditingTool::RegisterPasteBoneTransformsGlobalAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 351 · prototype

```
UE_API void USkeletonEditingTool::RegisterPasteBoneTransformsGlobalAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670026)

<a id="sym-670786"></a>

## USkeletonEditingTool::RegisterDuplicateAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 352 · prototype

```
UE_API void USkeletonEditingTool::RegisterDuplicateAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670020)

<a id="sym-670787"></a>

## USkeletonEditingTool::RegisterSelectComponentsAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 353 · prototype

```
UE_API void USkeletonEditingTool::RegisterSelectComponentsAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670028)

<a id="sym-670788"></a>

## USkeletonEditingTool::RegisterSelectionFilterCyclingAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 354 · prototype

```
UE_API void USkeletonEditingTool::RegisterSelectionFilterCyclingAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670030)

<a id="sym-670789"></a>

## USkeletonEditingTool::RegisterSnapAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 355 · prototype

```
UE_API void USkeletonEditingTool::RegisterSnapAction(FInteractiveToolActionSet & InOutActionSet,const int32 InActionId)
```

[Разбор связанной реализации](symbols-0671.md#sym-670033)

<a id="sym-670790"></a>

## USkeletonEditingTool::PerformPasteBonesAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 357 · prototype

```
void USkeletonEditingTool::PerformPasteBonesAction(const bool bUsingGlobalTransforms)
```

[Разбор связанной реализации](symbols-0671.md#sym-670035)

<a id="sym-670791"></a>

## USkeletonEditingTool::PerformPasteBoneTransformsAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 358 · prototype

```
void USkeletonEditingTool::PerformPasteBoneTransformsAction(const bool bUsingGlobalTransforms)
```

[Разбор связанной реализации](symbols-0671.md#sym-670036)

<a id="sym-670792"></a>

## USkeletonEditingTool::GetSelectedComponents

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 360 · prototype

```
UE_API TArray<int32> USkeletonEditingTool::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670038)

<a id="sym-670793"></a>

## USkeletonEditingTool::ComputeTransformFromComponents

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 362 · prototype

```
UE_API FTransform USkeletonEditingTool::ComputeTransformFromComponents(const TArray<int32> & InIDs) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670067)

<a id="sym-670794"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 386 · prototype

```
ENUM_CLASS_FLAGS(USkeletonEditingTool::EBoneSelectionMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-670795"></a>

## USkeletonEditingProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 397 · prototype

```
UE_API void USkeletonEditingProperties::Initialize(USkeletonEditingTool * ParentToolIn)
```

[Разбор связанной реализации](symbols-0671.md#sym-670121)

<a id="sym-670796"></a>

## USkeletonEditingProperties::PostEditChangeProperty

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 412 · prototype

```
UE_API void USkeletonEditingProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0671.md#sym-670122)

<a id="sym-670797"></a>

## UProjectionProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 440 · prototype

```
UE_API void UProjectionProperties::Initialize(USkeletonEditingTool * ParentToolIn,TObjectPtr<UPreviewMesh> PreviewMesh)
```

[Разбор связанной реализации](symbols-0671.md#sym-670129)

<a id="sym-670798"></a>

## UProjectionProperties::UpdatePlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 442 · prototype

```
UE_API void UProjectionProperties::UpdatePlane(const UGizmoViewContext & InViewContext,const FVector & InOrigin)
```

[Разбор связанной реализации](symbols-0671.md#sym-670130)

<a id="sym-670799"></a>

## UProjectionProperties::GetProjectionPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 443 · prototype

```
UE_API bool UProjectionProperties::GetProjectionPoint(const FInputDeviceRay & InRay,FVector & OutHitPoint) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670131)

<a id="sym-670800"></a>

## UMirroringProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 472 · prototype

```
UE_API void UMirroringProperties::Initialize(USkeletonEditingTool * ParentToolIn)
```

[Разбор связанной реализации](symbols-0671.md#sym-670123)

<a id="sym-670801"></a>

## UMirroringProperties::MirrorBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 474 · prototype

```
UE_API void UMirroringProperties::MirrorBones()
```

[Разбор связанной реализации](symbols-0671.md#sym-670124)

<a id="sym-670802"></a>

## UOrientingProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 492 · prototype

```
UE_API void UOrientingProperties::Initialize(USkeletonEditingTool * ParentToolIn)
```

[Разбор связанной реализации](symbols-0671.md#sym-670125)

<a id="sym-670803"></a>

## UOrientingProperties::OrientBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 494 · prototype

```
UE_API void UOrientingProperties::OrientBones()
```

[Разбор связанной реализации](symbols-0671.md#sym-670126)

<a id="sym-670804"></a>

## UOrientingProperties::PostEditChangeProperty

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonEditingTool.h, строка 503 · prototype

```
UE_API void UOrientingProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0671.md#sym-670127)

<a id="sym-670805"></a>

## USkeletonTransformProxy::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonTransformProxy.h, строка 24 · prototype

```
UE_API void USkeletonTransformProxy::Initialize(const FTransform & InTransform,const EToolContextCoordinateSystem & InTransformMode)
```

[Разбор связанной реализации](symbols-0671.md#sym-670133)

<a id="sym-670806"></a>

## USkeletonTransformProxy::IsValid

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonTransformProxy.h, строка 26 · prototype

```
UE_API bool USkeletonTransformProxy::IsValid() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670136)

<a id="sym-670807"></a>

## USkeletonTransformProxy::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonTransformProxy.h, строка 29 · prototype

```
UE_API FTransform USkeletonTransformProxy::GetTransform() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670132)

Комментарий исходника

```
UTransformProxy overrides
```

<a id="sym-670808"></a>

## USkeletonTransformProxy::UpdateSharedTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonTransformProxy.h, строка 36 · prototype

```
UE_API void USkeletonTransformProxy::UpdateSharedTransform()
```

[Разбор связанной реализации](symbols-0671.md#sym-670134)

Комментарий исходника

```
UTransformProxy overrides
```

<a id="sym-670809"></a>

## USkeletonTransformProxy::UpdateObjects

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkeletonTransformProxy.h, строка 37 · prototype

```
UE_API void USkeletonTransformProxy::UpdateObjects()
```

[Разбор связанной реализации](symbols-0671.md#sym-670135)

<a id="sym-670810"></a>

## USkinWeightsBindingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 38 · prototype

```
UE_API bool USkinWeightsBindingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670137)

<a id="sym-670811"></a>

## USkinWeightsBindingToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 39 · prototype

```
UE_API UMultiSelectionMeshEditingTool * USkinWeightsBindingToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670138)

<a id="sym-670812"></a>

## USkinWeightsBindingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 42 · prototype

```
UE_API const FToolTargetTypeRequirements & USkinWeightsBindingToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670139)

<a id="sym-670813"></a>

## USkinWeightsBindingTool::USkinWeightsBindingTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 100 · prototype

```
UE_API USkinWeightsBindingTool::USkinWeightsBindingTool()
```

[Разбор связанной реализации](symbols-0671.md#sym-670140)

<a id="sym-670814"></a>

## USkinWeightsBindingTool::~USkinWeightsBindingTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 101 · prototype

```
UE_API USkinWeightsBindingTool::~USkinWeightsBindingTool()
```

[Разбор связанной реализации](symbols-0671.md#sym-670141)

<a id="sym-670815"></a>

## USkinWeightsBindingTool::Init

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 103 · prototype

```
UE_API void USkinWeightsBindingTool::Init(const FToolBuilderState & InSceneState)
```

[Разбор связанной реализации](symbols-0671.md#sym-670142)

<a id="sym-670816"></a>

## USkinWeightsBindingTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 105 · prototype

```
UE_API void USkinWeightsBindingTool::Setup()
```

[Разбор связанной реализации](symbols-0671.md#sym-670143)

<a id="sym-670817"></a>

## USkinWeightsBindingTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 106 · prototype

```
UE_API void USkinWeightsBindingTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0671.md#sym-670153)

<a id="sym-670818"></a>

## USkinWeightsBindingTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 108 · prototype

```
UE_API void USkinWeightsBindingTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0671.md#sym-670154)

<a id="sym-670819"></a>

## USkinWeightsBindingTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 109 · prototype

```
UE_API void USkinWeightsBindingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0671.md#sym-670156)

<a id="sym-670820"></a>

## USkinWeightsBindingTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 111 · function

```
bool USkinWeightsBindingTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–111

```
111 Возвращает true
```

<a id="sym-670821"></a>

## USkinWeightsBindingTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 112 · function

```
bool USkinWeightsBindingTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–112

```
112 Возвращает true
```

<a id="sym-670822"></a>

## USkinWeightsBindingTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 113 · prototype

```
UE_API bool USkinWeightsBindingTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670157)

<a id="sym-670823"></a>

## USkinWeightsBindingTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 116 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> USkinWeightsBindingTool::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0671.md#sym-670158)

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-670824"></a>

## USkinWeightsBindingTool::IsInputIsolationValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 119 · prototype

```
UE_API bool USkinWeightsBindingTool::IsInputIsolationValidOnOutput() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670159)

Комментарий исходника

```
ISkeletalMeshGeometryIsolationAwareTool
```

<a id="sym-670825"></a>

## USkinWeightsBindingTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 122 · prototype

```
UE_API bool USkinWeightsBindingTool::IsInputSelectionValidOnOutput()
```

[Разбор связанной реализации](symbols-0671.md#sym-670160)

Комментарий исходника

```
IInteractiveToolManageGeometrySelectionAPI
```

<a id="sym-670826"></a>

## USkinWeightsBindingTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 139 · prototype

```
UE_API void USkinWeightsBindingTool::GenerateAsset(const FDynamicMeshOpResult & Result)
```

[Разбор связанной реализации](symbols-0671.md#sym-670162)

<a id="sym-670827"></a>

## USkinWeightsBindingTool::WeightToColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 141 · prototype

```
UE_API FVector4f USkinWeightsBindingTool::WeightToColor(float Value)
```

[Разбор связанной реализации](symbols-0671.md#sym-670163)

<a id="sym-670828"></a>

## USkinWeightsBindingTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 142 · prototype

```
UE_API void USkinWeightsBindingTool::UpdateVisualization(bool bInForce=false)
```

[Разбор связанной реализации](symbols-0671.md#sym-670164)

<a id="sym-670829"></a>

## USkinWeightsBindingTool::UpdateSkinWeightsFromDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 148 · prototype

```
UE_API bool USkinWeightsBindingTool::UpdateSkinWeightsFromDynamicMesh(UE::Geometry::FDynamicMesh3 & InResultMesh) const
```

Комментарий исходника

```
updates the skin weights using the operator's result
```

<a id="sym-670830"></a>

## USkinWeightsBindingTool::HandleSkeletalMeshModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsBindingTool.h, строка 151 · prototype

```
UE_API void USkinWeightsBindingTool::HandleSkeletalMeshModified(const TArray<FName> & InBoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0671.md#sym-670167)

Комментарий исходника

```
ISkeletalMeshEditingInterface
```

<a id="sym-670831"></a>

## SkinPaintTool::FVertexBoneWeight::FVertexBoneWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 117 · function

```
SkinPaintTool::FVertexBoneWeight::FVertexBoneWeight()
```

AST · строки 117–117

```
117 Инициализирует — : BoneID(INDEX_NONE), VertexInBoneSpace(FVector::ZeroVector), Weight(0.0f)
117 Пустое тело функции.
```

<a id="sym-670832"></a>

## SkinPaintTool::FVertexBoneWeight::FVertexBoneWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 118 · function

```
SkinPaintTool::FVertexBoneWeight::FVertexBoneWeight(BoneIndex InBoneIndex,const FVector & InPosInRefPose,float InWeight)
```

AST · строки 118–119

```
118 Инициализирует — : BoneID(InBoneIndex), VertexInBoneSpace(InPosInRefPose), Weight(InWeight)
119 Пустое тело функции.
```

<a id="sym-670833"></a>

## SkinPaintTool::FSkinToolDeformer::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 131 · prototype

```
void SkinPaintTool::FSkinToolDeformer::Initialize(const FReferenceSkeleton & InRefSkeleton,const TArray<FTransform> & PoseComponentSpace,const FDynamicMesh3 & InMesh)
```

[Разбор связанной реализации](symbols-0671.md#sym-670227)

<a id="sym-670834"></a>

## SkinPaintTool::FSkinToolDeformer::SetAllVerticesToBeUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 133 · prototype

```
void SkinPaintTool::FSkinToolDeformer::SetAllVerticesToBeUpdated()
```

[Разбор связанной реализации](symbols-0671.md#sym-670228)

<a id="sym-670835"></a>

## SkinPaintTool::FSkinToolDeformer::SetToRefPose

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 135 · prototype

```
void SkinPaintTool::FSkinToolDeformer::SetToRefPose(USkinWeightsPaintTool * Tool)
```

[Разбор связанной реализации](symbols-0671.md#sym-670229)

<a id="sym-670836"></a>

## SkinPaintTool::FSkinToolDeformer::UpdateVertexDeformation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 137 · prototype

```
void SkinPaintTool::FSkinToolDeformer::UpdateVertexDeformation(USkinWeightsPaintTool * Tool,const TArray<FTransform> & PoseComponentSpace)
```

[Разбор связанной реализации](symbols-0671.md#sym-670230)

<a id="sym-670837"></a>

## SkinPaintTool::FSkinToolDeformer::SetVertexNeedsUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 139 · prototype

```
void SkinPaintTool::FSkinToolDeformer::SetVertexNeedsUpdated(int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0671.md#sym-670234)

<a id="sym-670838"></a>

## SkinPaintTool::FMultiBoneWeightEdits::MergeSingleEdit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 177 · prototype

```
void SkinPaintTool::FMultiBoneWeightEdits::MergeSingleEdit(const int32 BoneIndex,const int32 VertexID,const float NewWeight,bool bPruneInfluence,const TArray<VertexWeights> & InPreChangeWeights)
```

[Разбор связанной реализации](symbols-0671.md#sym-670225)

<a id="sym-670839"></a>

## SkinPaintTool::FMultiBoneWeightEdits::MergeEdits

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 183 · prototype

```
void SkinPaintTool::FMultiBoneWeightEdits::MergeEdits(const FSingleBoneWeightEdits & BoneWeightEdits)
```

[Разбор связанной реализации](symbols-0671.md#sym-670226)

<a id="sym-670840"></a>

## SkinPaintTool::FVertexChangeTracker::Init

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 197 · function

```
void SkinPaintTool::FVertexChangeTracker::Init(int32 NumVertices)
```

AST · строки 197–201

```
199 Вызывает Mask.Init(false, NumVertices)
200 Вызывает Vertices.Reset()
```

<a id="sym-670841"></a>

## SkinPaintTool::FVertexChangeTracker::Mark

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 204 · function

```
bool SkinPaintTool::FVertexChangeTracker::Mark(int32 VertexID)
```

AST · строки 204–210

```
206 Если (Mask[VertexID])
206   Возвращает false
207 Записывает в Mask[VertexID] значение true
208 Вызывает Vertices.Add(VertexID)
209 Возвращает true
```

<a id="sym-670842"></a>

## SkinPaintTool::FVertexChangeTracker::Clear

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 212 · function

```
void SkinPaintTool::FVertexChangeTracker::Clear()
```

AST · строки 212–216

```
214 Перебор — for (const int32 V : Vertices)
214   Записывает в Mask[V] значение false
215 Вызывает Vertices.Reset()
```

<a id="sym-670843"></a>

## SkinPaintTool::FVertexChangeTracker::IsEmpty

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 218 · function

```
bool SkinPaintTool::FVertexChangeTracker::IsEmpty() const
```

Возвращает результат Vertices.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает Vertices.IsEmpty()
```

<a id="sym-670844"></a>

## SkinPaintTool::FMeshSkinWeightsChange::FMeshSkinWeightsChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 226 · function

```
SkinPaintTool::FMeshSkinWeightsChange::FMeshSkinWeightsChange(const FName InSkinWeightProfile,int32 NumVertices)
```

AST · строки 226–231

```
227 Инициализирует — : FToolCommandChange() , SkinWeightProfile(InSkinWeightProfile)
230 Вызывает PerTransactionVertexChangeTracker.Init(NumVertices)
```

<a id="sym-670845"></a>

## SkinPaintTool::FMeshSkinWeightsChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 233 · function

```
FString SkinPaintTool::FMeshSkinWeightsChange::ToString() const
```

AST · строки 233–236

```
235 Возвращает FString(TEXT("Edit Skin Weights"))
```

<a id="sym-670846"></a>

## SkinPaintTool::FMeshSkinWeightsChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 238 · prototype

```
void SkinPaintTool::FMeshSkinWeightsChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0671.md#sym-670252)

<a id="sym-670847"></a>

## SkinPaintTool::FMeshSkinWeightsChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 239 · prototype

```
void SkinPaintTool::FMeshSkinWeightsChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0671.md#sym-670253)

<a id="sym-670848"></a>

## SkinPaintTool::FMeshSkinWeightsChange::StoreMultipleWeightEdits

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 242 · prototype

```
void SkinPaintTool::FMeshSkinWeightsChange::StoreMultipleWeightEdits(const FMultiBoneWeightEdits & WeightEdits)
```

[Разбор связанной реализации](symbols-0671.md#sym-670254)

Комментарий исходника

```
Called per stamp during a stroke to accumulate touched vertices/bones into the change.
```

<a id="sym-670849"></a>

## SkinPaintTool::FMeshSkinWeightsChange::Close

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 246 · prototype

```
void SkinPaintTool::FMeshSkinWeightsChange::Close(USkinWeightsPaintTool * Tool)
```

[Разбор связанной реализации](symbols-0671.md#sym-670255)

Комментарий исходника

```
Captures Before/After snapshots from the tool's weight buffers. Must run before
SyncWeightBuffers (which overwrites PreChangeWeights).
```

<a id="sym-670850"></a>

## SkinPaintTool::FMeshSkinWeightsChange::RestoreVertexFromSnapshot

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 249 · prototype

```
void SkinPaintTool::FMeshSkinWeightsChange::RestoreVertexFromSnapshot(USkinWeightsPaintTool * Tool,int32 VertexID,const VertexWeights & Snapshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-670851"></a>

## SkinPaintTool::FSkinToolWeights::InitializeSkinWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 268 · prototype

```
void SkinPaintTool::FSkinToolWeights::InitializeSkinWeights(USkinWeightsPaintTool * InTool,const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0671.md#sym-670235)

Комментарий исходника

```
copy the initial weight values from the skeletal mesh
```

<a id="sym-670852"></a>

## SkinPaintTool::FSkinToolWeights::IsInitialized

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 272 · prototype

```
bool SkinPaintTool::FSkinToolWeights::IsInitialized() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670236)

<a id="sym-670853"></a>

## SkinPaintTool::FSkinToolWeights::CreateWeightEditForVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 276 · prototype

```
void SkinPaintTool::FSkinToolWeights::CreateWeightEditForVertex(const int32 BoneIndex,const int32 VertexId,float NewWeightValue,FMultiBoneWeightEdits & WeightEdits)
```

[Разбор связанной реализации](symbols-0671.md#sym-670237)

Комментарий исходника

```
applies an edit to a single vertex weight on a single bone, then normalizes the remaining weights while
keeping the edited weight intact (ie, adapts OTHER influences to achieve normalization)
```

<a id="sym-670854"></a>

## SkinPaintTool::FSkinToolWeights::ApplyCurrentWeightsToMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 282 · prototype

```
void SkinPaintTool::FSkinToolWeights::ApplyCurrentWeightsToMesh(FDynamicMesh3 & Mesh,TFunction<int32 (int32)> WeightsIndexToMeshIndex={})
```

[Разбор связанной реализации](symbols-0671.md#sym-670238)

<a id="sym-670855"></a>

## SkinPaintTool::FSkinToolWeights::GetWeightOfBoneOnVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 284 · prototype

```
float SkinPaintTool::FSkinToolWeights::GetWeightOfBoneOnVertex(const int32 BoneIndex,const int32 VertexID,const TArray<VertexWeights> & InVertexWeights)
```

[Разбор связанной реализации](symbols-0671.md#sym-670239)

<a id="sym-670856"></a>

## SkinPaintTool::FSkinToolWeights::FillWeightEdit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 289 · prototype

```
void SkinPaintTool::FSkinToolWeights::FillWeightEdit(const int32 BoneIndex,const int32 VertexID,const float NewWeight,const TArray<VertexWeights> & InVertexWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-670857"></a>

## SkinPaintTool::FSkinToolWeights::RemoveInfluenceFromVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 295 · prototype

```
void SkinPaintTool::FSkinToolWeights::RemoveInfluenceFromVertex(const VertexIndex VertexID,const BoneIndex BoneID,TArray<VertexWeights> & InOutVertexWeights)
```

[Разбор связанной реализации](symbols-0671.md#sym-670240)

<a id="sym-670858"></a>

## SkinPaintTool::FSkinToolWeights::SyncWeightBuffers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 303 · prototype

```
void SkinPaintTool::FSkinToolWeights::SyncWeightBuffers()
```

[Разбор связанной реализации](symbols-0671.md#sym-670242)

Комментарий исходника

```
some weight editing operations are RELATIVE to existing weights before the change started (Multiply, Add etc)
these "existing weights" are stored in the PreChangeWeights buffer
PreChange and Current buffers must be synchronized after a transaction
```

<a id="sym-670859"></a>

## SkinPaintTool::FSkinToolWeights::SetCurrentFalloffAndGetMaxFalloffThisStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 305 · prototype

```
float SkinPaintTool::FSkinToolWeights::SetCurrentFalloffAndGetMaxFalloffThisStroke(int32 VertexID,float CurrentStrength)
```

[Разбор связанной реализации](symbols-0671.md#sym-670243)

<a id="sym-670860"></a>

## SkinPaintTool::FSkinToolWeights::ApplyEditsToCurrentWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 307 · prototype

```
void SkinPaintTool::FSkinToolWeights::ApplyEditsToCurrentWeights(const FMultiBoneWeightEdits & Edits,FVertexChangeTracker & InOutVertexChangeTracker)
```

[Разбор связанной реализации](symbols-0671.md#sym-670244)

<a id="sym-670861"></a>

## SkinPaintTool::FSkinToolWeights::UpdateIsBoneWeighted

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 309 · prototype

```
void SkinPaintTool::FSkinToolWeights::UpdateIsBoneWeighted(BoneIndex BoneToUpdate)
```

[Разбор связанной реализации](symbols-0671.md#sym-670249)

<a id="sym-670862"></a>

## SkinPaintTool::FSkinToolWeights::GetParentBoneToWeightTo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 311 · prototype

```
BoneIndex SkinPaintTool::FSkinToolWeights::GetParentBoneToWeightTo(BoneIndex ChildBone)
```

[Разбор связанной реализации](symbols-0671.md#sym-670250)

<a id="sym-670863"></a>

## SkinPaintTool::FSkinMirrorData::EnsureMirrorDataIsUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 348 · prototype

```
void SkinPaintTool::FSkinMirrorData::EnsureMirrorDataIsUpdated(const TArray<FName> & BoneNames,const TMap<FName,BoneIndex> & BoneNameToIndexMap,const FReferenceSkeleton & RefSkeleton,const TArray<FVector> & RefPoseVertices,EAxis::Type InMirrorAxis,EMirrorDirection InMirrorDirection)
```

[Разбор связанной реализации](symbols-0671.md#sym-670340)

Комментарий исходника

```
lazily updates the mirror data tables for the current skeleton/mesh/mirror plane
```

<a id="sym-670864"></a>

## SkinPaintTool::FSkinMirrorData::GetBoneMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 357 · function

```
const TMap<int32,int32> & SkinPaintTool::FSkinMirrorData::GetBoneMap() const
```

Границы Ctags · строки 357–357

```
357 Возвращает BoneMap
```

<a id="sym-670865"></a>

## SkinPaintTool::FSkinMirrorData::GetVertexMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 359 · prototype

```
const TMap<int32,int32> & SkinPaintTool::FSkinMirrorData::GetVertexMap() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670342)

Комментарий исходника

```
get the map of Target > Source vertex ids across the current mirror plane
```

<a id="sym-670866"></a>

## SkinPaintTool::FSkinMirrorData::IsPointOnTargetMirrorSide

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 361 · prototype

```
bool SkinPaintTool::FSkinMirrorData::IsPointOnTargetMirrorSide(const FVector & InPoint) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670343)

Комментарий исходника

```
return true if the point lies on the TARGET side of the mirror plane
```

<a id="sym-670867"></a>

## SkinPaintTool::FSkinMirrorData::SetNeedsReinitialized

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 363 · function

```
void SkinPaintTool::FSkinMirrorData::SetNeedsReinitialized()
```

Выполняет присваивание bIsInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 363–363

```
363 Записывает в bIsInitialized значение false
```

<a id="sym-670868"></a>

## FSkinWeightsPaintToolCommands::FSkinWeightsPaintToolCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 380 · prototype

```
FSkinWeightsPaintToolCommands::FSkinWeightsPaintToolCommands()
```

[Разбор связанной реализации](symbols-0671.md#sym-670256)

<a id="sym-670869"></a>

## FSkinWeightsPaintToolCommands::RegisterCommands

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 382 · prototype

```
void FSkinWeightsPaintToolCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0671.md#sym-670257)

<a id="sym-670870"></a>

## USkinWeightsPaintToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 403 · prototype

```
UE_API UMeshSurfacePointTool * USkinWeightsPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670258)

<a id="sym-670871"></a>

## USkinWeightsPaintToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 406 · prototype

```
UE_API const FToolTargetTypeRequirements & USkinWeightsPaintToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670259)

<a id="sym-670872"></a>

## FDirectEditWeightState::Reset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 449 · prototype

```
UE_API void FDirectEditWeightState::Reset()
```

[Разбор связанной реализации](symbols-0671.md#sym-670199)

<a id="sym-670873"></a>

## FDirectEditWeightState::GetModeDefaultValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 450 · prototype

```
UE_API float FDirectEditWeightState::GetModeDefaultValue()
```

[Разбор связанной реализации](symbols-0671.md#sym-670200)

<a id="sym-670874"></a>

## FDirectEditWeightState::GetModeMinValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 451 · prototype

```
UE_API float FDirectEditWeightState::GetModeMinValue()
```

[Разбор связанной реализации](symbols-0671.md#sym-670201)

<a id="sym-670875"></a>

## FDirectEditWeightState::GetModeMaxValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 452 · prototype

```
UE_API float FDirectEditWeightState::GetModeMaxValue()
```

[Разбор связанной реализации](symbols-0671.md#sym-670202)

<a id="sym-670876"></a>

## USkinWeightsPaintToolProperties::USkinWeightsPaintToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 461 · prototype

```
UE_API USkinWeightsPaintToolProperties::USkinWeightsPaintToolProperties()
```

[Разбор связанной реализации](symbols-0671.md#sym-670203)

<a id="sym-670877"></a>

## USkinWeightsPaintToolProperties::RestoreProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 465 · prototype

```
void USkinWeightsPaintToolProperties::RestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier=TEXT (""))
```

[Разбор связанной реализации](symbols-0671.md#sym-670204)

Комментарий исходника

```
~ Begin UInteractiveToolPropertySet interface
```

<a id="sym-670878"></a>

## USkinWeightsPaintToolProperties::GetBrushConfig

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 527 · prototype

```
UE_API FSkinWeightBrushConfig & USkinWeightsPaintToolProperties::GetBrushConfig()
```

[Разбор связанной реализации](symbols-0671.md#sym-670224)

Комментарий исходника

```
save/restore user specified settings for each tool mode
```

<a id="sym-670879"></a>

## USkinWeightsPaintToolProperties::SetSharedRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 553 · prototype

```
UE_API void USkinWeightsPaintToolProperties::SetSharedRadius(float InRadius)
```

[Разбор связанной реализации](symbols-0671.md#sym-670284)

Комментарий исходника

```
Radius and FalloffMode behave as shared brush state across all brush modes (matching the
sculpt tool's pattern). Storage is still per-mode for config serialization compatibility;
these setters propagate the value to every BrushConfig entry so the modes stay in lockstep.
```

<a id="sym-670880"></a>

## USkinWeightsPaintToolProperties::SetSharedFalloffMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 554 · prototype

```
UE_API void USkinWeightsPaintToolProperties::SetSharedFalloffMode(EWeightBrushFalloffMode InFalloffMode)
```

[Разбор связанной реализации](symbols-0671.md#sym-670285)

<a id="sym-670881"></a>

## USkinWeightsPaintToolProperties::GetDesiredSkinWeightProfileForTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 569 · prototype

```
UE_API FName USkinWeightsPaintToolProperties::GetDesiredSkinWeightProfileForTool() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670223)

<a id="sym-670882"></a>

## USkinWeightsPaintToolProperties::SetComponentMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 575 · prototype

```
UE_API void USkinWeightsPaintToolProperties::SetComponentMode(EComponentSelectionMode InComponentMode)
```

[Разбор связанной реализации](symbols-0671.md#sym-670281)

<a id="sym-670883"></a>

## USkinWeightsPaintToolProperties::SetComponentSelectionMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 583 · prototype

```
UE_API void USkinWeightsPaintToolProperties::SetComponentSelectionMode(const EComponentSelectionMode InComponentMode,const bool bInConvertSelection)
```

[Разбор связанной реализации](symbols-0671.md#sym-670282)

Комментарий исходника

```
Sets the component selection mode 

@param InComponentMode		The component selection mode to set
@param bInConvertSelection	When set to true, converts the current selection to the new mode
```

<a id="sym-670884"></a>

## USkinWeightsPaintToolProperties::SetFalloffMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 585 · prototype

```
UE_API void USkinWeightsPaintToolProperties::SetFalloffMode(EWeightBrushFalloffMode InFalloffMode)
```

[Разбор связанной реализации](symbols-0671.md#sym-670283)

<a id="sym-670885"></a>

## USkinWeightsPaintToolProperties::SetColorMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 586 · prototype

```
UE_API void USkinWeightsPaintToolProperties::SetColorMode(EWeightColorMode InColorMode)
```

[Разбор связанной реализации](symbols-0671.md#sym-670286)

<a id="sym-670886"></a>

## USkinWeightsPaintToolProperties::SetBrushMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 587 · prototype

```
UE_API void USkinWeightsPaintToolProperties::SetBrushMode(EWeightEditOperation InBrushMode)
```

[Разбор связанной реализации](symbols-0671.md#sym-670287)

<a id="sym-670887"></a>

## USkinWeightsPaintToolProperties::GetTargetSkinWeightProfilesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 603 · prototype

```
UE_API TArray<FName> USkinWeightsPaintToolProperties::GetTargetSkinWeightProfilesFunc() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670207)

<a id="sym-670888"></a>

## USkinWeightsPaintToolProperties::GetSourceLODsFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 605 · prototype

```
UE_API TArray<FName> USkinWeightsPaintToolProperties::GetSourceLODsFunc() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670208)

<a id="sym-670889"></a>

## USkinWeightsPaintToolProperties::GetSourceSkinWeightProfilesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 607 · prototype

```
UE_API TArray<FName> USkinWeightsPaintToolProperties::GetSourceSkinWeightProfilesFunc() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670209)

<a id="sym-670890"></a>

## UWeightToolTransferManager::InitialSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 637 · prototype

```
UE_API void UWeightToolTransferManager::InitialSetup(USkinWeightsPaintTool * InWeightTool,FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0671.md#sym-670210)

Комментарий исходника

```
this must be called from within the parent tool's Setup() so that the selection mechanics are registered for capturing input
```

<a id="sym-670891"></a>

## UWeightToolTransferManager::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 640 · prototype

```
UE_API void UWeightToolTransferManager::Shutdown()
```

[Разбор связанной реализации](symbols-0671.md#sym-670213)

Комментарий исходника

```
called when the tool is shutdown
```

<a id="sym-670892"></a>

## UWeightToolTransferManager::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 643 · prototype

```
UE_API void UWeightToolTransferManager::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0671.md#sym-670214)

Комментарий исходника

```
render the selection mechanism
```

<a id="sym-670893"></a>

## UWeightToolTransferManager::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 644 · prototype

```
UE_API void UWeightToolTransferManager::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0671.md#sym-670215)

<a id="sym-670894"></a>

## UWeightToolTransferManager::SetSourceMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 647 · prototype

```
UE_API void UWeightToolTransferManager::SetSourceMesh(USkeletalMesh * InSkeletalMesh=nullptr)
```

[Разбор связанной реализации](symbols-0671.md#sym-670212)

Комментарий исходника

```
update the mesh we are transferring from
```

<a id="sym-670895"></a>

## UWeightToolTransferManager::TransferWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 650 · prototype

```
UE_API void UWeightToolTransferManager::TransferWeights()
```

[Разбор связанной реализации](symbols-0671.md#sym-670216)

Комментарий исходника

```
run the weight transfer
```

<a id="sym-670896"></a>

## UWeightToolTransferManager::CanTransferWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 653 · prototype

```
UE_API bool UWeightToolTransferManager::CanTransferWeights() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670220)

Комментарий исходника

```
returns true if everything is setup and ready to transfer
```

<a id="sym-670897"></a>

## UWeightToolTransferManager::GetTarget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 656 · function

```
UToolTarget * UWeightToolTransferManager::GetTarget() const
```

AST · строки 656–656

```
656 Возвращает SourceTarget
```

<a id="sym-670898"></a>

## UWeightToolTransferManager::GetPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 659 · function

```
UPreviewMesh * UWeightToolTransferManager::GetPreviewMesh() const
```

AST · строки 659–659

```
659 Возвращает SourcePreviewMesh
```

<a id="sym-670899"></a>

## UWeightToolTransferManager::GetMeshSelector

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 662 · function

```
UToolMeshSelector * UWeightToolTransferManager::GetMeshSelector() const
```

AST · строки 662–662

```
662 Возвращает MeshSelector
```

<a id="sym-670900"></a>

## UWeightToolTransferManager::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 665 · prototype

```
UE_API void UWeightToolTransferManager::OnPropertyModified(const USkinWeightsPaintToolProperties * WeightToolProperties,const FProperty * ModifiedProperty)
```

[Разбор связанной реализации](symbols-0671.md#sym-670221)

Комментарий исходника

```
called when tool settings are modified
```

<a id="sym-670901"></a>

## UWeightToolTransferManager::TransferWeightsFromOtherMeshOrSubset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 670 · prototype

```
UE_API void UWeightToolTransferManager::TransferWeightsFromOtherMeshOrSubset()
```

[Разбор связанной реализации](symbols-0671.md#sym-670217)

Комментарий исходника

```
actually run the weight transfer to copy weights from the source to the target
```

<a id="sym-670902"></a>

## UWeightToolTransferManager::TransferWeightsFromSameMeshAndLOD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 673 · prototype

```
UE_API void UWeightToolTransferManager::TransferWeightsFromSameMeshAndLOD()
```

[Разбор связанной реализации](symbols-0671.md#sym-670219)

Комментарий исходника

```
actually run the weight transfer to copy weights from the source to the target
```

<a id="sym-670903"></a>

## UWeightToolTransferManager::ApplyTranferredWeightsAsTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 675 · prototype

```
UE_API void UWeightToolTransferManager::ApplyTranferredWeightsAsTransaction(const UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute * InTransferredSkinWeights,const TArray<int32> & InVertexSubset,const FDynamicMesh3 & InTargetMesh)
```

[Разбор связанной реализации](symbols-0671.md#sym-670222)

<a id="sym-670904"></a>

## UWeightToolSelectionIsolator::InitialSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 700 · prototype

```
UE_API void UWeightToolSelectionIsolator::InitialSetup(USkinWeightsPaintTool * InTool)
```

[Разбор связанной реализации](symbols-0671.md#sym-670384)

Комментарий исходника

```
call during tool Setup()
```

<a id="sym-670905"></a>

## UWeightToolSelectionIsolator::UpdateIsolatedSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 703 · prototype

```
UE_API void UWeightToolSelectionIsolator::UpdateIsolatedSelection()
```

[Разбор связанной реализации](symbols-0671.md#sym-670385)

Комментарий исходника

```
call every tick to apply deferred changes to mesh
```

<a id="sym-670906"></a>

## UWeightToolSelectionIsolator::CanIsolate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 706 · prototype

```
UE_API bool UWeightToolSelectionIsolator::CanIsolate() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670386)

Комментарий исходника

```
returns true if further isolation can be performed
```

<a id="sym-670907"></a>

## UWeightToolSelectionIsolator::IsMeshIsolated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 709 · prototype

```
UE_API bool UWeightToolSelectionIsolator::IsMeshIsolated() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670387)

Комментарий исходника

```
returns true if any triangles are currently isolated
```

<a id="sym-670908"></a>

## UWeightToolSelectionIsolator::IsolateSelectionAsTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 712 · prototype

```
UE_API void UWeightToolSelectionIsolator::IsolateSelectionAsTransaction()
```

[Разбор связанной реализации](symbols-0671.md#sym-670388)

Комментарий исходника

```
isolate the current selection
```

<a id="sym-670909"></a>

## UWeightToolSelectionIsolator::UnIsolateSelectionAsTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 715 · prototype

```
UE_API void UWeightToolSelectionIsolator::UnIsolateSelectionAsTransaction()
```

[Разбор связанной реализации](symbols-0671.md#sym-670389)

Комментарий исходника

```
unisolate the current selection
```

<a id="sym-670910"></a>

## UWeightToolSelectionIsolator::SetTrianglesToIsolate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 718 · prototype

```
UE_API void UWeightToolSelectionIsolator::SetTrianglesToIsolate(const TArray<int32> & TrianglesToIsolate)
```

[Разбор связанной реализации](symbols-0671.md#sym-670390)

Комментарий исходника

```
isolate the array of triangles
```

<a id="sym-670911"></a>

## UWeightToolSelectionIsolator::RestoreFullMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 721 · prototype

```
UE_API void UWeightToolSelectionIsolator::RestoreFullMesh()
```

[Разбор связанной реализации](symbols-0671.md#sym-670391)

Комментарий исходника

```
restores the whole mesh
```

<a id="sym-670912"></a>

## UWeightToolSelectionIsolator::ApplyWeightsToFullMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 724 · prototype

```
UE_API void UWeightToolSelectionIsolator::ApplyWeightsToFullMesh() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670392)

Комментарий исходника

```
apply weights directly
```

<a id="sym-670913"></a>

## UWeightToolSelectionIsolator::GetIsolatedTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 727 · function

```
const TArray<int32> & UWeightToolSelectionIsolator::GetIsolatedTriangles()
```

Границы Ctags · строки 727–727

```
727 Возвращает CurrentlyIsolatedTriangles
```

<a id="sym-670914"></a>

## UWeightToolSelectionIsolator::GetPartialSubmesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 730 · function

```
const UE::Geometry::FDynamicSubmesh3 & UWeightToolSelectionIsolator::GetPartialSubmesh() const
```

Границы Ctags · строки 730–730

```
730 Возвращает PartialSubMesh
```

<a id="sym-670915"></a>

## UWeightToolSelectionIsolator::GetWeightTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 733 · function

```
USkinWeightsPaintTool & UWeightToolSelectionIsolator::GetWeightTool() const
```

Границы Ctags · строки 733–733

```
733 Возвращает *WeightTool
```

<a id="sym-670916"></a>

## UWeightToolSelectionIsolator::PartialToFullMeshVertexIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 737 · prototype

```
UE_API int32 UWeightToolSelectionIsolator::PartialToFullMeshVertexIndex(int32 PartialMeshVertexIndex) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670394)

Комментарий исходника

```
convert to/from partial-isolated and full mesh vertex indices
```

<a id="sym-670917"></a>

## UWeightToolSelectionIsolator::FullToPartialMeshVertexIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 738 · prototype

```
UE_API int32 UWeightToolSelectionIsolator::FullToPartialMeshVertexIndex(int32 FullMeshVertexIndex) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670395)

<a id="sym-670918"></a>

## UWeightToolSelectionIsolator::GetPartialMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 741 · prototype

```
UE_API const FDynamicMesh3 & UWeightToolSelectionIsolator::GetPartialMesh() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670396)

Комментарий исходника

```
returns the isolated partial mesh (if PartialMeshDescription is not null, this will return an empty DynamicMesh3)
```

<a id="sym-670919"></a>

## UWeightToolSelectionIsolator::CreatePartialMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 745 · prototype

```
UE_API void UWeightToolSelectionIsolator::CreatePartialMesh()
```

[Разбор связанной реализации](symbols-0671.md#sym-670397)

<a id="sym-670920"></a>

## FIsolateSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 767 · prototype

```
UE_API void FIsolateSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0671.md#sym-670288)

<a id="sym-670921"></a>

## FIsolateSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 768 · prototype

```
UE_API void FIsolateSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0671.md#sym-670289)

<a id="sym-670922"></a>

## FIsolateSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 769 · prototype

```
UE_API FString FIsolateSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670290)

<a id="sym-670923"></a>

## USkinWeightsPaintTool::GetEditingLOD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 792 · prototype

```
UE_API EMeshLODIdentifier USkinWeightsPaintTool::GetEditingLOD()
```

[Разбор связанной реализации](symbols-0671.md#sym-670291)

Комментарий исходника

```
Derived tools can optionally override these if they are invoked in editors that don't offer skeletal mesh editor context object
```

<a id="sym-670924"></a>

## USkinWeightsPaintTool::GetComponentSpaceBoneTransforms

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 793 · prototype

```
UE_API const TArray<FTransform> & USkinWeightsPaintTool::GetComponentSpaceBoneTransforms()
```

[Разбор связанной реализации](symbols-0671.md#sym-670292)

<a id="sym-670925"></a>

## USkinWeightsPaintTool::ToggleBoneManipulation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 794 · prototype

```
UE_API void USkinWeightsPaintTool::ToggleBoneManipulation(bool bEnable)
```

[Разбор связанной реализации](symbols-0671.md#sym-670293)

<a id="sym-670926"></a>

## USkinWeightsPaintTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 797 · function

```
bool USkinWeightsPaintTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 797–797

```
797 Возвращает true
```

<a id="sym-670927"></a>

## USkinWeightsPaintTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 798 · function

```
bool USkinWeightsPaintTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 798–798

```
798 Возвращает true
```

<a id="sym-670928"></a>

## USkinWeightsPaintTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 799 · function

```
bool USkinWeightsPaintTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 799–799

```
799 Возвращает true
```

<a id="sym-670929"></a>

## USkinWeightsPaintTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 800 · prototype

```
UE_API bool USkinWeightsPaintTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0671.md#sym-670294)

<a id="sym-670930"></a>

## USkinWeightsPaintTool::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 801 · prototype

```
UE_API void USkinWeightsPaintTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0671.md#sym-670296)

<a id="sym-670931"></a>

## USkinWeightsPaintTool::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 802 · prototype

```
UE_API void USkinWeightsPaintTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0671.md#sym-670297)

<a id="sym-670932"></a>

## USkinWeightsPaintTool::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 803 · prototype

```
UE_API void USkinWeightsPaintTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0671.md#sym-670298)

<a id="sym-670933"></a>

## USkinWeightsPaintTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 804 · prototype

```
UE_API bool USkinWeightsPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0671.md#sym-670299)

<a id="sym-670934"></a>

## USkinWeightsPaintTool::EstimateMaximumTargetDimension

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 805 · prototype

```
UE_API double USkinWeightsPaintTool::EstimateMaximumTargetDimension()
```

[Разбор связанной реализации](symbols-0671.md#sym-670300)

<a id="sym-670935"></a>

## USkinWeightsPaintTool::SetupBrushStampIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 806 · prototype

```
UE_API void USkinWeightsPaintTool::SetupBrushStampIndicator()
```

[Разбор связанной реализации](symbols-0671.md#sym-670269)

<a id="sym-670936"></a>

## USkinWeightsPaintTool::UpdateBrushStampIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 807 · prototype

```
UE_API void USkinWeightsPaintTool::UpdateBrushStampIndicator()
```

[Разбор связанной реализации](symbols-0671.md#sym-670270)

<a id="sym-670937"></a>

## USkinWeightsPaintTool::ShutdownBrushStampIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 808 · prototype

```
UE_API void USkinWeightsPaintTool::ShutdownBrushStampIndicator()
```

[Разбор связанной реализации](symbols-0671.md#sym-670271)

<a id="sym-670938"></a>

## USkinWeightsPaintTool::Init

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 810 · prototype

```
UE_API void USkinWeightsPaintTool::Init(const FToolBuilderState & InSceneState)
```

[Разбор связанной реализации](symbols-0671.md#sym-670260)

<a id="sym-670939"></a>

## USkinWeightsPaintTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 813 · prototype

```
UE_API void USkinWeightsPaintTool::Setup()
```

[Разбор связанной реализации](symbols-0671.md#sym-670261)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-670940"></a>

## USkinWeightsPaintTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 814 · prototype

```
UE_API void USkinWeightsPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0671.md#sym-670266)

<a id="sym-670941"></a>

## USkinWeightsPaintTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 815 · prototype

```
UE_API void USkinWeightsPaintTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0671.md#sym-670267)

<a id="sym-670942"></a>

## USkinWeightsPaintTool::GetActiveSkinWeightProfileName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 817 · prototype

```
UE_API FName USkinWeightsPaintTool::GetActiveSkinWeightProfileName() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670268)

<a id="sym-670943"></a>

## USkinWeightsPaintTool::SupportsWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 820 · function

```
bool USkinWeightsPaintTool::SupportsWorldSpaceFocusBox()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 820–820

```
820 Возвращает true
```

<a id="sym-670944"></a>

## USkinWeightsPaintTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 821 · prototype

```
UE_API FBox USkinWeightsPaintTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0671.md#sym-670273)

<a id="sym-670945"></a>

## USkinWeightsPaintTool::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 824 · prototype

```
UE_API void USkinWeightsPaintTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0671.md#sym-670274)

Комментарий исходника

```
IClickDragBehaviorTarget implementation
```

<a id="sym-670946"></a>

## USkinWeightsPaintTool::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 825 · prototype

```
UE_API FInputRayHit USkinWeightsPaintTool::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-0671.md#sym-670275)

<a id="sym-670947"></a>

## USkinWeightsPaintTool::ExternalUpdateSkinWeightLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 828 · prototype

```
UE_API void USkinWeightsPaintTool::ExternalUpdateSkinWeightLayer(const FName InSkinWeightProfile)
```

[Разбор связанной реализации](symbols-0671.md#sym-670339)

Комментарий исходника

```
Switches active skin profile during undo/redo replay.
```

<a id="sym-670948"></a>

## USkinWeightsPaintTool::MirrorWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 831 · prototype

```
UE_API void USkinWeightsPaintTool::MirrorWeights(EAxis::Type Axis,EMirrorDirection Direction)
```

[Разбор связанной реализации](symbols-0671.md#sym-670344)

Комментарий исходника

```
weight editing operations (selection based)
```

<a id="sym-670949"></a>

## USkinWeightsPaintTool::PruneWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 832 · prototype

```
UE_API void USkinWeightsPaintTool::PruneWeights(const float Threshold,const TArray<BoneIndex> & BonesToPrune)
```

[Разбор связанной реализации](symbols-0671.md#sym-670346)

<a id="sym-670950"></a>

## USkinWeightsPaintTool::AverageWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 833 · prototype

```
UE_API void USkinWeightsPaintTool::AverageWeights(const float Strength)
```

[Разбор связанной реализации](symbols-0671.md#sym-670347)

<a id="sym-670951"></a>

## USkinWeightsPaintTool::NormalizeWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 834 · prototype

```
UE_API void USkinWeightsPaintTool::NormalizeWeights()
```

[Разбор связанной реализации](symbols-0671.md#sym-670348)

<a id="sym-670952"></a>

## USkinWeightsPaintTool::HammerWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 835 · prototype

```
UE_API void USkinWeightsPaintTool::HammerWeights()
```

[Разбор связанной реализации](symbols-0671.md#sym-670349)

<a id="sym-670953"></a>

## USkinWeightsPaintTool::ClampInfluences

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 836 · prototype

```
UE_API void USkinWeightsPaintTool::ClampInfluences(const int32 MaxInfluences)
```

[Разбор связанной реализации](symbols-0671.md#sym-670350)

<a id="sym-670954"></a>

## USkinWeightsPaintTool::TruncateWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 841 · prototype

```
UE_API void USkinWeightsPaintTool::TruncateWeightMap(TMap<BoneIndex,float> & InOutWeights,int32 NumLockedBones=0)
```

[Разбор связанной реализации](symbols-0671.md#sym-670354)

Комментарий исходника

```
HELPER functions for modifying weights

given a map of BoneIndex > Weight values for a single vertex, modify the map by removing the smallest weights to fit in Max Influences - NumLockedBones
```

<a id="sym-670955"></a>

## USkinWeightsPaintTool::NormalizeWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 843 · prototype

```
UE_API void USkinWeightsPaintTool::NormalizeWeightMap(TMap<BoneIndex,float> & InOutWeights,float ExpectedSum=1.0f)
```

[Разбор связанной реализации](symbols-0671.md#sym-670356)

Комментарий исходника

```
given a map of BoneIndex > Weight values for a single vertex, modify the weights to sum to ExpectedSum
```

<a id="sym-670956"></a>

## USkinWeightsPaintTool::AccumulateWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 845 · prototype

```
UE_API void USkinWeightsPaintTool::AccumulateWeights(const TArray<SkinPaintTool::VertexWeights> & AllWeights,const TArray<VertexIndex> & VerticesToAccumulate,const TSet<BoneIndex> & ExcludedBones,TMap<BoneIndex,float> & OutAccumulatedWeights)
```

[Разбор связанной реализации](symbols-0671.md#sym-670357)

Комментарий исходника

```
sum all the weights on all bones for a given list of vertices (results are not normalized!)
```

<a id="sym-670957"></a>

## USkinWeightsPaintTool::GetLockedWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 852 · prototype

```
UE_API void USkinWeightsPaintTool::GetLockedWeight(const TArray<SkinPaintTool::VertexWeights> & AllWeights,VertexIndex InVertexID,const TSet<BoneIndex> & LockedBones,float & OutTotalLockedWeight,int32 & OutNumLockedBones)
```

Комментарий исходника

```
query information about how weights are locked on a specific vertex
```

<a id="sym-670958"></a>

## USkinWeightsPaintTool::CopyWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 860 · prototype

```
UE_API void USkinWeightsPaintTool::CopyWeights()
```

[Разбор связанной реализации](symbols-0671.md#sym-670352)

Комментарий исходника

```
copy paste
```

<a id="sym-670959"></a>

## USkinWeightsPaintTool::PasteWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 861 · prototype

```
UE_API void USkinWeightsPaintTool::PasteWeights()
```

[Разбор связанной реализации](symbols-0671.md#sym-670353)

<a id="sym-670960"></a>

## USkinWeightsPaintTool::EditWeightsOnVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 865 · prototype

```
UE_API void USkinWeightsPaintTool::EditWeightsOnVertices(BoneIndex Bone,const float Value,const int32 Iterations,EWeightEditOperation EditOperation,const TArray<VertexIndex> & VerticesToEdit,const bool bShouldTransact)
```

[Разбор связанной реализации](symbols-0671.md#sym-670345)

Комментарий исходника

```
method to set weights directly (numeric input, for example)
```

<a id="sym-670961"></a>

## USkinWeightsPaintTool::ToggleEditingMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 874 · prototype

```
UE_API void USkinWeightsPaintTool::ToggleEditingMode()
```

[Разбор связанной реализации](symbols-0671.md#sym-670380)

Комментарий исходника

```
toggle brush / selection mode
```

<a id="sym-670962"></a>

## USkinWeightsPaintTool::UpdateSelectorState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 876 · prototype

```
UE_API void USkinWeightsPaintTool::UpdateSelectorState() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670381)

Комментарий исходника

```
update the state of the mesh selectors
```

<a id="sym-670963"></a>

## USkinWeightsPaintTool::GetMainMeshSelector

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 879 · prototype

```
UE_API UToolMeshSelector * USkinWeightsPaintTool::GetMainMeshSelector()
```

[Разбор связанной реализации](symbols-0671.md#sym-670382)

Комментарий исходника

```
get access to the mesh selector for the main mesh
```

<a id="sym-670964"></a>

## USkinWeightsPaintTool::GetActiveMeshSelector

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 881 · prototype

```
UE_API UToolMeshSelector * USkinWeightsPaintTool::GetActiveMeshSelector()
```

[Разбор связанной реализации](symbols-0671.md#sym-670383)

Комментарий исходника

```
get access to the currently active mesh selector (may be on the transfer source mesh)
```

<a id="sym-670965"></a>

## USkinWeightsPaintTool::HasActiveSelectionOnMainMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 883 · prototype

```
UE_API bool USkinWeightsPaintTool::HasActiveSelectionOnMainMesh()
```

[Разбор связанной реализации](symbols-0671.md#sym-670398)

Комментарий исходника

```
does the main mesh have an active selection ("active" meaning the selection is currently being rendered in the view and is editable)
```

<a id="sym-670966"></a>

## USkinWeightsPaintTool::SelectAffected

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 885 · prototype

```
UE_API void USkinWeightsPaintTool::SelectAffected() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670399)

Комментарий исходника

```
select all vertices affected by the currently selected bone(s)
```

<a id="sym-670967"></a>

## USkinWeightsPaintTool::SelectByInfluenceCount

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 887 · prototype

```
UE_API void USkinWeightsPaintTool::SelectByInfluenceCount(const int32 MinInfluences) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670401)

Комментарий исходника

```
select all vertices affected by at least MinInfluences number of bones
```

<a id="sym-670968"></a>

## USkinWeightsPaintTool::GetInfluences

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 890 · prototype

```
UE_API void USkinWeightsPaintTool::GetInfluences(const TArray<int32> & VertexIndices,TArray<BoneIndex> & OutBoneIndices)
```

[Разбор связанной реализации](symbols-0671.md#sym-670403)

Комментарий исходника

```
get the average weight value of each influence on the given vertices
```

<a id="sym-670969"></a>

## USkinWeightsPaintTool::GetAverageWeightOnBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 892 · prototype

```
UE_API float USkinWeightsPaintTool::GetAverageWeightOnBone(const BoneIndex InBoneIndex,const TArray<int32> & VertexIndices)
```

[Разбор связанной реализации](symbols-0671.md#sym-670405)

Комментарий исходника

```
get the average weight value of a single bone on the given vertices
```

<a id="sym-670970"></a>

## USkinWeightsPaintTool::GetBoneNameFromIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 894 · prototype

```
UE_API FName USkinWeightsPaintTool::GetBoneNameFromIndex(BoneIndex InIndex) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670406)

Комментарий исходника

```
convert an index to a name
```

<a id="sym-670971"></a>

## USkinWeightsPaintTool::GetCurrentBoneIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 896 · prototype

```
UE_API BoneIndex USkinWeightsPaintTool::GetCurrentBoneIndex() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670407)

Комментарий исходника

```
get the currently selected bone
```

<a id="sym-670972"></a>

## USkinWeightsPaintTool::GetVerticesAffectedByBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 898 · prototype

```
UE_API void USkinWeightsPaintTool::GetVerticesAffectedByBone(BoneIndex IndexOfBone,TSet<int32> & OutVertexIndices) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670402)

Комментарий исходника

```
get a list of vertices affected by the given bone
```

<a id="sym-670973"></a>

## USkinWeightsPaintTool::SetDisplayVertexColors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 901 · prototype

```
UE_API void USkinWeightsPaintTool::SetDisplayVertexColors(bool bShowVertexColors=true)
```

[Разбор связанной реализации](symbols-0671.md#sym-670408)

Комментарий исходника

```
toggle the display of weights on the preview mesh (if false, uses the normal skeletal mesh material)
```

<a id="sym-670974"></a>

## USkinWeightsPaintTool::SetFocusInViewport

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 903 · prototype

```
UE_API void USkinWeightsPaintTool::SetFocusInViewport() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670329)

Комментарий исходника

```
set focus back to viewport so that hotkeys are immediately detected while hovering
```

<a id="sym-670975"></a>

## USkinWeightsPaintTool::GetTargetManager

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 906 · function

```
UToolTargetManager * USkinWeightsPaintTool::GetTargetManager() const
```

Возвращает результат TargetManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–906

```
906 Возвращает TargetManager.Get()
```

<a id="sym-670976"></a>

## USkinWeightsPaintTool::SetTargetManager

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 909 · function

```
void USkinWeightsPaintTool::SetTargetManager(UToolTargetManager * InTargetManager)
```

Выполняет присваивание TargetManager из InTargetManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 909–909

```
909 Записывает в TargetManager значение InTargetManager
```

<a id="sym-670977"></a>

## USkinWeightsPaintTool::GetWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 912 · function

```
SkinPaintTool::FSkinToolWeights & USkinWeightsPaintTool::GetWeights()
```

Границы Ctags · строки 912–912

```
912 Возвращает Weights
```

<a id="sym-670978"></a>

## USkinWeightsPaintTool::GetWeightTransferManager

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 915 · function

```
UWeightToolTransferManager * USkinWeightsPaintTool::GetWeightTransferManager() const
```

AST · строки 915–915

```
915 Возвращает TransferManager
```

<a id="sym-670979"></a>

## USkinWeightsPaintTool::GetViewportClient

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 918 · prototype

```
UE_API FEditorViewportClient * USkinWeightsPaintTool::GetViewportClient() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670331)

Комментарий исходника

```
get the viewport this tool is operating in
```

<a id="sym-670980"></a>

## USkinWeightsPaintTool::GetSelectionIsolator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 921 · function

```
UWeightToolSelectionIsolator * USkinWeightsPaintTool::GetSelectionIsolator() const
```

AST · строки 921–921

```
921 Возвращает SelectionIsolator
```

<a id="sym-670981"></a>

## USkinWeightsPaintTool::GetMeshElementsDisplay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 924 · function

```
UMeshElementsVisualizer * USkinWeightsPaintTool::GetMeshElementsDisplay() const
```

AST · строки 924–924

```
924 Возвращает MeshElementsDisplay
```

<a id="sym-670982"></a>

## USkinWeightsPaintTool::GetWeightToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 927 · prototype

```
UE_API USkinWeightsPaintToolProperties * USkinWeightsPaintTool::GetWeightToolProperties() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670332)

Комментарий исходника

```
get the tool properties
```

<a id="sym-670983"></a>

## USkinWeightsPaintTool::GetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 930 · function

```
FDynamicMesh3 & USkinWeightsPaintTool::GetMesh()
```

Границы Ctags · строки 930–930

```
930 Возвращает EditedMesh
```

<a id="sym-670984"></a>

## USkinWeightsPaintTool::GetDefaultIsolationTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 934 · prototype

```
UE_API const TArray<int32> & USkinWeightsPaintTool::GetDefaultIsolationTriangles() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670333)

Комментарий исходника

```
Returns default isolation triangles from the editor context (empty if none).
Stable for the tool's lifetime — the mode saves/restores isolation around tool activation.
```

<a id="sym-670985"></a>

## USkinWeightsPaintTool::GetFinalLockedBoneIndices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 937 · prototype

```
UE_API const TSet<int32> & USkinWeightsPaintTool::GetFinalLockedBoneIndices()
```

[Разбор связанной реализации](symbols-0671.md#sym-670334)

Комментарий исходника

```
get the set of bones whose weights are actually locked, taking into account bBypassAllLocks
```

<a id="sym-670986"></a>

## USkinWeightsPaintTool::GetRawLockedBoneIndices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 940 · prototype

```
UE_API const TSet<int32> & USkinWeightsPaintTool::GetRawLockedBoneIndices()
```

[Разбор связанной реализации](symbols-0671.md#sym-670335)

Комментарий исходника

```
get the set of bones whose weights are locked by user, does not consider bBypassAllLocks
```

<a id="sym-670987"></a>

## USkinWeightsPaintTool::IsBypassingAllLocks

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 943 · prototype

```
UE_API bool USkinWeightsPaintTool::IsBypassingAllLocks() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670336)

Комментарий исходника

```
whether weight edits should respect locks or not
```

<a id="sym-670988"></a>

## USkinWeightsPaintTool::ShouldProceedWithAllBonesUnlocked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 946 · prototype

```
UE_API bool USkinWeightsPaintTool::ShouldProceedWithAllBonesUnlocked()
```

[Разбор связанной реализации](symbols-0671.md#sym-670373)

Комментарий исходника

```
Certain operations do not support bone locking yet, show a dialog to check if user still want to proceed
```

<a id="sym-670989"></a>

## USkinWeightsPaintTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 958 · prototype

```
UE_API void USkinWeightsPaintTool::BeginChange()
```

[Разбор связанной реализации](symbols-0671.md#sym-670337)

Комментарий исходника

```
HOW TO EDIT WEIGHTS WITH UNDO/REDO:

"Interactive" Edits:
For multiple weight editing operations that need to be grouped into a single transaction, like dragging a slider or
dragging a brush, you must call:
1. BeginChange()
2. ApplyWeightEditsWithoutTransaction() (this may be called multiple times)
2. EndChange()
All the edits are stored into the "ActiveChange" and applied as a single transaction in EndChange().
Deformations and vertex colors will be updated throughout the duration of the change.
```

<a id="sym-670990"></a>

## USkinWeightsPaintTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 959 · prototype

```
UE_API void USkinWeightsPaintTool::EndChange(const FText & TransactionLabel)
```

[Разбор связанной реализации](symbols-0671.md#sym-670338)

<a id="sym-670991"></a>

## USkinWeightsPaintTool::ApplyWeightEditsWithoutTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 960 · prototype

```
UE_API void USkinWeightsPaintTool::ApplyWeightEditsWithoutTransaction(const SkinPaintTool::FMultiBoneWeightEdits & WeightEdits)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3435](symbols-0671.md#sym-670317) · [строка 3638](symbols-0671.md#sym-670325) · [строка 4175](symbols-0671.md#sym-670345)

<a id="sym-670992"></a>

## USkinWeightsPaintTool::ApplyWeightEditsAsTransaction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 964 · prototype

```
UE_API void USkinWeightsPaintTool::ApplyWeightEditsAsTransaction(const SkinPaintTool::FMultiBoneWeightEdits & WeightEdits,const FText & TransactionLabel)
```

Комментарий исходника

```
"One-off" Edits:
For all one-and-done edits, you can call ApplyWeightEditsAsTransaction().
It will Begin/End the change and create a transaction for it.
```

<a id="sym-670993"></a>

## USkinWeightsPaintTool::UpdateCurrentlyEditedMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 967 · prototype

```
UE_API void USkinWeightsPaintTool::UpdateCurrentlyEditedMesh(const FDynamicMesh3 & InDynamicMesh)
```

[Разбор связанной реализации](symbols-0671.md#sym-670278)

Комментарий исходника

```
call this whenever the target mesh is modified
```

<a id="sym-670994"></a>

## USkinWeightsPaintTool::UpdateBrushIndicators

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 970 · prototype

```
UE_API void USkinWeightsPaintTool::UpdateBrushIndicators()
```

[Разбор связанной реализации](symbols-0671.md#sym-670272)

Комментарий исходника

```
Update the brush indicators visibility state
```

<a id="sym-670995"></a>

## USkinWeightsPaintTool::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 973 · prototype

```
USkinWeightsPaintTool::DECLARE_MULTICAST_DELEGATE(FOnSelectionChanged)
```

Явное объявление · строки 973–973

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-670996"></a>

## USkinWeightsPaintTool::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 977 · prototype

```
USkinWeightsPaintTool::DECLARE_MULTICAST_DELEGATE(FOnWeightsChanged)
```

Явное объявление · строки 977–977

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWeightsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-670997"></a>

## USkinWeightsPaintTool::GetToolSkeletonTree

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 981 · function

```
const TSharedPtr<SReferenceSkeletonTree> & USkinWeightsPaintTool::GetToolSkeletonTree() const
```

Границы Ctags · строки 981–981

```
981 Возвращает ToolSkeletonTree
```

<a id="sym-670998"></a>

## USkinWeightsPaintTool::IsInputIsolationValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 984 · prototype

```
UE_API bool USkinWeightsPaintTool::IsInputIsolationValidOnOutput() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670310)

Комментарий исходника

```
ISkeletalMeshGeometryIsolationAwareTool
```

<a id="sym-670999"></a>

## USkinWeightsPaintTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 987 · prototype

```
UE_API bool USkinWeightsPaintTool::IsInputSelectionValidOnOutput()
```

[Разбор связанной реализации](symbols-0671.md#sym-670311)

Комментарий исходника

```
IInteractiveToolManageGeometrySelectionAPI
```

<a id="sym-671000"></a>

## USkinWeightsPaintTool::GetHotkeyHints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 990 · prototype

```
UE_API void USkinWeightsPaintTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670312)

Комментарий исходника

```
IHotkeyHintProvider
```

