# Записи 1139001–1140000

[По модулям](README.md) · [Предыдущий том](symbols-1139.md) · [Следующий том](symbols-1141.md)

<a id="sym-1139001"></a>

## FScopedEditorWorld::Init

Source/Editor/UnrealEd/Public/EditorWorldUtils.h, строка 54 · prototype

```
void FScopedEditorWorld::Init(UWorld * InWorld,const UWorld::InitializationValues & InInitializationValues,EWorldType::Type InWorldType=EWorldType::Editor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126545)

<a id="sym-1139002"></a>

## LoadWorldPackageForEditor

Source/Editor/UnrealEd/Public/EditorWorldUtils.h, строка 63 · prototype

```
UPackage * LoadWorldPackageForEditor(const FStringView InLongPackageName,EWorldType::Type InWorldType=EWorldType::Editor,uint32 InLoadFlags=LOAD_None)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126548)

Комментарий исходника

```
Load a world package, managing the WorldTypePreLoadMap to ensure the correct world type is specified in UWorld::PostLoad()
```

<a id="sym-1139003"></a>

## UActorElementDetailsInterface::GetDetailsObject

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementDetailsInterface.h, строка 21 · prototype

```
TUniquePtr<ITypedElementDetailsObject> UActorElementDetailsInterface::GetDetailsObject(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126551)

<a id="sym-1139004"></a>

## UActorElementEditorAssetDataInterface::GetAllReferencedAssetDatas

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorAssetDataInterface.h, строка 22 · prototype

```
TArray<FAssetData> UActorElementEditorAssetDataInterface::GetAllReferencedAssetDatas(const FTypedElementHandle & InElementHandle,const FTypedElementAssetDataReferencedOptions & InOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126552)

<a id="sym-1139005"></a>

## UActorElementsExporterT3D::UActorElementsExporterT3D

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorCopyAndPaste.h, строка 36 · prototype

```
UActorElementsExporterT3D::UActorElementsExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1127.md#sym-1126554)

<a id="sym-1139006"></a>

## UActorElementsExporterT3D::ExportText

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorCopyAndPaste.h, строка 39 · prototype

```
bool UActorElementsExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Out,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126555)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1139007"></a>

## FActorElementEditorPasteImporter::Import

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorCopyAndPaste.h, строка 45 · prototype

```
void FActorElementEditorPasteImporter::Import(FContext & Context)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126556)

<a id="sym-1139008"></a>

## FActorElementEditorPasteImporter::GetImportedElements

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorCopyAndPaste.h, строка 47 · prototype

```
TArray<FTypedElementHandle> FActorElementEditorPasteImporter::GetImportedElements()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126557)

<a id="sym-1139009"></a>

## FActorElementEditorPasteImporter::PostImportProcess

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorCopyAndPaste.h, строка 50 · prototype

```
void FActorElementEditorPasteImporter::PostImportProcess()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126558)

<a id="sym-1139010"></a>

## UActorElementEditorSelectionInterface::SelectElement

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorSelectionInterface.h, строка 25 · prototype

```
bool UActorElementEditorSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126563)

<a id="sym-1139011"></a>

## UActorElementEditorSelectionInterface::DeselectElement

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorSelectionInterface.h, строка 26 · prototype

```
bool UActorElementEditorSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126564)

<a id="sym-1139012"></a>

## UActorElementEditorSelectionInterface::IsElementSelected

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorSelectionInterface.h, строка 27 · prototype

```
bool UActorElementEditorSelectionInterface::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & SelectionSetPtr,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126565)

<a id="sym-1139013"></a>

## UActorElementEditorSelectionInterface::ShouldPreventTransactions

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorSelectionInterface.h, строка 28 · prototype

```
bool UActorElementEditorSelectionInterface::ShouldPreventTransactions(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126566)

<a id="sym-1139014"></a>

## UActorElementEditorSelectionInterface::CreateTransactedElementImpl

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorSelectionInterface.h, строка 29 · prototype

```
TUniquePtr<ITypedElementTransactedElement> UActorElementEditorSelectionInterface::CreateTransactedElementImpl()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126567)

<a id="sym-1139015"></a>

## UActorElementEditorSelectionInterface::IsActorSelected

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorSelectionInterface.h, строка 31 · prototype

```
bool UActorElementEditorSelectionInterface::IsActorSelected(const AActor * InActor,FTypedElementListConstRef InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126568)

<a id="sym-1139016"></a>

## FActorElementEditorViewportInteractionCustomization::GizmoManipulationStarted

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorViewportInteractionCustomization.h, строка 13 · prototype

```
void FActorElementEditorViewportInteractionCustomization::GizmoManipulationStarted(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126569)

<a id="sym-1139017"></a>

## FActorElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorViewportInteractionCustomization.h, строка 14 · prototype

```
void FActorElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode,const EAxisList::Type InDragAxis,const FInputDeviceState & InInputState,const FTransform & InDeltaTransform,const FVector & InPivotLocation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126570)

<a id="sym-1139018"></a>

## FActorElementEditorViewportInteractionCustomization::GizmoManipulationStopped

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorViewportInteractionCustomization.h, строка 15 · prototype

```
void FActorElementEditorViewportInteractionCustomization::GizmoManipulationStopped(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode,const ETypedElementViewportInteractionGizmoManipulationType InManipulationType)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126572)

<a id="sym-1139019"></a>

## FActorElementEditorViewportInteractionCustomization::MirrorElement

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorViewportInteractionCustomization.h, строка 16 · prototype

```
void FActorElementEditorViewportInteractionCustomization::MirrorElement(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const FVector & InMirrorScale,const FVector & InPivotLocation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126573)

<a id="sym-1139020"></a>

## FActorElementEditorViewportInteractionCustomization::GetFocusBounds

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorViewportInteractionCustomization.h, строка 17 · prototype

```
bool FActorElementEditorViewportInteractionCustomization::GetFocusBounds(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,FBoxSphereBounds & OutBounds)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126574)

<a id="sym-1139021"></a>

## FActorElementEditorViewportInteractionCustomization::ApplyDeltaToActor

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorViewportInteractionCustomization.h, строка 19 · prototype

```
void FActorElementEditorViewportInteractionCustomization::ApplyDeltaToActor(AActor * InActor,const bool InIsDelta,const FVector * InDeltaTranslationPtr,const FRotator * InDeltaRotationPtr,const FVector * InDeltaScalePtr,const FVector & InPivotLocation,const FInputDeviceState & InInputState)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126575)

<a id="sym-1139022"></a>

## UActorElementEditorWorldInterface::GetPivotOffset

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 14 · prototype

```
bool UActorElementEditorWorldInterface::GetPivotOffset(const FTypedElementHandle & InElementHandle,FVector & OutPivotOffset)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126576)

<a id="sym-1139023"></a>

## UActorElementEditorWorldInterface::SetPivotOffset

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 15 · prototype

```
bool UActorElementEditorWorldInterface::SetPivotOffset(const FTypedElementHandle & InElementHandle,const FVector & InPivotOffset)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126577)

<a id="sym-1139024"></a>

## UActorElementEditorWorldInterface::NotifyMovementStarted

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 16 · prototype

```
void UActorElementEditorWorldInterface::NotifyMovementStarted(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126578)

<a id="sym-1139025"></a>

## UActorElementEditorWorldInterface::NotifyMovementOngoing

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 17 · prototype

```
void UActorElementEditorWorldInterface::NotifyMovementOngoing(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126579)

<a id="sym-1139026"></a>

## UActorElementEditorWorldInterface::NotifyMovementEnded

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 18 · prototype

```
void UActorElementEditorWorldInterface::NotifyMovementEnded(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126580)

<a id="sym-1139027"></a>

## UActorElementEditorWorldInterface::CanDeleteElement

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 19 · prototype

```
bool UActorElementEditorWorldInterface::CanDeleteElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126581)

<a id="sym-1139028"></a>

## UActorElementEditorWorldInterface::DeleteElements

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 20 · prototype

```
bool UActorElementEditorWorldInterface::DeleteElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126582)

<a id="sym-1139029"></a>

## UActorElementEditorWorldInterface::CanDuplicateElement

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 21 · prototype

```
bool UActorElementEditorWorldInterface::CanDuplicateElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126583)

<a id="sym-1139030"></a>

## UActorElementEditorWorldInterface::DuplicateElements

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 22 · prototype

```
void UActorElementEditorWorldInterface::DuplicateElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126584)

<a id="sym-1139031"></a>

## UActorElementEditorWorldInterface::CanCopyElement

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 23 · prototype

```
bool UActorElementEditorWorldInterface::CanCopyElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126585)

<a id="sym-1139032"></a>

## UActorElementEditorWorldInterface::CopyElements

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 24 · prototype

```
void UActorElementEditorWorldInterface::CopyElements(TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126586)

<a id="sym-1139033"></a>

## UActorElementEditorWorldInterface::GetPasteImporter

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 25 · prototype

```
TSharedPtr<FWorldElementPasteImporter> UActorElementEditorWorldInterface::GetPasteImporter()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126587)

<a id="sym-1139034"></a>

## UActorElementEditorWorldInterface::IsElementInConvexVolume

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 26 · prototype

```
bool UActorElementEditorWorldInterface::IsElementInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,bool bMustEncompassEntireElement=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126588)

<a id="sym-1139035"></a>

## UActorElementEditorWorldInterface::IsElementInBox

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 27 · prototype

```
bool UActorElementEditorWorldInterface::IsElementInBox(const FTypedElementHandle & Handle,const FBox & InBox,bool bMustEncompassEntireElement=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126589)

<a id="sym-1139036"></a>

## UActorElementEditorWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Editor/UnrealEd/Public/Elements/Actor/ActorElementEditorWorldInterface.h, строка 28 · prototype

```
TArray<FTypedElementHandle> UActorElementEditorWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & InElementHandle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126590)

<a id="sym-1139037"></a>

## UComponentElementDetailsInterface::IsTopLevelElement

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementDetailsInterface.h, строка 21 · function

```
bool UComponentElementDetailsInterface::IsTopLevelElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-1139038"></a>

## UComponentElementDetailsInterface::GetDetailsObject

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementDetailsInterface.h, строка 22 · prototype

```
TUniquePtr<ITypedElementDetailsObject> UComponentElementDetailsInterface::GetDetailsObject(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126593)

<a id="sym-1139039"></a>

## UComponentElementsExporterT3D::UComponentElementsExporterT3D

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorCopyAndPaste.h, строка 30 · prototype

```
UComponentElementsExporterT3D::UComponentElementsExporterT3D(const FObjectInitializer & ObjectInitializer=FObjectInitializer ())
```

[Разбор связанной реализации](symbols-1127.md#sym-1126598)

<a id="sym-1139040"></a>

## UComponentElementsExporterT3D::ExportText

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorCopyAndPaste.h, строка 33 · prototype

```
bool UComponentElementsExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Out,FFeedbackContext * Warn,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126599)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-1139041"></a>

## FComponentElementEditorPasteImporter::Import

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorCopyAndPaste.h, строка 40 · prototype

```
void FComponentElementEditorPasteImporter::Import(FContext & Context)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126600)

<a id="sym-1139042"></a>

## FComponentElementEditorPasteImporter::GetImportedElements

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorCopyAndPaste.h, строка 42 · prototype

```
TArray<FTypedElementHandle> FComponentElementEditorPasteImporter::GetImportedElements()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126601)

<a id="sym-1139043"></a>

## UComponentElementEditorSelectionInterface::IsElementSelected

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorSelectionInterface.h, строка 25 · prototype

```
bool UComponentElementEditorSelectionInterface::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126606)

<a id="sym-1139044"></a>

## UComponentElementEditorSelectionInterface::SelectElement

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorSelectionInterface.h, строка 26 · prototype

```
bool UComponentElementEditorSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126607)

<a id="sym-1139045"></a>

## UComponentElementEditorSelectionInterface::DeselectElement

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorSelectionInterface.h, строка 27 · prototype

```
bool UComponentElementEditorSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126608)

<a id="sym-1139046"></a>

## UComponentElementEditorSelectionInterface::ShouldPreventTransactions

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorSelectionInterface.h, строка 28 · prototype

```
bool UComponentElementEditorSelectionInterface::ShouldPreventTransactions(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126609)

<a id="sym-1139047"></a>

## UComponentElementEditorSelectionInterface::CreateTransactedElementImpl

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorSelectionInterface.h, строка 29 · prototype

```
TUniquePtr<ITypedElementTransactedElement> UComponentElementEditorSelectionInterface::CreateTransactedElementImpl()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126610)

<a id="sym-1139048"></a>

## UComponentElementEditorSelectionInterface::IsComponentSelected

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorSelectionInterface.h, строка 31 · prototype

```
bool UComponentElementEditorSelectionInterface::IsComponentSelected(const UActorComponent * InComponent,FTypedElementListConstRef InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126611)

<a id="sym-1139049"></a>

## FComponentElementEditorViewportInteractionCustomization::GetGizmoPivotLocation

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorViewportInteractionCustomization.h, строка 14 · prototype

```
bool FComponentElementEditorViewportInteractionCustomization::GetGizmoPivotLocation(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode,FVector & OutPivotLocation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126612)

<a id="sym-1139050"></a>

## FComponentElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorViewportInteractionCustomization.h, строка 15 · prototype

```
void FComponentElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode,const EAxisList::Type InDragAxis,const FInputDeviceState & InInputState,const FTransform & InDeltaTransform,const FVector & InPivotLocation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126613)

<a id="sym-1139051"></a>

## FComponentElementEditorViewportInteractionCustomization::GetFocusBounds

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorViewportInteractionCustomization.h, строка 16 · prototype

```
bool FComponentElementEditorViewportInteractionCustomization::GetFocusBounds(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,FBoxSphereBounds & OutBounds)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126615)

<a id="sym-1139052"></a>

## FComponentElementEditorViewportInteractionCustomization::GetScaleForGizmo

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorViewportInteractionCustomization.h, строка 17 · prototype

```
bool FComponentElementEditorViewportInteractionCustomization::GetScaleForGizmo(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,FVector & OutScale)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126616)

<a id="sym-1139053"></a>

## FComponentElementEditorViewportInteractionCustomization::ApplyDeltaToComponent

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorViewportInteractionCustomization.h, строка 19 · prototype

```
void FComponentElementEditorViewportInteractionCustomization::ApplyDeltaToComponent(USceneComponent * InComponent,const bool InIsDelta,const FVector * InDeltaTranslationPtr,const FRotator * InDeltaRotationPtr,const FVector * InDeltaScalePtr,const FVector & InPivotLocation,const FInputDeviceState & InInputState)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126617)

<a id="sym-1139054"></a>

## UComponentElementEditorWorldInterface::NotifyMovementStarted

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 14 · prototype

```
void UComponentElementEditorWorldInterface::NotifyMovementStarted(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126618)

<a id="sym-1139055"></a>

## UComponentElementEditorWorldInterface::NotifyMovementOngoing

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 15 · prototype

```
void UComponentElementEditorWorldInterface::NotifyMovementOngoing(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126619)

<a id="sym-1139056"></a>

## UComponentElementEditorWorldInterface::NotifyMovementEnded

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 16 · prototype

```
void UComponentElementEditorWorldInterface::NotifyMovementEnded(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126620)

<a id="sym-1139057"></a>

## UComponentElementEditorWorldInterface::CanDeleteElement

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 17 · prototype

```
bool UComponentElementEditorWorldInterface::CanDeleteElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126621)

<a id="sym-1139058"></a>

## UComponentElementEditorWorldInterface::DeleteElements

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 18 · prototype

```
bool UComponentElementEditorWorldInterface::DeleteElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126622)

<a id="sym-1139059"></a>

## UComponentElementEditorWorldInterface::CanDuplicateElement

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 19 · prototype

```
bool UComponentElementEditorWorldInterface::CanDuplicateElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126623)

<a id="sym-1139060"></a>

## UComponentElementEditorWorldInterface::DuplicateElements

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 20 · prototype

```
void UComponentElementEditorWorldInterface::DuplicateElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126624)

<a id="sym-1139061"></a>

## UComponentElementEditorWorldInterface::CanCopyElement

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 21 · prototype

```
bool UComponentElementEditorWorldInterface::CanCopyElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126625)

<a id="sym-1139062"></a>

## UComponentElementEditorWorldInterface::CopyElements

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 22 · prototype

```
void UComponentElementEditorWorldInterface::CopyElements(TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126626)

<a id="sym-1139063"></a>

## UComponentElementEditorWorldInterface::GetPasteImporter

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 23 · prototype

```
TSharedPtr<FWorldElementPasteImporter> UComponentElementEditorWorldInterface::GetPasteImporter()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126627)

<a id="sym-1139064"></a>

## UComponentElementEditorWorldInterface::IsElementInConvexVolume

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 24 · prototype

```
bool UComponentElementEditorWorldInterface::IsElementInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,bool bMustEncompassEntireElement=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126628)

<a id="sym-1139065"></a>

## UComponentElementEditorWorldInterface::IsElementInBox

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 25 · prototype

```
bool UComponentElementEditorWorldInterface::IsElementInBox(const FTypedElementHandle & Handle,const FBox & InBox,bool bMustEncompassEntireElement=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126629)

<a id="sym-1139066"></a>

## UComponentElementEditorWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Editor/UnrealEd/Public/Elements/Component/ComponentElementEditorWorldInterface.h, строка 26 · prototype

```
TArray<FTypedElementHandle> UComponentElementEditorWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & InElementHandle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126630)

<a id="sym-1139067"></a>

## RegisterEditorElements

Source/Editor/UnrealEd/Public/Elements/Framework/EditorElements.h, строка 9 · prototype

```
void RegisterEditorElements()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126635)

<a id="sym-1139068"></a>

## UObjectElementDetailsInterface::GetDetailsObject

Source/Editor/UnrealEd/Public/Elements/Object/ObjectElementDetailsInterface.h, строка 21 · prototype

```
TUniquePtr<ITypedElementDetailsObject> UObjectElementDetailsInterface::GetDetailsObject(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126639)

<a id="sym-1139069"></a>

## UObjectElementEditorSelectionInterface::ShouldPreventTransactions

Source/Editor/UnrealEd/Public/Elements/Object/ObjectElementEditorSelectionInterface.h, строка 22 · prototype

```
bool UObjectElementEditorSelectionInterface::ShouldPreventTransactions(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126644)

<a id="sym-1139070"></a>

## UObjectElementEditorSelectionInterface::CreateTransactedElementImpl

Source/Editor/UnrealEd/Public/Elements/Object/ObjectElementEditorSelectionInterface.h, строка 23 · prototype

```
TUniquePtr<ITypedElementTransactedElement> UObjectElementEditorSelectionInterface::CreateTransactedElementImpl()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126645)

<a id="sym-1139071"></a>

## UObjectElementEditorSelectionInterface::ShouldObjectPreventTransactions

Source/Editor/UnrealEd/Public/Elements/Object/ObjectElementEditorSelectionInterface.h, строка 25 · prototype

```
bool UObjectElementEditorSelectionInterface::ShouldObjectPreventTransactions(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126646)

<a id="sym-1139072"></a>

## USMInstanceElementDetailsInterface::GetDetailsObject

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementDetailsInterface.h, строка 14 · prototype

```
TUniquePtr<ITypedElementDetailsObject> USMInstanceElementDetailsInterface::GetDetailsObject(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126651)

<a id="sym-1139073"></a>

## USMInstanceElementEditorSelectionInterface::IsElementSelected

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.h, строка 14 · prototype

```
bool USMInstanceElementEditorSelectionInterface::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126675)

<a id="sym-1139074"></a>

## USMInstanceElementEditorSelectionInterface::SelectElement

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.h, строка 15 · prototype

```
bool USMInstanceElementEditorSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126677)

<a id="sym-1139075"></a>

## USMInstanceElementEditorSelectionInterface::DeselectElement

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.h, строка 16 · prototype

```
bool USMInstanceElementEditorSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126679)

<a id="sym-1139076"></a>

## USMInstanceElementEditorSelectionInterface::ShouldPreventTransactions

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.h, строка 17 · prototype

```
bool USMInstanceElementEditorSelectionInterface::ShouldPreventTransactions(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126681)

<a id="sym-1139077"></a>

## USMInstanceElementEditorSelectionInterface::CreateTransactedElementImpl

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.h, строка 18 · prototype

```
TUniquePtr<ITypedElementTransactedElement> USMInstanceElementEditorSelectionInterface::CreateTransactedElementImpl()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126682)

<a id="sym-1139078"></a>

## USMInstanceElementEditorWorldInterface::CanDeleteElement

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 14 · prototype

```
bool USMInstanceElementEditorWorldInterface::CanDeleteElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126683)

<a id="sym-1139079"></a>

## USMInstanceElementEditorWorldInterface::DeleteElement

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 15 · prototype

```
bool USMInstanceElementEditorWorldInterface::DeleteElement(const FTypedElementHandle & InElementHandle,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126684)

<a id="sym-1139080"></a>

## USMInstanceElementEditorWorldInterface::DeleteElements

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 16 · prototype

```
bool USMInstanceElementEditorWorldInterface::DeleteElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126685)

<a id="sym-1139081"></a>

## USMInstanceElementEditorWorldInterface::CanDuplicateElement

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 17 · prototype

```
bool USMInstanceElementEditorWorldInterface::CanDuplicateElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126686)

<a id="sym-1139082"></a>

## USMInstanceElementEditorWorldInterface::DuplicateElement

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 18 · prototype

```
FTypedElementHandle USMInstanceElementEditorWorldInterface::DuplicateElement(const FTypedElementHandle & InElementHandle,UWorld * InWorld,const FVector & InLocationOffset)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126687)

<a id="sym-1139083"></a>

## USMInstanceElementEditorWorldInterface::DuplicateElements

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 19 · prototype

```
void USMInstanceElementEditorWorldInterface::DuplicateElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126688)

<a id="sym-1139084"></a>

## USMInstanceElementEditorWorldInterface::CanPromoteElement

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 20 · prototype

```
bool USMInstanceElementEditorWorldInterface::CanPromoteElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126689)

<a id="sym-1139085"></a>

## USMInstanceElementEditorWorldInterface::PromoteElement

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 21 · prototype

```
FTypedElementHandle USMInstanceElementEditorWorldInterface::PromoteElement(const FTypedElementHandle & InElementHandle,UWorld * OverrideWorld)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126690)

<a id="sym-1139086"></a>

## USMInstanceElementEditorWorldInterface::IsElementInConvexVolume

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 22 · prototype

```
bool USMInstanceElementEditorWorldInterface::IsElementInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,bool bMustEncompassEntireElement=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126691)

<a id="sym-1139087"></a>

## USMInstanceElementEditorWorldInterface::IsElementInBox

Source/Editor/UnrealEd/Public/Elements/SMInstance/SMInstanceElementEditorWorldInterface.h, строка 23 · prototype

```
bool USMInstanceElementEditorWorldInterface::IsElementInBox(const FTypedElementHandle & Handle,const FBox & InBox,bool bMustEncompassEntireElement=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126692)

<a id="sym-1139088"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/Factories.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditorFactories,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1139089"></a>

## FCustomizableTextObjectFactory::FCustomizableTextObjectFactory

Source/Editor/UnrealEd/Public/Factories.h, строка 31 · prototype

```
FCustomizableTextObjectFactory::FCustomizableTextObjectFactory(FFeedbackContext * InWarningContext)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127088)

Комментарий исходника

```
Constructor for the factory; takes a context for emitting warnings such as GWarn
```

<a id="sym-1139090"></a>

## FCustomizableTextObjectFactory::~FCustomizableTextObjectFactory

Source/Editor/UnrealEd/Public/Factories.h, строка 32 · prototype

```
FCustomizableTextObjectFactory::~FCustomizableTextObjectFactory()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139091"></a>

## FCustomizableTextObjectFactory::ProcessBuffer

Source/Editor/UnrealEd/Public/Factories.h, строка 41 · prototype

```
void FCustomizableTextObjectFactory::ProcessBuffer(UObject * InParent,EObjectFlags Flags,const FString & TextBuffer)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127089)

Комментарий исходника

```
Parse a text buffer and factories objects from it, subject to the restrictions imposed by CanCreateClass()

@param	InParent	Usually the parent sequence, but might be a package for example. Used as outer for created SequenceObjects.
@param	Flags		Flags used when creating AnimObjects
@param	TextBuffer	Text buffer with descriptions of nodes
```

<a id="sym-1139092"></a>

## FCustomizableTextObjectFactory::ProcessBuffer

Source/Editor/UnrealEd/Public/Factories.h, строка 43 · prototype

```
void FCustomizableTextObjectFactory::ProcessBuffer(UObject * InParent,EObjectFlags Flags,const TCHAR * TextBuffer)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127090)

<a id="sym-1139093"></a>

## FCustomizableTextObjectFactory::CanCreateObjectsFromText

Source/Editor/UnrealEd/Public/Factories.h, строка 48 · prototype

```
bool FCustomizableTextObjectFactory::CanCreateObjectsFromText(const FString & TextBuffer) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127091)

Комментарий исходника

```
Determine if it is possible to create objects from the specified TextBuffer
```

<a id="sym-1139094"></a>

## FCustomizableTextObjectFactory::CanCreateClass

Source/Editor/UnrealEd/Public/Factories.h, строка 52 · prototype

```
bool FCustomizableTextObjectFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127092)

Комментарий исходника

```
Return true if the an object of type ObjectClass is allowed to be created; If false is returned, the object and subobjects will be ignored.
```

<a id="sym-1139095"></a>

## FCustomizableTextObjectFactory::CanCreateObject

Source/Editor/UnrealEd/Public/Factories.h, строка 55 · prototype

```
bool FCustomizableTextObjectFactory::CanCreateObject(UObject * InParent,UClass * ObjectClass,const FName & InDesiredName) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127093)

Комментарий исходника

```
Return true if the an object of type ObjectClass is allowed to be created with a given name under the provided parent; If false is returned, the object and subobjects will be ignored.
```

<a id="sym-1139096"></a>

## FCustomizableTextObjectFactory::ProcessConstructedObject

Source/Editor/UnrealEd/Public/Factories.h, строка 58 · prototype

```
void FCustomizableTextObjectFactory::ProcessConstructedObject(UObject * CreatedObject)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127094)

Комментарий исходника

```
This is called on each created object after the property text is imported
```

<a id="sym-1139097"></a>

## FCustomizableTextObjectFactory::PostProcessConstructedObjects

Source/Editor/UnrealEd/Public/Factories.h, строка 61 · function

```
void FCustomizableTextObjectFactory::PostProcessConstructedObjects()
```

Границы Ctags · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1139098"></a>

## FCustomizableTextObjectFactory::UpdateObjectName

Source/Editor/UnrealEd/Public/Factories.h, строка 64 · function

```
void FCustomizableTextObjectFactory::UpdateObjectName(UClass * ObjectClass,UObject * InParent,FName & InOutObjName)
```

Границы Ctags · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1139099"></a>

## FCustomizableTextObjectFactory::ClearObjectNameUsage

Source/Editor/UnrealEd/Public/Factories.h, строка 67 · prototype

```
void FCustomizableTextObjectFactory::ClearObjectNameUsage(UObject * InParent,FName InName)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127087)

Комментарий исходника

```
Util to ensure that InName is a valid name for a new object within InParent. Will rename any existing object within InParent if it is called InName.
```

<a id="sym-1139100"></a>

## FCustomizableTextObjectFactory::ProcessUnidentifiedLine

Source/Editor/UnrealEd/Public/Factories.h, строка 70 · function

```
void FCustomizableTextObjectFactory::ProcessUnidentifiedLine(const FString & StrLine)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1139101"></a>

## FCustomizableTextObjectFactory::GetParentForNewObject

Source/Editor/UnrealEd/Public/Factories.h, строка 73 · function

```
UObject * FCustomizableTextObjectFactory::GetParentForNewObject(const UClass * ObjClass)
```

AST · строки 73–73

```
73 Возвращает NULL
```

<a id="sym-1139102"></a>

## FMorphTargetBinaryImport::FMorphTargetBinaryImport

Source/Editor/UnrealEd/Public/Factories.h, строка 114 · prototype

```
FMorphTargetBinaryImport::FMorphTargetBinaryImport(USkeletalMesh * InSrcMesh,int32 LODIndex=0,FFeedbackContext * InWarn=GWarn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127223)

<a id="sym-1139103"></a>

## FMorphTargetBinaryImport::FMorphTargetBinaryImport

Source/Editor/UnrealEd/Public/Factories.h, строка 115 · prototype

```
FMorphTargetBinaryImport::FMorphTargetBinaryImport(UStaticMesh * InSrcMesh,int32 LODIndex=0,FFeedbackContext * InWarn=GWarn)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127224)

<a id="sym-1139104"></a>

## FMorphTargetBinaryImport::~FMorphTargetBinaryImport

Source/Editor/UnrealEd/Public/Factories.h, строка 116 · prototype

```
FMorphTargetBinaryImport::~FMorphTargetBinaryImport()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139105"></a>

## FMorphTargetBinaryImport::CreateSkeletalMesh

Source/Editor/UnrealEd/Public/Factories.h, строка 118 · prototype

```
USkeletalMesh * FMorphTargetBinaryImport::CreateSkeletalMesh(const TCHAR * SrcFilename,EMorphImportError * Error)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139106"></a>

## FbxAnimUtils::ExportAnimFbx

Source/Editor/UnrealEd/Public/FbxAnimUtils.h, строка 22 · prototype

```
void FbxAnimUtils::ExportAnimFbx(const FString & ExportFilename,UAnimSequence * AnimSequence,USkeletalMesh * Mesh,bool BatchMode,bool & OutExportAll,bool & OutCancelExport)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128399)

Комментарий исходника

```
Function to export fbx animation
```

<a id="sym-1139107"></a>

## FbxAnimUtils::ImportCurveTableFromNode

Source/Editor/UnrealEd/Public/FbxAnimUtils.h, строка 31 · prototype

```
bool FbxAnimUtils::ImportCurveTableFromNode(const FString & InFbxFilename,const FString & InCurveNodeName,UCurveTable * InOutCurveTable,float & OutPreRoll)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128404)

Комментарий исходника

```
Import curves from a named node into the supplied curve table.
@param	InFbxFilename	The FBX file to import from
@param	InCurveNodeName	The name of the node in the FBX scene that contains our curves
@param	InOutCurveTable	The curve table to fill with curves
@return true if the import was successful
```

<a id="sym-1139108"></a>

## FbxAnimUtils::IsSupportedCurveDataType

Source/Editor/UnrealEd/Public/FbxAnimUtils.h, строка 34 · prototype

```
bool FbxAnimUtils::IsSupportedCurveDataType(int32 InDataType)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128402)

Комментарий исходника

```
Helper function used to determine whether we can import a particular curve type. Note InDataType is EFbxType
```

<a id="sym-1139109"></a>

## FbxAnimUtils::ShouldImportCurve

Source/Editor/UnrealEd/Public/FbxAnimUtils.h, строка 41 · prototype

```
bool FbxAnimUtils::ShouldImportCurve(fbxsdk::FbxAnimCurve * Curve,bool bDoNotImportWithZeroValues)
```

Комментарий исходника

```
Helper function used to check whether we should import the specified curve.
@param	Curve							The curve to check
@param	bDoNotImportWithZeroValues		Whether to skip zero-valued curves
```

<a id="sym-1139110"></a>

## FbxAnimUtils::ExtractAttributeCurves

Source/Editor/UnrealEd/Public/FbxAnimUtils.h, строка 49 · prototype

```
void FbxAnimUtils::ExtractAttributeCurves(fbxsdk::FbxNode * InNode,bool bInDoNotImportCurveWithZero,TFunctionRef<void (fbxsdk::FbxAnimCurve *,const FString &)> ImportFunction)
```

Комментарий исходника

```
Helper function that extracts custom attribute curves from a specified Fbx node, omiting attributes directly applied to the bones.
@param	InNode							The node to extract curves from
@param	bInDoNotImportCurveWithZero		Whether to skip zero-valued curves
@param	ImportFunction					Function called to perform operations on the extracted curve(s)
```

<a id="sym-1139111"></a>

## FbxAnimUtils::ExtractNodeAttributes

Source/Editor/UnrealEd/Public/FbxAnimUtils.h, строка 57 · prototype

```
void FbxAnimUtils::ExtractNodeAttributes(fbxsdk::FbxNode * InNode,bool bInDoNotImportCurveWithZero,bool bImportAllCustomAttributes,TFunctionRef<void (fbxsdk::FbxProperty &,fbxsdk::FbxAnimCurve *,const FString &)> ImportFunction)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128409)

Комментарий исходника

```
Helper function that extracts custom attribute from a specified Fbx node, selecting only attributes applied to the bones.
@param	InNode							The node to extract custom attribute from
@param	bInDoNotImportCurveWithZero		Whether to skip zero-valued curves
@param	ImportFunction					Function called to perform operations on the extracted curve(s)
```

<a id="sym-1139112"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 99 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFbx,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1139113"></a>

## UnFbx::FBXImportOptions::ShouldImportNormals

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 216 · function

```
bool UnFbx::FBXImportOptions::ShouldImportNormals() const
```

AST · строки 216–219

```
218 Возвращает NormalImportMethod == FBXNIM_ImportNormals || NormalImportMethod == FBXNIM_ImportNormalsAndTangents
```

<a id="sym-1139114"></a>

## UnFbx::FBXImportOptions::ShouldImportTangents

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 221 · function

```
bool UnFbx::FBXImportOptions::ShouldImportTangents() const
```

Результат определяет оператор == для левого операнда NormalImportMethod и правого операнда FBXNIM_ImportNormalsAndTangents.

AST · строки 221–224

```
223 Возвращает NormalImportMethod == FBXNIM_ImportNormalsAndTangents
```

<a id="sym-1139115"></a>

## UnFbx::FBXImportOptions::ResetForReimportAnimation

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 226 · function

```
void UnFbx::FBXImportOptions::ResetForReimportAnimation()
```

AST · строки 226–230

```
228 Записывает в bImportMorph значение true
229 Записывает в AnimationLengthImportType значение FBXALIT_ExportedTime
```

<a id="sym-1139116"></a>

## UnFbx::FBXImportOptions::ResetOptions

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 232 · function

```
void UnFbx::FBXImportOptions::ResetOptions(FBXImportOptions * OptionsToReset)
```

AST · строки 232–236

```
234 Вызывает check(OptionsToReset != nullptr)
235 Записывает в *OptionsToReset значение FBXImportOptions()
```

<a id="sym-1139117"></a>

## UnFbx::FFbxAnimCurveHandle::FFbxAnimCurveHandle

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 258 · function

```
UnFbx::FFbxAnimCurveHandle::FFbxAnimCurveHandle()
```

AST · строки 258–268

```
260 Записывает в UniqueId значение INVALID_UNIQUE_ID
261 Вызывает Name.Empty()
262 Записывает в ChannelIndex значение 0
263 Записывает в CompositeIndex значение 0
264 Записывает в KeyNumber значение 0
265 Записывает в AnimationTimeSecond значение 0.0f
266 Записывает в AnimCurve значение nullptr
267 Записывает в CurveType значение NotTransform
```

<a id="sym-1139118"></a>

## UnFbx::FFbxAnimPropertyHandle::FFbxAnimPropertyHandle

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 289 · function

```
UnFbx::FFbxAnimPropertyHandle::FFbxAnimPropertyHandle()
```

AST · строки 289–293

```
291 Вызывает Name.Empty()
292 Записывает в DataType значение eFbxFloat
```

<a id="sym-1139119"></a>

## UnFbx::FFbxAnimPropertyHandle::FFbxAnimPropertyHandle

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 295 · function

```
UnFbx::FFbxAnimPropertyHandle::FFbxAnimPropertyHandle(const FFbxAnimPropertyHandle & PropertyHandle)
```

AST · строки 295–300

```
297 Записывает в Name значение PropertyHandle.Name
298 Записывает в DataType значение PropertyHandle.DataType
299 Записывает в CurveHandles значение PropertyHandle.CurveHandles
```

<a id="sym-1139120"></a>

## UnFbx::FFbxAnimNodeHandle::FFbxAnimNodeHandle

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 310 · function

```
UnFbx::FFbxAnimNodeHandle::FFbxAnimNodeHandle()
```

AST · строки 310–316

```
312 Записывает в UniqueId значение INVALID_UNIQUE_ID
313 Вызывает Name.Empty()
314 Записывает в AttributeUniqueId значение INVALID_UNIQUE_ID
315 Записывает в AttributeType значение FbxNodeAttribute::eUnknown
```

<a id="sym-1139121"></a>

## UnFbx::FFbxAnimNodeHandle::FFbxAnimNodeHandle

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 318 · function

```
UnFbx::FFbxAnimNodeHandle::FFbxAnimNodeHandle(const FFbxAnimNodeHandle & NodeHandle)
```

AST · строки 318–326

```
320 Записывает в UniqueId значение NodeHandle.UniqueId
321 Записывает в Name значение NodeHandle.Name
322 Записывает в AttributeUniqueId значение NodeHandle.AttributeUniqueId
323 Записывает в AttributeType значение NodeHandle.AttributeType
324 Записывает в NodeProperties значение NodeHandle.NodeProperties
325 Записывает в AttributeProperties значение NodeHandle.AttributeProperties
```

<a id="sym-1139122"></a>

## UnFbx::FFbxCurvesAPI::FFbxCurvesAPI

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 340 · function

```
UnFbx::FFbxCurvesAPI::FFbxCurvesAPI()
```

Выполняет присваивание Scene из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в Scene значение nullptr
```

<a id="sym-1139123"></a>

## UnFbx::FFbxCurvesAPI::GetAllNodeNameArray

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 345 · prototype

```
void UnFbx::FFbxCurvesAPI::GetAllNodeNameArray(TArray<FString> & AllNodeNames) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127508)

Комментарий исходника

```
Name API
```

<a id="sym-1139124"></a>

## UnFbx::FFbxCurvesAPI::GetAnimatedNodeNameArray

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 346 · prototype

```
void UnFbx::FFbxCurvesAPI::GetAnimatedNodeNameArray(TArray<FString> & AnimatedNodeNames) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127509)

<a id="sym-1139125"></a>

## UnFbx::FFbxCurvesAPI::GetNodeAnimatedPropertyNameArray

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 347 · prototype

```
void UnFbx::FFbxCurvesAPI::GetNodeAnimatedPropertyNameArray(const FString & NodeName,TArray<FString> & AnimatedPropertyNames) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127510)

<a id="sym-1139126"></a>

## UnFbx::FFbxCurvesAPI::GetCustomStringPropertyArray

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 348 · prototype

```
void UnFbx::FFbxCurvesAPI::GetCustomStringPropertyArray(const FString & NodeName,TArray<TPair<FString,FString>> & CustomPropertyPairs) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127511)

<a id="sym-1139127"></a>

## UnFbx::FFbxCurvesAPI::GetCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 351 · prototype

```
void UnFbx::FFbxCurvesAPI::GetCurveData(const FString & NodeName,const FString & PropertyName,int32 ChannelIndex,int32 CompositeIndex,FInterpCurveFloat & CurveData,bool bNegative) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127518)

<a id="sym-1139128"></a>

## UnFbx::FFbxCurvesAPI::GetCurveDataForSequencer

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 354 · prototype

```
void UnFbx::FFbxCurvesAPI::GetCurveDataForSequencer(const FString & NodeName,const FString & PropertyName,int32 ChannelIndex,int32 CompositeIndex,FRichCurve & RichCurve,bool bNegative,float Scale=1.0f) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127519)

Комментарий исходника

```
This one should be use only by the sequencer the key tangents data is transform to fit the expected data we have in the old matinee code
```

<a id="sym-1139129"></a>

## UnFbx::FFbxCurvesAPI::GetCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 356 · prototype

```
void UnFbx::FFbxCurvesAPI::GetCurveData(const FString & NodeName,const FString & PropertyName,int32 ChannelIndex,int32 CompositeIndex,FRichCurve & CurveData,bool bNegative) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127520)

<a id="sym-1139130"></a>

## UnFbx::FFbxCurvesAPI::GetBakeCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 359 · prototype

```
void UnFbx::FFbxCurvesAPI::GetBakeCurveData(const FString & NodeName,const FString & PropertyName,int32 ChannelIndex,int32 CompositeIndex,TArray<float> & CurveData,float PeriodTime,float StartTime=0.0f,float StopTime=-1.0f,bool bNegative=false,float Scale=1.0f) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127521)

<a id="sym-1139131"></a>

## UnFbx::FFbxCurvesAPI::GetAllNodePropertyCurveHandles

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 362 · prototype

```
void UnFbx::FFbxCurvesAPI::GetAllNodePropertyCurveHandles(const FString & NodeName,const FString & PropertyName,TArray<FFbxAnimCurveHandle> & PropertyCurveHandles) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127512)

Комментарий исходника

```
Handle API
```

<a id="sym-1139132"></a>

## UnFbx::FFbxCurvesAPI::GetCurveHandle

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 363 · prototype

```
void UnFbx::FFbxCurvesAPI::GetCurveHandle(const FString & NodeName,const FString & PropertyName,int32 ChannelIndex,int32 CompositeIndex,FFbxAnimCurveHandle & CurveHandle) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127513)

<a id="sym-1139133"></a>

## UnFbx::FFbxCurvesAPI::GetCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 366 · prototype

```
void UnFbx::FFbxCurvesAPI::GetCurveData(const FFbxAnimCurveHandle & CurveHandle,FInterpCurveFloat & CurveData,bool bNegative) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127514)

<a id="sym-1139134"></a>

## UnFbx::FFbxCurvesAPI::GetCurveDataForSequencer

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 369 · prototype

```
void UnFbx::FFbxCurvesAPI::GetCurveDataForSequencer(const FFbxAnimCurveHandle & CurveHandle,FRichCurve & RichCurve,bool bNegative,float Scale=1.0f) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127515)

Комментарий исходника

```
This one should be use only by the sequencer the key tangents data is transform to fit the expected data we have in the old matinee code
```

<a id="sym-1139135"></a>

## UnFbx::FFbxCurvesAPI::GetCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 371 · prototype

```
void UnFbx::FFbxCurvesAPI::GetCurveData(const FFbxAnimCurveHandle & CurveHandle,FRichCurve & CurveData,bool bNegative,float Scale=1.0f) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127516)

<a id="sym-1139136"></a>

## UnFbx::FFbxCurvesAPI::GetBakeCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 373 · prototype

```
void UnFbx::FFbxCurvesAPI::GetBakeCurveData(const FFbxAnimCurveHandle & CurveHandle,TArray<float> & CurveData,float PeriodTime,float StartTime=0.0f,float StopTime=-1.0f,bool bNegative=false,float Scale=1.0f) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127517)

<a id="sym-1139137"></a>

## UnFbx::FFbxCurvesAPI::GetConvertedNonTransformCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 375 · prototype

```
void UnFbx::FFbxCurvesAPI::GetConvertedNonTransformCurveData(const FString & NodeName,bool bUseSequencerCurve,float UniformScale,TMap<FName,FRichCurve> & OutCurves)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127525)

<a id="sym-1139138"></a>

## UnFbx::FFbxCurvesAPI::GetConvertedTransformCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 379 · prototype

```
void UnFbx::FFbxCurvesAPI::GetConvertedTransformCurveData(const FString & NodeName,FInterpCurveFloat & TranslationX,FInterpCurveFloat & TranslationY,FInterpCurveFloat & TranslationZ,FInterpCurveFloat & EulerRotationX,FInterpCurveFloat & EulerRotationY,FInterpCurveFloat & EulerRotationZ,FInterpCurveFloat & ScaleX,FInterpCurveFloat & ScaleY,FInterpCurveFloat & ScaleZ,FTransform & DefaultTransform) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127524)

Комментарий исходника

```
Conversion API
```

<a id="sym-1139139"></a>

## UnFbx::FFbxCurvesAPI::GetConvertedTransformCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 384 · prototype

```
void UnFbx::FFbxCurvesAPI::GetConvertedTransformCurveData(const FString & NodeName,FRichCurve & TranslationX,FRichCurve & TranslationY,FRichCurve & TranslationZ,FRichCurve & EulerRotationX,FRichCurve & EulerRotationY,FRichCurve & EulerRotationZ,FRichCurve & ScaleX,FRichCurve & ScaleY,FRichCurve & ScaleZ,FTransform & DefaultTransform,bool bUseSequencerCurve,float UniformScale=1.0f) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127526)

<a id="sym-1139140"></a>

## UnFbx::FFbxCurvesAPI::GetUnrealInterpMode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 394 · prototype

```
EInterpCurveMode UnFbx::FFbxCurvesAPI::GetUnrealInterpMode(FbxAnimCurveKey FbxKey) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127522)

<a id="sym-1139141"></a>

## UnFbx::FbxSceneInfo::Reset

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 452 · function

```
void UnFbx::FbxSceneInfo::Reset()
```

AST · строки 452–465

```
454 Записывает в NonSkinnedMeshNum значение 0
455 Записывает в SkinnedMeshNum значение 0
456 Записывает в TotalGeometryNum значение 0
457 Записывает в TotalMaterialNum значение 0
458 Записывает в TotalTextureNum значение 0
459 Вызывает MeshInfo.Empty()
460 Вызывает HierarchyInfo.Empty()
461 Записывает в bHasAnimation значение false
462 Записывает в bHasAnimationOnSkeletalMesh значение false
463 Записывает в FrameRate значение 0.0
464 Записывает в TotalTime значение 0.0
```

<a id="sym-1139142"></a>

## UnFbx::FFbxDataConverter::SetJointPostConversionMatrix

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 474 · function

```
void UnFbx::FFbxDataConverter::SetJointPostConversionMatrix(FbxAMatrix ConversionMatrix)
```

Выполняет присваивание JointPostConversionMatrix из ConversionMatrix. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 474–474

```
474 Записывает в JointPostConversionMatrix значение ConversionMatrix
```

<a id="sym-1139143"></a>

## UnFbx::FFbxDataConverter::GetJointPostConversionMatrix

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 475 · function

```
const FbxAMatrix & UnFbx::FFbxDataConverter::GetJointPostConversionMatrix()
```

Границы Ctags · строки 475–475

```
475 Возвращает JointPostConversionMatrix
```

<a id="sym-1139144"></a>

## UnFbx::FFbxDataConverter::SetAxisConversionMatrix

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 477 · function

```
void UnFbx::FFbxDataConverter::SetAxisConversionMatrix(FbxAMatrix ConversionMatrix)
```

AST · строки 477–477

```
477 Записывает в AxisConversionMatrix значение ConversionMatrix
477 Записывает в AxisConversionMatrixInv значение ConversionMatrix.Inverse()
```

<a id="sym-1139145"></a>

## UnFbx::FFbxDataConverter::GetAxisConversionMatrix

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 478 · function

```
const FbxAMatrix & UnFbx::FFbxDataConverter::GetAxisConversionMatrix()
```

Границы Ctags · строки 478–478

```
478 Возвращает AxisConversionMatrix
```

<a id="sym-1139146"></a>

## UnFbx::FFbxDataConverter::GetAxisConversionMatrixInv

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 479 · function

```
const FbxAMatrix & UnFbx::FFbxDataConverter::GetAxisConversionMatrixInv()
```

Границы Ctags · строки 479–479

```
479 Возвращает AxisConversionMatrixInv
```

<a id="sym-1139147"></a>

## UnFbx::FFbxDataConverter::ConvertPos

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 481 · prototype

```
FVector UnFbx::FFbxDataConverter::ConvertPos(FbxVector4 Vector)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128024)

<a id="sym-1139148"></a>

## UnFbx::FFbxDataConverter::ConvertDir

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 482 · prototype

```
FVector UnFbx::FFbxDataConverter::ConvertDir(FbxVector4 Vector)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128025)

<a id="sym-1139149"></a>

## UnFbx::FFbxDataConverter::ConvertEuler

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 483 · prototype

```
FRotator UnFbx::FFbxDataConverter::ConvertEuler(FbxDouble3 Euler)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128026)

<a id="sym-1139150"></a>

## UnFbx::FFbxDataConverter::ConvertScale

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 484 · prototype

```
FVector UnFbx::FFbxDataConverter::ConvertScale(FbxDouble3 Vector)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128027)

<a id="sym-1139151"></a>

## UnFbx::FFbxDataConverter::ConvertScale

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 485 · prototype

```
FVector UnFbx::FFbxDataConverter::ConvertScale(FbxVector4 Vector)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128028)

<a id="sym-1139152"></a>

## UnFbx::FFbxDataConverter::ConvertRotation

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 486 · prototype

```
FRotator UnFbx::FFbxDataConverter::ConvertRotation(FbxQuaternion Quaternion)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128029)

<a id="sym-1139153"></a>

## UnFbx::FFbxDataConverter::ConvertRotationToFVect

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 487 · prototype

```
FVector UnFbx::FFbxDataConverter::ConvertRotationToFVect(FbxQuaternion Quaternion,bool bInvertRot)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128030)

<a id="sym-1139154"></a>

## UnFbx::FFbxDataConverter::ConvertRotToQuat

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 488 · prototype

```
FQuat UnFbx::FFbxDataConverter::ConvertRotToQuat(FbxQuaternion Quaternion)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128031)

<a id="sym-1139155"></a>

## UnFbx::FFbxDataConverter::ConvertDist

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 489 · prototype

```
float UnFbx::FFbxDataConverter::ConvertDist(FbxDouble Distance)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128032)

<a id="sym-1139156"></a>

## UnFbx::FFbxDataConverter::ConvertPropertyValue

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 490 · prototype

```
bool UnFbx::FFbxDataConverter::ConvertPropertyValue(FbxProperty & FbxProperty,FProperty & UnrealProperty,union UPropertyValue & OutUnrealPropertyValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1139157"></a>

## UnFbx::FFbxDataConverter::ConvertTransform

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 491 · prototype

```
FTransform UnFbx::FFbxDataConverter::ConvertTransform(FbxAMatrix Matrix)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128033)

<a id="sym-1139158"></a>

## UnFbx::FFbxDataConverter::ConvertMatrix

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 492 · prototype

```
FMatrix UnFbx::FFbxDataConverter::ConvertMatrix(const FbxAMatrix & Matrix)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128034)

<a id="sym-1139159"></a>

## UnFbx::FFbxDataConverter::ConvertMatrix

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 493 · prototype

```
FbxAMatrix UnFbx::FFbxDataConverter::ConvertMatrix(const FMatrix & Matrix)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128035)

<a id="sym-1139160"></a>

## UnFbx::FFbxDataConverter::ConvertColor

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 498 · prototype

```
FColor UnFbx::FFbxDataConverter::ConvertColor(FbxDouble3 Color)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128036)

Комментарий исходника

```
Convert fbx linear space color to sRGB FColor
```

<a id="sym-1139161"></a>

## UnFbx::FFbxDataConverter::ConvertToFbxPos

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 500 · prototype

```
FbxVector4 UnFbx::FFbxDataConverter::ConvertToFbxPos(FVector Vector)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128037)

<a id="sym-1139162"></a>

## UnFbx::FFbxDataConverter::ConvertToFbxRot

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 501 · prototype

```
FbxVector4 UnFbx::FFbxDataConverter::ConvertToFbxRot(FVector Vector)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128038)

<a id="sym-1139163"></a>

## UnFbx::FFbxDataConverter::ConvertToFbxScale

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 502 · prototype

```
FbxVector4 UnFbx::FFbxDataConverter::ConvertToFbxScale(FVector Vector)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128039)

<a id="sym-1139164"></a>

## UnFbx::FFbxDataConverter::ConvertToFbxColor

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 507 · prototype

```
FbxDouble3 UnFbx::FFbxDataConverter::ConvertToFbxColor(FColor Color)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128040)

Комментарий исходника

```
Convert sRGB FColor to fbx linear space color
```

<a id="sym-1139165"></a>

## UnFbx::FFbxDataConverter::ConvertToFbxString

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 508 · prototype

```
FbxString UnFbx::FFbxDataConverter::ConvertToFbxString(FName Name)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128041)

<a id="sym-1139166"></a>

## UnFbx::FFbxDataConverter::ConvertToFbxString

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 509 · prototype

```
FbxString UnFbx::FFbxDataConverter::ConvertToFbxString(const FString & String)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128042)

<a id="sym-1139167"></a>

## UnFbx::FFbxDataConverter::GetCameraRotation

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 512 · function

```
FRotator UnFbx::FFbxDataConverter::GetCameraRotation()
```

Возвращает результат FRotator с аргументами 0.f, 0.f, -90.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–512

```
512 Возвращает FRotator(0.f, 0.f, -90.f)
```

<a id="sym-1139168"></a>

## UnFbx::FFbxDataConverter::GetLightRotation

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 515 · function

```
FRotator UnFbx::FFbxDataConverter::GetLightRotation()
```

Возвращает результат FRotator с аргументами 0.f, 90.f, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–515

```
515 Возвращает FRotator(0.f, 90.f, 0.f)
```

<a id="sym-1139169"></a>

## UnFbx::GetImportOptions

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 523 · prototype

```
FBXImportOptions * UnFbx::GetImportOptions(class FFbxImporter * FbxImporter,UFbxImportUI * ImportUI,bool bShowOptionDialog,bool bIsAutomated,const FString & FullPath,bool & OutOperationCanceled,bool & OutImportAll,bool bIsObjFormat,const FString & InFilename,bool bForceImportType=false,EFBXImportType ImportType=FBXIT_StaticMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1139170"></a>

## UnFbx::ApplyImportUIToImportOptions

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 524 · prototype

```
void UnFbx::ApplyImportUIToImportOptions(UFbxImportUI * ImportUI,FBXImportOptions & InOutImportOptions)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127698)

<a id="sym-1139171"></a>

## UnFbx::FImportedMaterialData::AddImportedMaterial

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 529 · prototype

```
void UnFbx::FImportedMaterialData::AddImportedMaterial(const FbxSurfaceMaterial & FbxMaterial,UMaterialInterface & UnrealMaterial)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127700)

<a id="sym-1139172"></a>

## UnFbx::FImportedMaterialData::IsAlreadyImported

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 530 · prototype

```
bool UnFbx::FImportedMaterialData::IsAlreadyImported(const FbxSurfaceMaterial & FbxMaterial,FName ImportedMaterialName) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127701)

<a id="sym-1139173"></a>

## UnFbx::FImportedMaterialData::GetUnrealMaterial

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 531 · prototype

```
UMaterialInterface * UnFbx::FImportedMaterialData::GetUnrealMaterial(const FbxSurfaceMaterial & FbxMaterial) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127702)

<a id="sym-1139174"></a>

## UnFbx::FImportedMaterialData::Clear

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 532 · prototype

```
void UnFbx::FImportedMaterialData::Clear()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127703)

<a id="sym-1139175"></a>

## UnFbx::FFbxHelper::NameCompareWeight

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 551 · function

```
float UnFbx::FFbxHelper::NameCompareWeight(const FString & A,const FString & B)
```

AST · строки 551–591

```
553 Объявляет — FString Longer = A;
554 Объявляет — FString Shorter = B;
555 Если (A.Len() < B.Len())
557   Записывает в Longer значение B
558   Записывает в Shorter значение A
561 Если (Longer.Compare(Shorter, ESearchCase::CaseSensitive) == 0)
563   Возвращает 1.0f
565 Если (Longer.Compare(Shorter, ESearchCase::IgnoreCase) == 0)
567   Возвращает 0.98f
575 Если (Longer.Contains(Shorter, ESearchCase::CaseSensitive))
577   Возвращает 0.98f - 0.25f*(1.0f - ((float)(Shorter.Len()) / (float)(Longer.Len())))
579 Если (Longer.Contains(Shorter, ESearchCase::IgnoreCase))
581   Возвращает 0.96f - 0.25f*(1.0f - ((float)(Shorter.Len()) / (float)(Longer.Len())))
585 Объявляет — float LongerLength = (float)Longer.Len();
586 Если (LongerLength == 0)
588   Возвращает 1.0f
590 Возвращает (LongerLength - Algo::LevenshteinDistance(Longer, Shorter)) / LongerLength
```

<a id="sym-1139176"></a>

## UnFbx::FFbxImporter::~FFbxImporter

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 600 · prototype

```
UnFbx::FFbxImporter::~FFbxImporter()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127706)

<a id="sym-1139177"></a>

## UnFbx::FFbxImporter::GetInstance

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 604 · prototype

```
FFbxImporter * UnFbx::FFbxImporter::GetInstance(bool bDoNotCreate=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127707)

Комментарий исходника

```
Returns the importer singleton. It will be created on the first request.
```

<a id="sym-1139178"></a>

## UnFbx::FFbxImporter::DeleteInstance

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 605 · prototype

```
void UnFbx::FFbxImporter::DeleteInstance()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127708)

<a id="sym-1139179"></a>

## UnFbx::FFbxImporter::ClearAllCaches

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 610 · function

```
void UnFbx::FFbxImporter::ClearAllCaches()
```

AST · строки 610–618

```
613 Вызывает MeshNamesCache.Reset()
617 Вызывает TransformSettingsToFbxApply.Reset()
```

<a id="sym-1139180"></a>

## UnFbx::FFbxImporter::CanImportClass

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 623 · prototype

```
bool UnFbx::FFbxImporter::CanImportClass(UClass * Class) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127712)

Комментарий исходника

```
The asset tool have a filter mecanism for ImportAsset, return true if the asset can be imported, false otherwise
```

<a id="sym-1139181"></a>

## UnFbx::FFbxImporter::CanCreateClass

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 628 · prototype

```
bool UnFbx::FFbxImporter::CanCreateClass(UClass * Class) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127713)

Комментарий исходника

```
The asset tool have a filter mecanism for CreateAsset, return true if the asset can be created, false otherwise
```

<a id="sym-1139182"></a>

## UnFbx::FFbxImporter::GetImportType

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 637 · prototype

```
int32 UnFbx::FFbxImporter::GetImportType(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127715)

Комментарий исходника

```
Detect if the FBX file has skeletal mesh model. If there is deformer definition, then there is skeletal mesh.
In this function, we don't need to import the scene. But the open process is time-consume if the file is large.

@param InFilename	FBX file name. 
@return int32 -1 if parse failed; 0 if geometry ; 1 if there are deformers; 2 otherwise
```

<a id="sym-1139183"></a>

## UnFbx::FFbxImporter::GetSceneInfo

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 646 · prototype

```
bool UnFbx::FFbxImporter::GetSceneInfo(FString Filename,FbxSceneInfo & SceneInfo,bool bPreventMaterialNameClash=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127716)

Комментарий исходника

```
Get detail infomation in the Fbx scene

@param Filename Fbx file name
@param SceneInfo return the scene info
@return bool true if get scene info successfully
```

<a id="sym-1139184"></a>

## UnFbx::FFbxImporter::OpenFile

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 655 · prototype

```
bool UnFbx::FFbxImporter::OpenFile(FString Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127718)

Комментарий исходника

```
Initialize Fbx file for import.

@param Filename
@param bParseStatistics
@return bool
```

<a id="sym-1139185"></a>

## UnFbx::FFbxImporter::ReadHeaderFromFile

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 660 · prototype

```
bool UnFbx::FFbxImporter::ReadHeaderFromFile(const FString & Filename,bool bPreventMaterialNameClash=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127732)

Комментарий исходника

```
Make sure the file header is read
```

<a id="sym-1139186"></a>

## UnFbx::FFbxImporter::ImportFile

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 668 · prototype

```
bool UnFbx::FFbxImporter::ImportFile(FString Filename,bool bPreventMaterialNameClash=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127730)

Комментарий исходника

```
Import Fbx file.

@param Filename
@return bool
```

<a id="sym-1139187"></a>

## UnFbx::FFbxImporter::ConvertScene

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 674 · prototype

```
void UnFbx::FFbxImporter::ConvertScene()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127731)

Комментарий исходника

```
Convert the scene from the current options.
The scene will be converted to RH -Y or RH X depending if we force a front X axis or not
```

<a id="sym-1139188"></a>

## UnFbx::FFbxImporter::ImportFromFile

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 682 · prototype

```
bool UnFbx::FFbxImporter::ImportFromFile(const FString & Filename,const FString & Type,bool bPreventMaterialNameClash=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127733)

Комментарий исходника

```
Attempt to load an FBX scene from a given filename.

@param Filename FBX file name to import.
@returns true on success.
```

<a id="sym-1139189"></a>

## UnFbx::FFbxImporter::SetScene

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 690 · prototype

```
void UnFbx::FFbxImporter::SetScene(FbxScene * InScene)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127738)

Комментарий исходника

```
Prime the importer with an already existing scene object.

@param Scene - The scene we want to load.
```

<a id="sym-1139190"></a>

## UnFbx::FFbxImporter::GetErrorMessage

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 698 · function

```
const TCHAR * UnFbx::FFbxImporter::GetErrorMessage() const
```

AST · строки 698–701

```
700 Возвращает *ErrorMessage
```

<a id="sym-1139191"></a>

## UnFbx::FFbxImporter::RetrieveObjectFromName

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 710 · prototype

```
FbxNode * UnFbx::FFbxImporter::RetrieveObjectFromName(const TCHAR * ObjectName,FbxNode * Root=NULL)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127771)

Комментарий исходника

```
Retrieve the object inside the FBX scene from the name

@param ObjectName	Fbx object name
@param Root	Root node, retrieve from it
@return FbxNode*	Fbx object node
```

<a id="sym-1139192"></a>

## UnFbx::FFbxImporter::FindLODGroupNode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 718 · prototype

```
FbxNode * UnFbx::FFbxImporter::FindLODGroupNode(FbxNode * NodeLodGroup,int32 LodIndex,FbxNode * NodeToFind=nullptr)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127757)

Комментарий исходника

```
Find the first node containing a mesh attribute for the specified LOD index.

@param NodeLodGroup	The LOD group fbx node
@param LodIndex		The index of the LOD we search the mesh node
```

<a id="sym-1139193"></a>

## UnFbx::FFbxImporter::FindAllLODGroupNode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 727 · prototype

```
void UnFbx::FFbxImporter::FindAllLODGroupNode(TArray<FbxNode * > & OutNodeInLod,FbxNode * NodeLodGroup,int32 LodIndex)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127758)

Комментарий исходника

```
Find the all the node containing a mesh attribute for the specified LOD index.

@param OutNodeInLod   All the mesh node under the lod group
@param NodeLodGroup	The LOD group fbx node
@param LodIndex		The index of the LOD we search the mesh node
```

<a id="sym-1139194"></a>

## UnFbx::FFbxImporter::RecursiveFindParentLodGroup

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 734 · prototype

```
FbxNode * UnFbx::FFbxImporter::RecursiveFindParentLodGroup(FbxNode * ParentNode)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127759)

Комментарий исходника

```
Find the first parent node containing a eLODGroup attribute.

@param ParentNode		The node where to start the search.
```

<a id="sym-1139195"></a>

## UnFbx::FFbxImporter::ImportStaticMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 747 · prototype

```
UStaticMesh * UnFbx::FFbxImporter::ImportStaticMesh(UObject * InParent,FbxNode * Node,const FName & Name,EObjectFlags Flags,UFbxStaticMeshImportData * ImportData,UStaticMesh * InStaticMesh=NULL,int LODIndex=0,const FExistingStaticMeshData * ExistMeshDataPtr=nullptr)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127992)

Комментарий исходника

```
Creates a static mesh with the given name and flags, imported from within the FBX scene.
@param InParent
@param Node	Fbx Node to import
@param Name	the Unreal Mesh name after import
@param Flags
@param InStaticMesh	if LODIndex is not 0, this is the base mesh object. otherwise is NULL
@param LODIndex	 LOD level to import to

@returns UObject*	the UStaticMesh object.
```

<a id="sym-1139196"></a>

## UnFbx::FFbxImporter::ImportStaticMeshAsSingle

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 762 · prototype

```
UStaticMesh * UnFbx::FFbxImporter::ImportStaticMeshAsSingle(UObject * InParent,TArray<FbxNode * > & MeshNodeArray,const FName InName,EObjectFlags Flags,UFbxStaticMeshImportData * TemplateImportData,UStaticMesh * InStaticMesh,int LODIndex=0,const FExistingStaticMeshData * ExistMeshDataPtr=nullptr)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128005)

Комментарий исходника

```
Creates a static mesh from all the meshes in FBX scene with the given name and flags.

@param InParent
@param MeshNodeArray	Fbx Nodes to import
@param Name	the Unreal Mesh name after import
@param Flags
@param InStaticMesh	if LODIndex is not 0, this is the base mesh object. otherwise is NULL
@param LODIndex	 LOD level to import to
@param OrderedMaterialNames  If not null, the original fbx ordered materials name will be use to reorder the section of the mesh we currently import

@returns UObject*	the UStaticMesh object.
```

<a id="sym-1139197"></a>

## UnFbx::FFbxImporter::PostImportStaticMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 769 · prototype

```
void UnFbx::FFbxImporter::PostImportStaticMesh(UStaticMesh * StaticMesh,TArray<FbxNode * > & MeshNodeArray,int32 LODIndex=0)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128007)

Комментарий исходника

```
Finish the import of the staticmesh after all LOD have been process (cannot be call before all LOD are imported). There is two main operation done by this function
1. Build the staticmesh render data
2. Reorder the material array to follow the fbx file material order
```

<a id="sym-1139198"></a>

## UnFbx::FFbxImporter::UpdateStaticMeshImportData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 771 · prototype

```
void UnFbx::FFbxImporter::UpdateStaticMeshImportData(UStaticMesh * StaticMesh,UFbxStaticMeshImportData * StaticMeshImportData)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128008)

<a id="sym-1139199"></a>

## UnFbx::FFbxImporter::UpdateSkeletalMeshImportData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 772 · prototype

```
void UnFbx::FFbxImporter::UpdateSkeletalMeshImportData(USkeletalMesh * SkeletalMesh,UFbxSkeletalMeshImportData * SkeletalMeshImportData,int32 SpecificLod,TArray<FName> * ImportMaterialOriginalNameData,TArray<FImportMeshLodSectionsData> * ImportMeshLodData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127951)

<a id="sym-1139200"></a>

## UnFbx::FFbxImporter::ImportStaticMeshGlobalSockets

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 773 · prototype

```
void UnFbx::FFbxImporter::ImportStaticMeshGlobalSockets(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128011)

<a id="sym-1139201"></a>

## UnFbx::FFbxImporter::ImportStaticMeshLocalSockets

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 774 · prototype

```
void UnFbx::FFbxImporter::ImportStaticMeshLocalSockets(UStaticMesh * StaticMesh,TArray<FbxNode * > & MeshNodeArray)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128010)

<a id="sym-1139202"></a>

## UnFbx::FFbxImporter::AddStaticMeshSourceModelGeneratedLOD

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 779 · prototype

```
void UnFbx::FFbxImporter::AddStaticMeshSourceModelGeneratedLOD(UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128002)

Комментарий исходника

```
Add a GeneratedLOD to the staticmesh at the specified LOD index
```

<a id="sym-1139203"></a>

## UnFbx::FFbxImporter::GetMeshNodesFromName

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 784 · prototype

```
FbxNode * UnFbx::FFbxImporter::GetMeshNodesFromName(const FString & ReimportMeshName,TArray<FbxNode * > & FbxMeshArray)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127743)

Комментарий исходника

```
Return the node that match the mesh name. Return nullptr in case there is no match
```

<a id="sym-1139204"></a>

## UnFbx::FFbxImporter::ReimportStaticMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 793 · prototype

```
UStaticMesh * UnFbx::FFbxImporter::ReimportStaticMesh(UStaticMesh * Mesh,UFbxStaticMeshImportData * TemplateImportData)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128003)

Комментарий исходника

```
re-import Unreal static mesh from updated Fbx file
if the Fbx mesh is in LODGroup, the LOD of mesh will be updated

@param Mesh the original Unreal static mesh object
@return UObject* the new Unreal mesh object
```

<a id="sym-1139205"></a>

## UnFbx::FFbxImporter::ReimportSceneStaticMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 802 · prototype

```
UStaticMesh * UnFbx::FFbxImporter::ReimportSceneStaticMesh(uint64 FbxNodeUniqueId,uint64 FbxMeshUniqueId,UStaticMesh * Mesh,UFbxStaticMeshImportData * TemplateImportData)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128001)

Комментарий исходника

```
re-import Unreal static mesh from updated scene Fbx file
if the Fbx mesh is in LODGroup, the LOD of mesh will be updated

@param Mesh the original Unreal static mesh object
@return UObject* the new Unreal mesh object
```

<a id="sym-1139206"></a>

## UnFbx::FFbxImporter::ReimportSkeletalMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 813 · prototype

```
USkeletalMesh * UnFbx::FFbxImporter::ReimportSkeletalMesh(USkeletalMesh * Mesh,UFbxSkeletalMeshImportData * TemplateImportData,uint64 SkeletalMeshFbxUID=0xFFFFFFFFFFFFFFFF,TArray<FbxNode * > * OutSkeletalMeshArray=nullptr)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127954)

Комментарий исходника

```
re-import Unreal skeletal mesh from updated Fbx file
If the Fbx mesh is in LODGroup, the LOD of mesh will be updated.
If the FBX mesh contains morph, the morph is updated.
Materials, textures and animation attached in the FBX mesh will not be updated.

@param Mesh the original Unreal skeletal mesh object
@return UObject* the new Unreal mesh object
```

<a id="sym-1139207"></a>

## UnFbx::FFbxImporter::FImportSkeletalMeshArgs::FImportSkeletalMeshArgs

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 834 · function

```
UnFbx::FFbxImporter::FImportSkeletalMeshArgs::FImportSkeletalMeshArgs()
```

AST · строки 834–848

```
835 Инициализирует — : InParent(nullptr) , NodeArray() , Name(NAME_None) , Flags(RF_NoFlags) , TemplateImportData(nullptr) , LodIndex(0) , FbxShapeArray(nullptr) , OutData(nullptr) , bCreateRenderData(true) , OrderedMaterialNames(nullptr) , ImportMaterialOriginalNameData(nullptr) , ImportMeshSectionsData(nullptr) , bMapMorphTargetToTimeZero(false)
848 Пустое тело функции.
```

<a id="sym-1139208"></a>

## UnFbx::FFbxImporter::ImportSkeletalMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 866 · prototype

```
USkeletalMesh * UnFbx::FFbxImporter::ImportSkeletalMesh(FImportSkeletalMeshArgs & ImportSkeletalMeshArgs)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127948)

<a id="sym-1139209"></a>

## UnFbx::FFbxImporter::ImportAnimations

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 876 · prototype

```
UAnimSequence * UnFbx::FFbxImporter::ImportAnimations(USkeleton * Skeleton,UObject * Outer,TArray<FbxNode * > & SortedLinks,const FString & Name,UFbxAnimSequenceImportData * TemplateImportData,TArray<FbxNode * > & NodeArray)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133241)

Комментарий исходника

```
Add to the animation set, the animations contained within the FBX scene, for the given skeletal mesh

@param Skeleton	Skeleton that the animation belong to
@param SortedLinks	skeleton nodes which are sorted
@param Filename	Fbx file name
@param NodeArray node array of FBX meshes
```

<a id="sym-1139210"></a>

## UnFbx::FFbxImporter::GetAnimationTimeSpan

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 881 · prototype

```
FbxTimeSpan UnFbx::FFbxImporter::GetAnimationTimeSpan(FbxNode * RootNode,FbxAnimStack * AnimStack)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133239)

Комментарий исходника

```
Get Animation Time Span - duration of the animation
```

<a id="sym-1139211"></a>

## UnFbx::FFbxImporter::GetAnimationIntervalMultiLayer

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 887 · prototype

```
void UnFbx::FFbxImporter::GetAnimationIntervalMultiLayer(FbxNode * RootNode,FbxAnimStack * AnimStack,FbxTimeSpan & AnimTimeSpan)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133240)

Комментарий исходника

```
When we get exported time we call GetanimationInterval from fbx sdk and it return the layer 0 by default
This function return the sum of all layer instead of just the layer 0.
```

<a id="sym-1139212"></a>

## UnFbx::FFbxImporter::ImportAnimation

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 901 · prototype

```
bool UnFbx::FFbxImporter::ImportAnimation(USkeleton * Skeleton,UAnimSequence * DestSeq,const FString & FileName,TArray<FbxNode * > & SortedLinks,TArray<FbxNode * > & NodeArray,FbxAnimStack * CurAnimStack,const int32 ResampleRate,const FbxTimeSpan AnimTimeSpan,const bool bReimport)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133262)

Комментарий исходника

```
Import one animation from CurAnimStack

@param Skeleton	Skeleton that the animation belong to
@param DestSeq 	Sequence it's overwriting data to
@param Filename	Fbx file name	(not whole path)
@param SortedLinks	skeleton nodes which are sorted
@param NodeArray node array of FBX meshes
@param CurAnimStack 	Animation Data
@param ResampleRate	Resample Rate for data
@param AnimTimeSpan	AnimTimeSpan
```

<a id="sym-1139213"></a>

## UnFbx::FFbxImporter::GetGlobalAnimStackSampleRate

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 907 · prototype

```
int32 UnFbx::FFbxImporter::GetGlobalAnimStackSampleRate(FbxAnimStack * CurAnimStack)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133245)

Комментарий исходника

```
Calculate the global Sample Rate for all the nodes in the FbxAnimStack pass in parameter

@param FbxAnimStack	The anim stack we want to know the best sample rate
```

<a id="sym-1139214"></a>

## UnFbx::FFbxImporter::GetMaxSampleRate

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 914 · prototype

```
int32 UnFbx::FFbxImporter::GetMaxSampleRate(TArray<FbxNode * > & SortedLinks)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133246)

Комментарий исходника

```
Calculate Max Sample Rate - separate out of the original ImportAnimations

@param SortedLinks	skeleton nodes which are sorted
@param NodeArray node array of FBX meshes
```

<a id="sym-1139215"></a>

## UnFbx::FFbxImporter::ValidateAnimStack

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 924 · prototype

```
bool UnFbx::FFbxImporter::ValidateAnimStack(TArray<FbxNode * > & SortedLinks,TArray<FbxNode * > & NodeArray,FbxAnimStack * CurAnimStack,int32 ResampleRate,bool bImportMorph,bool bSnapToClosestFrameBoundary,FbxTimeSpan & AnimTimeSpan)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133247)

Комментарий исходника

```
Validate Anim Stack - multiple check for validating animstack

@param SortedLinks	skeleton nodes which are sorted
@param NodeArray node array of FBX meshes
@param CurAnimStack 	Animation Data
@param ResampleRate	Resample Rate for data
@param AnimTimeSpan	AnimTimeSpan
```

<a id="sym-1139216"></a>

## UnFbx::FFbxImporter::ImportFbxMorphTarget

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 934 · prototype

```
void UnFbx::FFbxImporter::ImportFbxMorphTarget(TArray<FbxNode * > & SkelMeshNodeArray,USkeletalMesh * BaseSkelMesh,int32 LODIndex,FSkeletalMeshImportData & BaseSkeletalMeshImportData,const bool bSkinControlPointToTimeZero)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127968)

Комментарий исходника

```
Import Fbx Morph object for the Skeletal Mesh.
In Fbx, morph object is a property of the Fbx Node.

@param SkelMeshNodeArray - Fbx Nodes that the base Skeletal Mesh construct from
@param BaseSkelMesh - base Skeletal Mesh
@param LODIndex - LOD index
```

<a id="sym-1139217"></a>

## UnFbx::FFbxImporter::ImportSkeletalMeshLOD

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 944 · prototype

```
bool UnFbx::FFbxImporter::ImportSkeletalMeshLOD(USkeletalMesh * InSkeletalMesh,USkeletalMesh * BaseSkeletalMesh,int32 DesiredLOD,UFbxSkeletalMeshImportData * TemplateImportData=nullptr)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127965)

Комментарий исходника

```
Import LOD object for skeletal mesh

@param InSkeletalMesh - LOD mesh object
@param BaseSkeletalMesh - base mesh object
@param DesiredLOD - LOD level
@param ReregisterAssociatedComponents - if NULL, just re-registers all SkinnedMeshComponents but if you set the specific components, will only re-registers those components
```

<a id="sym-1139218"></a>

## UnFbx::FFbxImporter::ReleaseScene

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 951 · prototype

```
void UnFbx::FFbxImporter::ReleaseScene()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127711)

Комментарий исходника

```
Empties the FBX scene, releasing its memory.
Currently, we can't release KFbxSdkManager because Fbx Sdk2010.2 has a bug that FBX can only has one global sdkmanager.
From Fbx Sdk2011, we can create multiple KFbxSdkManager, then we can release it.
```

<a id="sym-1139219"></a>

## UnFbx::FFbxImporter::FillCollisionModelList

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 959 · prototype

```
bool UnFbx::FFbxImporter::FillCollisionModelList(FbxNode * Node)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128012)

Комментарий исходника

```
If the node model is a collision model, then fill it into collision model list

@param Node Fbx node
@return true if the node is a collision model
```

<a id="sym-1139220"></a>

## UnFbx::FFbxImporter::ImportCollisionModels

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 968 · prototype

```
bool UnFbx::FFbxImporter::ImportCollisionModels(UStaticMesh * StaticMesh,const FbxString & NodeName)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128013)

Комментарий исходника

```
Import collision models for one static mesh if it has collision models

@param StaticMesh - mesh object to import collision models
@param NodeName - name of Fbx node that the static mesh constructed from
@return return true if the static mesh has collision model and import successfully
```

<a id="sym-1139221"></a>

## UnFbx::FFbxImporter::MakeName

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 971 · prototype

```
FString UnFbx::FFbxImporter::MakeName(const ANSICHAR * name)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127739)

Комментарий исходника

```
help
```

<a id="sym-1139222"></a>

## UnFbx::FFbxImporter::MakeString

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 972 · prototype

```
FString UnFbx::FFbxImporter::MakeString(const ANSICHAR * Name)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127740)

<a id="sym-1139223"></a>

## UnFbx::FFbxImporter::MakeNameForMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 973 · prototype

```
FName UnFbx::FFbxImporter::MakeNameForMesh(FString InName,FbxObject * FbxObject)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127741)

<a id="sym-1139224"></a>

## UnFbx::FFbxImporter::FillFbxSkelMeshArrayInScene

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 983 · prototype

```
void UnFbx::FFbxImporter::FillFbxSkelMeshArrayInScene(FbxNode * Node,TArray<TArray<FbxNode * > * > & outSkelMeshArray,bool ExpandLOD,bool bCombineSkeletalMesh,bool bForceFindRigid=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127767)

Комментарий исходника

```
Get all Fbx skeletal mesh objects in the scene. these meshes are grouped by skeleton they bind to

@param Node Root node to find skeletal meshes
@param outSkelMeshArray return Fbx meshes they are grouped by skeleton
```

<a id="sym-1139225"></a>

## UnFbx::FFbxImporter::FindFBXMeshesByBone

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 994 · prototype

```
FbxNode * UnFbx::FFbxImporter::FindFBXMeshesByBone(const FName & RootBoneName,bool bExpandLOD,TArray<FbxNode * > & OutFBXMeshNodeArray)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127768)

Комментарий исходника

```
Find FBX meshes that match Unreal skeletal mesh according to the bone of mesh

@param FillInMesh     Unreal skeletal mesh
@param bExpandLOD     flag that if expand FBX LOD group when get the FBX node
@param OutFBXMeshNodeArray  return FBX mesh nodes that match the Unreal skeletal mesh

@return the root bone that bind to the FBX skeletal meshes
```

<a id="sym-1139226"></a>

## UnFbx::FFbxImporter::GetFbxMeshCount

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1003 · prototype

```
int32 UnFbx::FFbxImporter::GetFbxMeshCount(FbxNode * Node,bool bCountLODs,int32 & OutNumLODGroups)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127748)

Комментарий исходника

```
Get mesh count (including static mesh and skeletal mesh, except collision models) and find collision models

@param Node			Root node to find meshes
@param bCountLODs		Whether or not to count meshes in LOD groups
@return int32 mesh count
```

<a id="sym-1139227"></a>

## UnFbx::FFbxImporter::FillFbxCollisionMeshArray

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1010 · prototype

```
void UnFbx::FFbxImporter::FillFbxCollisionMeshArray(FbxNode * Node)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127749)

Комментарий исходника

```
Fill the collision models array by going through all mesh node recursively

@param Node Root node to find collision meshes
```

<a id="sym-1139228"></a>

## UnFbx::FFbxImporter::FillFbxMeshArray

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1018 · prototype

```
void UnFbx::FFbxImporter::FillFbxMeshArray(FbxNode * Node,TArray<FbxNode * > & outMeshArray,UnFbx::FFbxImporter * FFbxImporter)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127750)

Комментарий исходника

```
Get all Fbx mesh objects

@param Node Root node to find meshes
@param outMeshArray return Fbx meshes
```

<a id="sym-1139229"></a>

## UnFbx::FFbxImporter::FillFbxMeshAndLODGroupArray

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1027 · prototype

```
void UnFbx::FFbxImporter::FillFbxMeshAndLODGroupArray(FbxNode * Node,TArray<FbxNode * > & outLODGroupArray,TArray<FbxNode * > & outMeshArray)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127751)

Комментарий исходника

```
Get all Fbx mesh objects not under a LOD group and all LOD group node

@param Node Root node to find meshes
@param outLODGroupArray return Fbx LOD group
@param outMeshArray return Fbx meshes with no LOD group
```

<a id="sym-1139230"></a>

## UnFbx::FFbxImporter::IsUnrealBone

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1034 · prototype

```
bool UnFbx::FFbxImporter::IsUnrealBone(FbxNode * Link)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127936)

Комментарий исходника

```
Returns if the passed FbxNode can be used as a skeleton bone in Unreal.

@return bool
```

<a id="sym-1139231"></a>

## UnFbx::FFbxImporter::IsUnrealTransformAttribute

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1041 · prototype

```
bool UnFbx::FFbxImporter::IsUnrealTransformAttribute(FbxNode * Link)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127937)

Комментарий исходника

```
Returns if the passed FbxNode can be used as a transform attribute in Unreal.

@return bool
```

<a id="sym-1139232"></a>

## UnFbx::FFbxImporter::RecursiveBuildSkeleton

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1049 · prototype

```
void UnFbx::FFbxImporter::RecursiveBuildSkeleton(FbxNode * Link,TArray<FbxNode * > & OutSortedLinks)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127938)

Комментарий исходника

```
Fill FBX skeletons to OutSortedLinks recursively

@param Link Fbx node of skeleton root
@param OutSortedLinks
```

<a id="sym-1139233"></a>

## UnFbx::FFbxImporter::BuildSkeletonSystem

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1057 · prototype

```
void UnFbx::FFbxImporter::BuildSkeletonSystem(TArray<FbxCluster * > & ClusterArray,TArray<FbxNode * > & OutSortedLinks)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127939)

Комментарий исходника

```
Fill FBX skeletons to OutSortedLinks

@param ClusterArray Fbx clusters of FBX skeletal meshes
@param OutSortedLinks
```

<a id="sym-1139234"></a>

## UnFbx::FFbxImporter::GetRootSkeleton

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1065 · prototype

```
FbxNode * UnFbx::FFbxImporter::GetRootSkeleton(FbxNode * Link)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127761)

Комментарий исходника

```
Get Unreal skeleton root from the FBX skeleton node.
Mesh and dummy can be used as skeleton.

@param Link one FBX skeleton node
```

<a id="sym-1139235"></a>

## UnFbx::FFbxImporter::GetImportOptions

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1072 · prototype

```
FBXImportOptions * UnFbx::FFbxImporter::GetImportOptions() const
```

Комментарий исходника

```
Get the object of import options

@return FBXImportOptions
```

<a id="sym-1139236"></a>

## UnFbx::FFbxImporter::ShowFbxSkeletonConflictWindow

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1077 · prototype

```
void UnFbx::FFbxImporter::ShowFbxSkeletonConflictWindow(USkeletalMesh * SkeletalMesh,USkeleton * Skeleton,ImportCompareHelper::FSkeletonCompareData & SkeletonCompareData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127848)

Комментарий исходника

```
This function show a dialog to let the user know what will be change in the skeleton if the fbx is imported
```

<a id="sym-1139237"></a>

## UnFbx::FFbxImporter::PrepareAndShowMaterialConflictDialog

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1080 · prototype

```
void UnFbx::FFbxImporter::PrepareAndShowMaterialConflictDialog(const TArray<TMaterialType> & CurrentMaterial,TArray<TMaterialType> & ResultMaterial,TArray<int32> & RemapMaterial,TArray<FName> & RemapMaterialName,bool bCanShowDialog,bool bIsPreviewDialog,bool bForceResetOnConflict,EFBXReimportDialogReturnOption & OutReturnOption)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127850)

<a id="sym-1139238"></a>

## UnFbx::FFbxImporter::ShowFbxMaterialConflictWindow

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1085 · prototype

```
void UnFbx::FFbxImporter::ShowFbxMaterialConflictWindow(const TArray<TMaterialType> & InSourceMaterials,const TArray<TMaterialType> & InResultMaterials,TArray<int32> & RemapMaterials,TArray<bool> & FuzzyRemapMaterials,EFBXReimportDialogReturnOption & OutReturnOption,bool bIsPreviewConflict=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127851)

Комментарий исходника

```
This function show a dialog to let the user resolve the material conflict that arise when re-importing a mesh
```

<a id="sym-1139239"></a>

## UnFbx::FFbxImporter::ApplyTransformSettingsToFbxNode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1093 · prototype

```
void UnFbx::FFbxImporter::ApplyTransformSettingsToFbxNode(FbxNode * Node,UFbxAssetImportData * AssetData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127762)

Комментарий исходника

```
Apply asset import settings for transform to an FBX node

@param Node Node to apply transform settings too
@param AssetData the asset data object to get transform data from
```

<a id="sym-1139240"></a>

## UnFbx::FFbxImporter::RemoveTransformSettingsFromFbxNode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1101 · prototype

```
void UnFbx::FFbxImporter::RemoveTransformSettingsFromFbxNode(FbxNode * Node,UFbxAssetImportData * AssetData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127763)

Комментарий исходника

```
Remove asset import settings for transform to an FBX node

@param Node Node to apply transform settings too
@param AssetData the asset data object to get transform data from
```

<a id="sym-1139241"></a>

## UnFbx::FFbxImporter::BuildFbxMatrixForImportTransform

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1110 · prototype

```
void UnFbx::FFbxImporter::BuildFbxMatrixForImportTransform(FbxAMatrix & OutMatrix,UFbxAssetImportData * AssetData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127764)

Комментарий исходника

```
Populate the given matrix with the correct information for the asset data, in
a format that matches FBX internals or without conversion

@param OutMatrix The matrix to fill
@param AssetData The asset data to extract the transform info from
```

<a id="sym-1139242"></a>

## UnFbx::FFbxImporter::ImportCurve

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1115 · prototype

```
bool UnFbx::FFbxImporter::ImportCurve(const FbxAnimCurve * FbxCurve,FRichCurve & RichCurve,const FbxTimeSpan & AnimTimeSpan,const bool bNegative=false,const float ValueScale=1.f,const bool bAutoSetTangents=true)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133248)

Комментарий исходника

```
Import FbxCurve to Curve
```

<a id="sym-1139243"></a>

## UnFbx::FFbxImporter::MergeAllLayerAnimation

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1123 · prototype

```
void UnFbx::FFbxImporter::MergeAllLayerAnimation(FbxAnimStack * AnimStack,int32 ResampleRate)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133236)

Комментарий исходника

```
Merge all layers of one AnimStack to one layer.

@param AnimStack     AnimStack which layers will be merged
@param ResampleRate  resample rate for the animation
```

<a id="sym-1139244"></a>

## UnFbx::FFbxImporter::GetCreatedObjects

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1128 · function

```
const TArray<TWeakObjectPtr<UObject>> & UnFbx::FFbxImporter::GetCreatedObjects() const
```

Границы Ctags · строки 1128–1128

```
1128 Возвращает CreatedObjects
```

<a id="sym-1139245"></a>

## UnFbx::FFbxImporter::FillLastImportMaterialNames

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1140 · prototype

```
void UnFbx::FFbxImporter::FillLastImportMaterialNames(TArray<FName> & LastImportedMaterialNames,USkeletalMesh * BaseSkelMesh,TArray<FName> * OrderedMaterialNames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127947)

Комментарий исходника

```
This function fill the last imported Material name. Those named are used to reorder the mesh sections
during a re-import. In case material names use the skinxx workflow the LastImportedMaterialNames array
will be empty to let the system reorder the mesh sections with the skinxx workflow.

@param LastImportedMaterialNames	This array will be filled with the BaseSkelMesh Material original imported names
@param BaseSkelMesh				Skeletal mesh holding the last imported material names. If null the LastImportedMaterialNames will be empty;
@param OrderedMaterialNames		if not null, it will be used to fill the LastImportedMaterialNames array. except if the names are using the _skinxx workflow
```

<a id="sym-1139246"></a>

## UnFbx::FFbxImporter::ValidateAllMeshesAreReferenceByNodeAttribute

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1146 · prototype

```
void UnFbx::FFbxImporter::ValidateAllMeshesAreReferenceByNodeAttribute()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127753)

Комментарий исходника

```
Verify that all meshes are also reference by a fbx hierarchy node. If it found some Geometry
not reference it will add a tokenized error.
```

<a id="sym-1139247"></a>

## UnFbx::FFbxImporter::ConvertLodPrefixToLodGroup

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1154 · prototype

```
void UnFbx::FFbxImporter::ConvertLodPrefixToLodGroup()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127754)

Комментарий исходника

```
Parse the fbx and create some LODGroup for matching LODX_ prefix
Simply change the hierarchy to incorporate LODGroup and child all LODX_ prefix with the matching geometry name.
The LODX_ prefix support X from 0 to 9
The X parameter do not have to be continuous, but the LOD will be set in the correct order.
```

<a id="sym-1139248"></a>

## UnFbx::FFbxImporter::RecursiveGetFirstMeshNode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1161 · prototype

```
FbxNode * UnFbx::FFbxImporter::RecursiveGetFirstMeshNode(FbxNode * Node,FbxNode * NodeToFind=nullptr)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127755)

Комментарий исходника

```
Recursive search for a node having a mesh attribute

@param Node	The node from which we start the search for the first node containing a mesh attribute
```

<a id="sym-1139249"></a>

## UnFbx::FFbxImporter::RecursiveGetAllMeshNode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1168 · prototype

```
void UnFbx::FFbxImporter::RecursiveGetAllMeshNode(TArray<FbxNode * > & OutAllNode,FbxNode * Node)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127756)

Комментарий исходника

```
Recursive search for a node having a mesh attribute

@param Node	The node from which we start the search for the first node containing a mesh attribute
```

<a id="sym-1139250"></a>

## UnFbx::FFbxImporter::RecursiveFixSkeleton

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1178 · prototype

```
void UnFbx::FFbxImporter::RecursiveFixSkeleton(FbxNode * Node,TArray<FbxNode * > & SkelMeshes,bool bImportNestedMeshes)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127760)

Комментарий исходника

```
ActorX plug-in can export mesh and dummy as skeleton.
For the mesh and dummy in the skeleton hierarchy, convert them to FBX skeleton.

@param Node          root skeleton node
@param SkelMeshes    skeletal meshes that bind to this skeleton
@param bImportNestedMeshes	if true we will import meshes nested in bone hierarchies instead of converting them to bones
```

<a id="sym-1139251"></a>

## UnFbx::FFbxImporter::RecursiveFindFbxSkelMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1188 · prototype

```
void UnFbx::FFbxImporter::RecursiveFindFbxSkelMesh(FbxNode * Node,TArray<TArray<FbxNode * > * > & outSkelMeshArray,TArray<FbxNode * > & SkeletonArray,bool ExpandLOD)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127765)

Комментарий исходника

```
Get all Fbx skeletal mesh objects which are grouped by skeleton they bind to

@param Node Root node to find skeletal meshes
@param outSkelMeshArray return Fbx meshes they are grouped by skeleton
@param SkeletonArray
@param ExpandLOD flag of expanding LOD to get each mesh
```

<a id="sym-1139252"></a>

## UnFbx::FFbxImporter::RecursiveFindRigidMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1198 · prototype

```
void UnFbx::FFbxImporter::RecursiveFindRigidMesh(FbxNode * Node,TArray<TArray<FbxNode * > * > & outSkelMeshArray,TArray<FbxNode * > & SkeletonArray,bool ExpandLOD)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127766)

Комментарий исходника

```
Get all Fbx rigid mesh objects which are grouped by skeleton hierarchy

@param Node Root node to find skeletal meshes
@param outSkelMeshArray return Fbx meshes they are grouped by skeleton hierarchy
@param SkeletonArray
@param ExpandLOD flag of expanding LOD to get each mesh
```

<a id="sym-1139253"></a>

## UnFbx::FFbxImporter::ImportMorphTargetsInternal

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1208 · prototype

```
void UnFbx::FFbxImporter::ImportMorphTargetsInternal(TArray<FbxNode * > & SkelMeshNodeArray,USkeletalMesh * BaseSkelMesh,int32 LODIndex,FSkeletalMeshImportData & BaseSkeletalMeshImportData,bool bMapMorphTargetToTimeZero)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127967)

Комментарий исходника

```
Import Fbx Morph object for the Skeletal Mesh.  Each morph target import processing occurs in a different thread 

@param SkelMeshNodeArray - Fbx Nodes that the base Skeletal Mesh construct from
@param BaseSkelMesh - base Skeletal Mesh
@param LODIndex - LOD index of the skeletal mesh
@param bSkinControlPointToTimeZero Use the pose at T0 to map the morph targets onto, since the base mesh was imported at that time, rather than the ref pose.
```

<a id="sym-1139254"></a>

## UnFbx::FFbxImporter::InsertNewLODToBaseSkeletalMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1217 · prototype

```
void UnFbx::FFbxImporter::InsertNewLODToBaseSkeletalMesh(USkeletalMesh * InSkeletalMesh,USkeletalMesh * BaseSkeletalMesh,int32 DesiredLOD,UFbxSkeletalMeshImportData * TemplateImportData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127964)

Комментарий исходника

```
sub-method called from ImportSkeletalMeshLOD method

@param InSkeletalMesh - newly created mesh used as LOD
@param BaseSkeletalMesh - the destination mesh object 
@param DesiredLOD - the LOD index to import into. A new LOD entry is created if one doesn't exist
```

<a id="sym-1139255"></a>

## UnFbx::FFbxImporter::VerifyGeometry

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1223 · prototype

```
void UnFbx::FFbxImporter::VerifyGeometry(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128004)

Комментарий исходника

```
Method used to verify if the geometry is valid. For example, if the bounding box is tiny we should warn
@param StaticMesh - The imported static mesh which we'd like to verify
```

<a id="sym-1139256"></a>

## UnFbx::FFbxImporter::GetPointComparisonThreshold

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1228 · prototype

```
float UnFbx::FFbxImporter::GetPointComparisonThreshold() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127998)

Комментарий исходника

```
Get the epsilon value, according to the import settings, below which two vertex positions should be considered coincident.
```

<a id="sym-1139257"></a>

## UnFbx::FFbxImporter::GetTriangleAreaThreshold

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1233 · prototype

```
float UnFbx::FFbxImporter::GetTriangleAreaThreshold() const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127999)

Комментарий исходника

```
Get the epsilon value, according to the import settings, below which a triangle should be considered to have "zero area" and therefore be degenerate.
```

<a id="sym-1139258"></a>

## UnFbx::FFbxImporter::FixMaterialClashName

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1239 · prototype

```
void UnFbx::FFbxImporter::FixMaterialClashName()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127721)

Комментарий исходника

```
When there is some materials with the same name we add a clash suffixe _ncl1_x.
Example, if we have 3 materials name shader we will get (shader, shader_ncl1_1, shader_ncl1_2).
```

<a id="sym-1139259"></a>

## UnFbx::FFbxImporter::EnsureNodeNameAreValid

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1244 · prototype

```
void UnFbx::FFbxImporter::EnsureNodeNameAreValid(const FString & BaseFilename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127727)

Комментарий исходника

```
Node with no name we will name it "ncl1_x" x is a a unique counter.
```

<a id="sym-1139260"></a>

## UnFbx::FFbxImporter::RemoveFBXMetaData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1252 · prototype

```
void UnFbx::FFbxImporter::RemoveFBXMetaData(const UObject * Object)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127728)

Комментарий исходника

```
Remove metadata starting with the FBX_METADATA_PREFIX value associated to the specified UObject.
This is used to ensure we do not restore old fbx meta data during reimports.

@param Object	The UObject for which we want the FBX metadata removed.
```

<a id="sym-1139261"></a>

## UnFbx::FFbxImporter::FAnimCurveImportSettings::FAnimCurveImportSettings

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1260 · function

```
UnFbx::FFbxImporter::FAnimCurveImportSettings::FAnimCurveImportSettings(UAnimSequence * InDestSeq,const TArray<FbxNode * > & InNodeArray,const TArray<FbxNode * > & InSortedLinks,const TArray<FName> & InFbxRawBoneNames,const FbxTimeSpan & InAnimTimeSpan)
```

AST · строки 1260–1267

```
1261 Инициализирует — : DestSeq(InDestSeq) , NodeArray(InNodeArray) , SortedLinks(InSortedLinks) , FbxRawBoneNames(InFbxRawBoneNames) , AnimTimeSpan(InAnimTimeSpan)
1266 Пустое тело функции.
```

<a id="sym-1139262"></a>

## UnFbx::FFbxImporter::ImportBlendShapeCurves

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1284 · prototype

```
void UnFbx::FFbxImporter::ImportBlendShapeCurves(FAnimCurveImportSettings & AnimImportSettings,FbxAnimStack * CurAnimStack,int32 & OutKeyCount,const bool bReimport)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133263)

Комментарий исходника

```
Import the blendshape curves into the UAnimSequence.

@param AnimImportSettings	Common settings to import animation.
@param CurAnimStack			The current anim stack we are importing.
@param OutKeyCount			Out parameter returning the number of keys imported, used to set the number of keys in the sequencer.
@param bReimport				Flag indicating whether or not this operation is part of reimporting.
```

<a id="sym-1139263"></a>

## UnFbx::FFbxImporter::ImportAnimationCustomAttribute

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1294 · prototype

```
void UnFbx::FFbxImporter::ImportAnimationCustomAttribute(FAnimCurveImportSettings & AnimImportSettings,int32 & OutKeyCount,TArray<FString> & OutCurvesNotFound,const bool bReimport)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133265)

Комментарий исходника

```
Import the custom attributes curves into the UAnimSequence.

@param AnimImportSettings	Common settings to import animation.
@param OutKeyCount			Out parameter returning the number of keys imported, used to set the number of keys in the sequencer.
@param OutCurvesNotFound		Out parameter returning a list of curves name already present in the AnimSequence that were not imported, indicating that some curve data are missing during a reimport.
@param bReimport				Flag indicating whether or not this operation is part of reimporting.
```

<a id="sym-1139264"></a>

## UnFbx::FFbxImporter::ImportBoneTracks

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1306 · prototype

```
void UnFbx::FFbxImporter::ImportBoneTracks(USkeleton * Skeleton,FAnimCurveImportSettings & AnimImportSettings,FbxNode * SkeletalMeshRootNode,const int32 ResampleRate,int32 & OutTotalNumKeys,const bool bReimport)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133268)

Комментарий исходника

```
Import the bone transforms curves into the UAnimSequence.

@param Skeleton				The skeleton for which we are currently importing the animations.
@param AnimImportSettings	Common settings to import animation.
@param SkeletalMeshRootNode	The fbx root node of the skeletalmesh.
@param ResampleRate			The rate at which the animations are resampled.
@param OutTotalNumKeys		Out parameter returning the number of keys imported, used to set the number of keys in the sequencer.
@param bReimport				Flag indicating whether or not this operation is part of reimporting.
```

<a id="sym-1139265"></a>

## UnFbx::FFbxImporter::FFbxMaterial::FFbxMaterial

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1321 · function

```
UnFbx::FFbxImporter::FFbxMaterial::FFbxMaterial()
```

AST · строки 1321–1324

```
1322 Инициализирует — : FbxMaterial(nullptr) , Material(nullptr)
1324 Пустое тело функции.
```

<a id="sym-1139266"></a>

## UnFbx::FFbxImporter::FFbxMaterial::GetName

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1326 · function

```
FString UnFbx::FFbxImporter::FFbxMaterial::GetName() const
```

AST · строки 1326–1326

```
1326 Возвращает FbxMaterial ? UTF8_TO_TCHAR(FbxMaterial->GetName()) : (Material != nullptr ? Material->GetName() : TEXT("None"))
```

<a id="sym-1139267"></a>

## UnFbx::FFbxImporter::GetGeometryConverter

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1329 · function

```
FbxGeometryConverter * UnFbx::FFbxImporter::GetGeometryConverter()
```

AST · строки 1329–1329

```
1329 Возвращает GeometryConverter
```

<a id="sym-1139268"></a>

## UnFbx::FFbxImporter::PartialCleanUp

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1334 · prototype

```
void UnFbx::FFbxImporter::PartialCleanUp()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127710)

Комментарий исходника

```
Cleanup the fbx file data so we can read again another file
```

<a id="sym-1139269"></a>

## UnFbx::FFbxImporter::GetFbxFileVersion

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1336 · function

```
FString UnFbx::FFbxImporter::GetFbxFileVersion()
```

AST · строки 1336–1336

```
1336 Возвращает FbxFileVersion
```

<a id="sym-1139270"></a>

## UnFbx::FFbxImporter::GetFileCreator

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1337 · function

```
FString UnFbx::FFbxImporter::GetFileCreator()
```

AST · строки 1337–1337

```
1337 Возвращает FbxFileCreator
```

<a id="sym-1139271"></a>

## UnFbx::FFbxImporter::GetFileUnitSystem

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1338 · function

```
FString UnFbx::FFbxImporter::GetFileUnitSystem()
```

AST · строки 1338–1338

```
1338 Возвращает FString(UTF8_TO_TCHAR(FileUnitSystem.GetScaleFactorAsString(false).Buffer()))
```

<a id="sym-1139272"></a>

## UnFbx::FFbxImporter::GetFileAxisDirection

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1339 · prototype

```
FString UnFbx::FFbxImporter::GetFileAxisDirection()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127729)

<a id="sym-1139273"></a>

## UnFbx::FFbxImporter::GetMaterialFullName

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1356 · prototype

```
FString UnFbx::FFbxImporter::GetMaterialFullName(const FbxSurfaceMaterial & FbxMaterial) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127831)

Комментарий исходника

```
Make material Unreal asset name from the Fbx material

@param FbxMaterial Material from the Fbx node
@return Sanitized asset name
```

<a id="sym-1139274"></a>

## UnFbx::FFbxImporter::GetMaterialBasePackageName

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1358 · prototype

```
FString UnFbx::FFbxImporter::GetMaterialBasePackageName(const FString & MaterialFullName) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127832)

<a id="sym-1139275"></a>

## UnFbx::FFbxImporter::FFbxImporter

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1415 · prototype

```
UnFbx::FFbxImporter::FFbxImporter()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127704)

<a id="sym-1139276"></a>

## UnFbx::FFbxImporter::BuildStaticMeshFromGeometry

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1425 · prototype

```
bool UnFbx::FFbxImporter::BuildStaticMeshFromGeometry(FbxNode * Node,UStaticMesh * StaticMesh,TArray<FFbxMaterial> & MeshMaterials,int LODIndex,EVertexColorImportOption::Type VertexColorImportOption,const TMap<FVector3f,FColor> & ExistingVertexColorData,const FColor & VertexOverrideColor)
```

Комментарий исходника

```
Set up the static mesh data from Fbx Mesh.

@param StaticMesh Unreal static mesh object to fill data into
@param LODIndex	LOD level to set up for StaticMesh
@return bool true if set up successfully
```

<a id="sym-1139277"></a>

## UnFbx::FFbxImporter::CleanUp

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1431 · prototype

```
void UnFbx::FFbxImporter::CleanUp()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127709)

Комментарий исходника

```
Clean up for destroy the Importer.
```

<a id="sym-1139278"></a>

## UnFbx::FFbxImporter::ComputeTotalMatrix

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1440 · prototype

```
FbxAMatrix UnFbx::FFbxImporter::ComputeTotalMatrix(FbxNode * Node)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127745)

Комментарий исходника

```
Compute the global matrix for Fbx Node
If we import scene it will return identity plus the pivot if we turn the bake pivot option

@param Node	Fbx Node
@return KFbxXMatrix*	The global transform matrix
```

<a id="sym-1139279"></a>

## UnFbx::FFbxImporter::ComputeSkeletalMeshTotalMatrix

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1451 · prototype

```
FbxAMatrix UnFbx::FFbxImporter::ComputeSkeletalMeshTotalMatrix(FbxNode * Node,FbxNode * RootSkeletalNode)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127744)

Комментарий исходника

```
Compute the matrix for skeletal Fbx Node
If we import don't import a scene it will call ComputeTotalMatrix with Node as the parameter. If we import a scene
it will return the relative transform between the RootSkeletalNode and Node.

@param Node	Fbx Node
@param Node	Fbx RootSkeletalNode
@return KFbxXMatrix*	The global transform matrix
```

<a id="sym-1139280"></a>

## UnFbx::FFbxImporter::IsOddNegativeScale

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1456 · prototype

```
bool UnFbx::FFbxImporter::IsOddNegativeScale(FbxAMatrix & TotalMatrix)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127746)

Комментарий исходника

```
Check if there are negative scale in the transform matrix and its number is odd.
@return bool True if there are negative scale and its number is 1 or 3.
```

<a id="sym-1139281"></a>

## UnFbx::FFbxImporter::CreateLight

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1466 · prototype

```
ALight * UnFbx::FFbxImporter::CreateLight(FbxLight * InLight,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127575)

Комментарий исходника

```
Import Fbx light

@param FbxLight fbx light object 
@param World in which to create the light
@return ALight*
```

<a id="sym-1139282"></a>

## UnFbx::FFbxImporter::FillLightComponent

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1474 · prototype

```
bool UnFbx::FFbxImporter::FillLightComponent(FbxLight * Light,ULightComponent * UnrealLight)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127576)

Комментарий исходника

```
Import Light detail info

@param FbxLight
@param UnrealLight
@return  bool
```

<a id="sym-1139283"></a>

## UnFbx::FFbxImporter::CreateCamera

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1482 · prototype

```
ACameraActor * UnFbx::FFbxImporter::CreateCamera(FbxCamera * InCamera,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127577)

Комментарий исходника

```
Import Fbx Camera object

@param FbxCamera Fbx camera object
@param World in which to create the camera
@return ACameraActor*
```

<a id="sym-1139284"></a>

## UnFbx::FFbxImporter::FillSkelMeshImporterFromFbx

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1500 · prototype

```
bool UnFbx::FFbxImporter::FillSkelMeshImporterFromFbx(FSkeletalMeshImportData & ImportData,FbxMesh * & Mesh,FbxSkin * Skin,FbxShape * Shape,TArray<FbxNode * > & SortedLinks,const TArray<FbxSurfaceMaterial * > & FbxMaterials,FbxNode * RootNode,const TMap<FVector3f,FColor> & ExistingVertexColorData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127960)

Комментарий исходника

```
Fill skeletal mesh data from Fbx Nodes.  If this function needs to triangulate the mesh, then it could invalidate the
original FbxMesh pointer.  Hence FbxMesh is a reference so this function can set the new pointer if need be.  

@param ImportData object to store skeletal mesh data
@param FbxMesh	Fbx mesh object belonging to Node
@param FbxSkin	Fbx Skin object belonging to FbxMesh
@param FbxShape	Fbx Morph object, if not NULL, we are importing a morph object.
@param SortedLinks    Fbx Links(bones) of this skeletal mesh
@param FbxMatList  All material names of the skeletal mesh
@param RootNode       The skeletal mesh root fbx node.
@param ExistingVertexColorData Map of the existing vertex color data, used in the case we want to ignore the FBX vertex color during reimport.

@returns bool*	true if import successfully.
```

<a id="sym-1139285"></a>

## UnFbx::FFbxImporter::FillSkeletalMeshImportData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1515 · prototype

```
bool UnFbx::FFbxImporter::FillSkeletalMeshImportData(TArray<FbxNode * > & NodeArray,UFbxSkeletalMeshImportData * TemplateImportData,TArray<FbxShape * > * FbxShapeArray,FSkeletalMeshImportData * OutData,TArray<FbxNode * > & OutImportedSkeletonLinkNodes,TArray<FName> & LastImportedMaterialNames,const bool bIsReimport,const TMap<FVector3f,FColor> & ExistingVertexColorData,bool & bMapMorphTargetToTimeZero)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127942)

Комментарий исходника

```
Fill FSkeletalMeshIMportData from Fbx Nodes and FbxShape Array if exists.  

@param NodeArray	Fbx node array to look at
@param TemplateImportData template import data 
@param FbxShapeArray	Fbx Morph object, if not NULL, we are importing a morph object.
@param OutData    FSkeletalMeshImportData output data
@param ExistingVertexColorData Map of the existing vertex color data, used in the case we want to ignore the FBX vertex color during reimport.

@returns bool*	true if import successfully.
```

<a id="sym-1139286"></a>

## UnFbx::FFbxImporter::ReplaceSkeletalMeshGeometryImportData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1521 · prototype

```
bool UnFbx::FFbxImporter::ReplaceSkeletalMeshGeometryImportData(const USkeletalMesh * SkeletalMesh,FSkeletalMeshImportData * ImportData,int32 LodIndex)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127943)

<a id="sym-1139287"></a>

## UnFbx::FFbxImporter::ReplaceSkeletalMeshSkinningImportData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1522 · prototype

```
bool UnFbx::FFbxImporter::ReplaceSkeletalMeshSkinningImportData(const USkeletalMesh * SkeletalMesh,FSkeletalMeshImportData * ImportData,int32 LodIndex)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127944)

<a id="sym-1139288"></a>

## UnFbx::FFbxImporter::FillSkeletalMeshImportPoints

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1534 · prototype

```
bool UnFbx::FFbxImporter::FillSkeletalMeshImportPoints(FSkeletalMeshImportData * OutData,FbxNode * RootNode,FbxNode * Node,FbxShape * FbxShape)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127945)

Комментарий исходника

```
Fill the Points in FSkeletalMeshIMportData from a Fbx Node and a FbxShape if it exists.

@param OutData    FSkeletalMeshImportData output data
@param RootNode	The root node of the Fbx
@param Node		The node to get the points from
@param FbxShape	Fbx Morph object, if not NULL, we are importing a morph object.

@returns bool		true if import successfully.
```

<a id="sym-1139289"></a>

## UnFbx::FFbxImporter::GatherPointsForMorphTarget

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1547 · prototype

```
bool UnFbx::FFbxImporter::GatherPointsForMorphTarget(FSkeletalMeshImportData * OutData,TArray<FbxNode * > & NodeArray,TArray<FbxShape * > * FbxShapeArray,TSet<uint32> & ModifiedPoints,bool bSkinControlPointToTimeZero)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127946)

Комментарий исходника

```
Fill the Points in FSkeletalMeshIMportData from Fbx Nodes and FbxShape Array if it exists.

@param OutData		FSkeletalMeshImportData output data
@param NodeArray		Fbx node array to look at
@param FbxShapeArray	Fbx Morph object, if not NULL, we are importing a morph object.
@param ModifiedPoints	Set of points indices for which we've modified the value in OutData
@param bInUseT0AsRefPose Use the pose at T0 to map the morph targets onto, since the base mesh was imported at that time, rather than the ref pose.

@returns bool			true if import successfully.
```

<a id="sym-1139290"></a>

## UnFbx::FFbxImporter::ImportBones

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1561 · prototype

```
bool UnFbx::FFbxImporter::ImportBones(TArray<FbxNode * > & NodeArray,FSkeletalMeshImportData & ImportData,UFbxSkeletalMeshImportData * TemplateData,TArray<FbxNode * > & OutSortedLinks,bool & bOutDiffPose,bool bDisableMissingBindPoseWarning,bool & bUseTime0AsRefPose,FbxNode * SkeletalMeshNode,bool bIsReimport)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127941)

Комментарий исходника

```
Import bones from skeletons that NodeArray bind to.

@param NodeArray							Fbx Nodes to import, they are bound to the same skeleton system
@param ImportData						object to store skeletal mesh data
@param OutSortedLinks					return all skeletons (bone nodes) sorted by depth traversal
@param bOutDiffPose
@param bDisableMissingBindPoseWarning
@param bUseTime0AsRefPose				in/out - Use Time 0 as Ref Pose
@param SkeletalMeshNode					A pointer to the skeletal mesh node used when we need to calculate the relative transform during scene import
@param bIsReimport						Are we reimporting
```

<a id="sym-1139291"></a>

## UnFbx::FFbxImporter::SkinControlPointsToPose

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1572 · prototype

```
void UnFbx::FFbxImporter::SkinControlPointsToPose(FSkeletalMeshImportData & ImportData,FbxMesh * Mesh,FbxShape * Shape,bool bUseT0)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127933)

Комментарий исходника

```
Skins the control points of the given mesh or shape using either the default pose for skinning or the first frame of the
default animation.  The results are saved as the last X verts in the given FSkeletalMeshBinaryImport

@param SkelMeshImporter object to store skeletal mesh data
@param FbxMesh	The Fbx mesh object with the control points to skin
@param FbxShape	If a shape (aka morph) is provided, its control points will be used instead of the given meshes
@param bUseT0	If true, then the pose at time=0 will be used instead of the ref pose
```

<a id="sym-1139292"></a>

## UnFbx::FFbxImporter::FillAnimSequenceByKey

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1592 · prototype

```
bool UnFbx::FFbxImporter::FillAnimSequenceByKey(FbxNode * Node,UAnimSequence * AnimSequence,const char * TakeName,FbxTime & Start,FbxTime & End,bool bIsRoot,FbxVector4 Scale)
```

Комментарий исходника

```
Fill each Trace for AnimSequence with Fbx skeleton animation by key

@param Node   Fbx skeleton node
@param AnimSequence
@param TakeName
@param bIsRoot if the Fbx skeleton node is root skeleton
@param Scale scale factor for this skeleton node
```

<a id="sym-1139293"></a>

## UnFbx::FFbxImporter::CreateAndLinkExpressionForMaterialProperty

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1607 · prototype

```
bool UnFbx::FFbxImporter::CreateAndLinkExpressionForMaterialProperty(const FbxSurfaceMaterial & FbxMaterial,UMaterial * UnrealMaterial,const char * MaterialProperty,FExpressionInput & MaterialInput,bool bSetupAsNormalMap,TArray<FString> & UVSet,const FVector2D & Location)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127829)

Комментарий исходника

```
Import each material Input from Fbx Material

@param FbxMaterial	Fbx material object
@param UnrealMaterial
@param MaterialProperty The material component to import
@param MaterialInput
@param bSetupAsNormalMap
@param UVSet
@return bool
```

<a id="sym-1139294"></a>

## UnFbx::FFbxImporter::LinkMaterialProperty

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1624 · prototype

```
bool UnFbx::FFbxImporter::LinkMaterialProperty(const FbxSurfaceMaterial & FbxMaterial,UMaterialInstanceConstant * UnrealMaterial,const char * MaterialProperty,FName ParameterValue,bool bSetupAsNormalMap)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127833)

Комментарий исходника

```
Create and link texture to the right material parameter value

@param FbxMaterial	Fbx material object
@param UnrealMaterial
@param MaterialProperty The material component to import
@param ParameterValue
@param bSetupAsNormalMap
@return bool
```

<a id="sym-1139295"></a>

## UnFbx::FFbxImporter::FixupMaterial

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1634 · prototype

```
void UnFbx::FFbxImporter::FixupMaterial(const FbxSurfaceMaterial & FbxMaterial,UMaterial * unMaterial)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127830)

Комментарий исходника

```
Add a basic white diffuse color if no expression is linked to diffuse input.

@param unMaterial Unreal material object.
```

<a id="sym-1139296"></a>

## UnFbx::FFbxImporter::SetMaterialSkinXXOrder

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1641 · prototype

```
void UnFbx::FFbxImporter::SetMaterialSkinXXOrder(FSkeletalMeshImportData & ImportData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127957)

Комментарий исходника

```
Get material mapping array according "Skinxx" flag in material name

@param FSkeletalMeshBinaryImport& The unreal skeletal mesh.
```

<a id="sym-1139297"></a>

## UnFbx::FFbxImporter::SetMaterialOrderByName

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1643 · prototype

```
void UnFbx::FFbxImporter::SetMaterialOrderByName(FSkeletalMeshImportData & ImportData,TArray<FName> LastImportedMaterialNames)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127958)

<a id="sym-1139298"></a>

## UnFbx::FFbxImporter::CleanUpUnusedMaterials

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1650 · prototype

```
void UnFbx::FFbxImporter::CleanUpUnusedMaterials(FSkeletalMeshImportData & ImportData)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127959)

Комментарий исходника

```
Make sure there is no unused material in the raw data. Unused material are material refer by node but not refer by any geometry face

@param FSkeletalMeshBinaryImport& The unreal skeletal mesh.
```

<a id="sym-1139299"></a>

## UnFbx::FFbxImporter::FindOrImportMaterialsFromNode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1663 · prototype

```
void UnFbx::FFbxImporter::FindOrImportMaterialsFromNode(FbxNode * FbxNode,TArray<UMaterialInterface * > & outMaterials,TArray<FString> & UVSets,bool bForSkeletalMesh)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127837)

Комментарий исходника

```
Create materials from Fbx node.
Only setup channels that connect to texture, and setup the UV coordinate of texture.
If diffuse channel has no texture, one default node will be created with constant.
If a material cannot be imported a nullptr will be insterted in the outMaterials array in its place.

@param FbxNode  Fbx node
@param outMaterials Unreal Materials we created
@param UVSets UV set name list
@return int32 material count that created from the Fbx node
```

<a id="sym-1139300"></a>

## UnFbx::FFbxImporter::FindExistingMaterialFromFbxMaterial

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1674 · prototype

```
UMaterialInterface * UnFbx::FFbxImporter::FindExistingMaterialFromFbxMaterial(const FbxSurfaceMaterial & FbxMaterial,EMaterialSearchLocation MaterialSearchLocation)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127835)

Комментарий исходника

```
Tries to find an existing UnrealMaterial from the FbxMaterial, returns nullptr if could not find a material.
The function will look for materials imported by the FbxFactory first,
and then search into the asset database using the passed MaterialSearchLocation search scope.

@param FbxMaterial				The FbxMaterial used to search the UnrealMaterial
@param MaterialSearchLocation	The asset database search scope.
@return							The UMaterialInterfaceFound, returns nullptr if no material was found.
```

<a id="sym-1139301"></a>

## UnFbx::FFbxImporter::CreateUnrealMaterial

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1686 · prototype

```
UMaterialInterface * UnFbx::FFbxImporter::CreateUnrealMaterial(const FbxSurfaceMaterial & FbxMaterial,TArray<FString> & OutUVSets,bool bForSkeletalMesh)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127836)

Комментарий исходника

```
Create Unreal material from Fbx material.
Only setup channels that connect to texture, and setup the UV coordinate of texture.
If diffuse channel has no texture, one default node will be created with constant.

@param KFbxSurfaceMaterial*  Fbx material
@param outUVSets
@param bForSkeletalMesh		If set to true, the material target usage will be set to "SkeletalMesh".
@return						The created material.
```

<a id="sym-1139302"></a>

## UnFbx::FFbxImporter::ImportTexturesFromNode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1694 · prototype

```
void UnFbx::FFbxImporter::ImportTexturesFromNode(FbxNode * Node)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127827)

Комментарий исходника

```
Visit all materials of one node, import textures from materials.

@param Node FBX node.
```

<a id="sym-1139303"></a>

## UnFbx::FFbxImporter::ImportTexture

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1703 · prototype

```
UTexture * UnFbx::FFbxImporter::ImportTexture(FbxFileTexture * FbxTexture,bool bSetupAsNormalMap)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127826)

Комментарий исходника

```
Generate Unreal texture object from FBX texture.

@param FbxTexture FBX texture object to import.
@param bSetupAsNormalMap Flag to import this texture as normal map.
@return UTexture* Unreal texture object generated.
```

<a id="sym-1139304"></a>

## UnFbx::FFbxImporter::CheckSmoothingInfo

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1720 · prototype

```
void UnFbx::FFbxImporter::CheckSmoothingInfo(FbxMesh * FbxMesh)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127770)

Комментарий исходника

```
Check if the meshes in FBX scene contain smoothing group info.
It's enough to only check one of mesh in the scene because "Export smoothing group" option affects all meshes when export from DCC.
To ensure only check one time, use flag bFirstMesh to record if this is the first mesh to check.

@param FbxMesh Fbx mesh to import
```

<a id="sym-1139305"></a>

## UnFbx::FFbxImporter::FacesAreSmoothlyConnected

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1730 · prototype

```
bool UnFbx::FFbxImporter::FacesAreSmoothlyConnected(FSkeletalMeshImportData & ImportData,int32 Face1,int32 Face2)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127934)

Комментарий исходника

```
check if two faces belongs to same smoothing group

@param ImportData
@param Face1 one face of the skeletal mesh
@param Face2 another face
@return bool true if two faces belongs to same group
```

<a id="sym-1139306"></a>

## UnFbx::FFbxImporter::DoUnSmoothVerts

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1738 · prototype

```
int32 UnFbx::FFbxImporter::DoUnSmoothVerts(FSkeletalMeshImportData & ImportData,bool bDuplicateUnSmoothWedges=true)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127935)

Комментарий исходника

```
Make un-smooth faces work.

@param ImportData
@return int32 number of points that added when process unsmooth faces
```

<a id="sym-1139307"></a>

## UnFbx::FFbxImporter::TraverseHierarchyNodeRecursively

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1747 · prototype

```
void UnFbx::FFbxImporter::TraverseHierarchyNodeRecursively(FbxSceneInfo & SceneInfo,FbxNode * ParentNode,FbxNodeInfo & ParentInfo)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127717)

Комментарий исходника

```
Fill the FbxNodeInfo structure recursively to reflect the FbxNode hierarchy. The result will be an array sorted with the parent first

@param SceneInfo   The scene info to modify
@param Parent      The parent FbxNode
@param ParentInfo  The parent FbxNodeInfo
```

<a id="sym-1139308"></a>

## UnFbx::FFbxImporter::PopulateAnimatedCurveData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1754 · prototype

```
void UnFbx::FFbxImporter::PopulateAnimatedCurveData(FFbxCurvesAPI & CurvesAPI)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127527)

<a id="sym-1139309"></a>

## UnFbx::FFbxImporter::LoadNodeKeyframeAnimationRecursively

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1757 · prototype

```
void UnFbx::FFbxImporter::LoadNodeKeyframeAnimationRecursively(FFbxCurvesAPI & CurvesAPI,FbxNode * NodeToQuery)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127528)

<a id="sym-1139310"></a>

## UnFbx::FFbxImporter::LoadNodeKeyframeAnimation

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1758 · prototype

```
void UnFbx::FFbxImporter::LoadNodeKeyframeAnimation(FbxNode * NodeToQuery,FFbxCurvesAPI & CurvesAPI)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127529)

<a id="sym-1139311"></a>

## UnFbx::FFbxImporter::SetupTransformForNode

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1759 · prototype

```
void UnFbx::FFbxImporter::SetupTransformForNode(FbxNode * Node)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127530)

<a id="sym-1139312"></a>

## UnFbx::FFbxImporter::CreateAssetOfClass

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1762 · prototype

```
UObject * UnFbx::FFbxImporter::CreateAssetOfClass(UClass * AssetClass,FString ParentPackageName,FString ObjectName,bool bAllowReplace=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127952)

Комментарий исходника

```
Create a new asset from the package and objectname and class
```

<a id="sym-1139313"></a>

## UnFbx::FFbxImporter::CreateAsset

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1766 · function

```
T * UnFbx::FFbxImporter::CreateAsset(FString ParentPackageName,FString ObjectName,bool bAllowReplace=false)
```

AST · строки 1766–1769

```
1768 Возвращает (T*)CreateAssetOfClass(T::StaticClass(), ParentPackageName, ObjectName, bAllowReplace)
```

<a id="sym-1139314"></a>

## UnFbx::FFbxImporter::FillAndVerifyBoneNames

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1774 · prototype

```
void UnFbx::FFbxImporter::FillAndVerifyBoneNames(USkeleton * Skeleton,TArray<FbxNode * > & SortedLinks,TArray<FName> & OutRawBoneNames,FString Filename)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133238)

Комментарий исходника

```
Fill up and verify bone names for animation
```

<a id="sym-1139315"></a>

## UnFbx::FFbxImporter::IsValidAnimationData

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1778 · prototype

```
bool UnFbx::FFbxImporter::IsValidAnimationData(TArray<FbxNode * > & SortedLinks,TArray<FbxNode * > & NodeArray,int32 & ValidTakeCount)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133237)

Комментарий исходника

```
Is valid animation data
```

<a id="sym-1139316"></a>

## UnFbx::FFbxImporter::RetrievePoseFromBindPose

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1786 · prototype

```
bool UnFbx::FFbxImporter::RetrievePoseFromBindPose(const TArray<FbxNode * > & NodeArray,FbxArray<FbxPose * > & PoseArray) const
```

[Разбор связанной реализации](symbols-1128.md#sym-1127940)

Комментарий исходника

```
Retrieve pose array from bind pose

Iterate through Scene:Poses, and find valid bind pose for NodeArray, and return those Pose if valid
```

<a id="sym-1139317"></a>

## UnFbx::FFbxImporter::ImportNodeCustomProperties

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1789 · prototype

```
void UnFbx::FFbxImporter::ImportNodeCustomProperties(UObject * Object,FbxNode * Node,bool bPrefixTagWithNodeName=false)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127773)

Комментарий исходника

```
Import the user-defined properties on the node as FBX metadata on the object
```

<a id="sym-1139318"></a>

## UnFbx::FFbxImporter::SetupAnimationDataFromMesh

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1793 · prototype

```
void UnFbx::FFbxImporter::SetupAnimationDataFromMesh(USkeletalMesh * SkeletalMesh,UObject * InParent,TArray<FbxNode * > & NodeArray,UFbxAnimSequenceImportData * ImportData,const FString & Filename)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127953)

Комментарий исходника

```
Import and set up animation related data from mesh *
```

<a id="sym-1139319"></a>

## UnFbx::FFbxImporter::AddTokenizedErrorMessage

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1796 · prototype

```
void UnFbx::FFbxImporter::AddTokenizedErrorMessage(TSharedRef<FTokenizedMessage> Error,FName FbxErrorName)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127969)

Комментарий исходника

```
error message handler
```

<a id="sym-1139320"></a>

## UnFbx::FFbxImporter::ClearTokenizedErrorMessages

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1797 · prototype

```
void UnFbx::FFbxImporter::ClearTokenizedErrorMessages()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127970)

<a id="sym-1139321"></a>

## UnFbx::FFbxImporter::FlushToTokenizedErrorMessage

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1798 · prototype

```
void UnFbx::FFbxImporter::FlushToTokenizedErrorMessage(enum EMessageSeverity::Type Severity)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127971)

<a id="sym-1139322"></a>

## UnFbx::FFbxImporter::GetOriginalFbxFramerate

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1800 · function

```
float UnFbx::FFbxImporter::GetOriginalFbxFramerate()
```

AST · строки 1800–1800

```
1800 Возвращает OriginalFbxFramerate
```

<a id="sym-1139323"></a>

## UnFbx::FFbxImporter::GetImportOperationCancelled

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1805 · function

```
bool UnFbx::FFbxImporter::GetImportOperationCancelled() const
```

AST · строки 1805–1805

```
1805 Возвращает bImportOperationCanceled
```

<a id="sym-1139324"></a>

## UnFbx::FFbxImporter::SetLogger

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1813 · prototype

```
void UnFbx::FFbxImporter::SetLogger(class FFbxLogger * InLogger)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127972)

<a id="sym-1139325"></a>

## UnFbx::FFbxImporter::ClearLogger

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1814 · prototype

```
void UnFbx::FFbxImporter::ClearLogger()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127973)

<a id="sym-1139326"></a>

## UnFbx::FFbxImporter::ImportCurveToAnimSequence

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1838 · prototype

```
bool UnFbx::FFbxImporter::ImportCurveToAnimSequence(class UAnimSequence * TargetSequence,const FString & CurveName,const FbxAnimCurve * FbxCurve,int32 CurveFlags,const FbxTimeSpan & AnimTimeSpan,const bool bReimport,float ValueScale=1.f) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133250)

Комментарий исходника

```
Import FbxCurve to anim sequence
```

<a id="sym-1139327"></a>

## UnFbx::FFbxImporter::ImportRichCurvesToAnimSequence

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1843 · prototype

```
bool UnFbx::FFbxImporter::ImportRichCurvesToAnimSequence(class UAnimSequence * TargetSequence,const TArray<FString> & CurveNames,const TArray<FRichCurve> RichCurves,int32 CurveFlags,const bool bReimport) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133251)

Комментарий исходника

```
Import rich Curves to anim sequence
```

<a id="sym-1139328"></a>

## UnFbx::FFbxImporter::ResolveWeightsForBlendShapeCurve

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1850 · prototype

```
TArray<FRichCurve> UnFbx::FFbxImporter::ResolveWeightsForBlendShapeCurve(FRichCurve & ChannelWeightCurve,const TArray<float> & InbetweenFullWeights) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133252)

Комментарий исходника

```
Given a primary blend shape channel curve and inbetween target full weights,
generate curves for each target as if they are standalone blend shapes
while preserving the animation
```

<a id="sym-1139329"></a>

## UnFbx::FFbxImporter::ResolveWeightsForBlendShape

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1857 · prototype

```
void UnFbx::FFbxImporter::ResolveWeightsForBlendShape(const TArray<float> & InbetweenFullWeights,float InWeight,float & OutMainWeight,TArray<float> & OutInbetweenWeights) const
```

[Разбор связанной реализации](symbols-1134.md#sym-1133253)

Комментарий исходника

```
Given a primary blend shape channel curve value and inbetween target full weights,
calculate the curve value for each target as if they are standalone blend shapes
while preserving the animation
```

<a id="sym-1139330"></a>

## UnFbx::FFbxImporter::ImportCustomAttributeToBone

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1864 · prototype

```
bool UnFbx::FFbxImporter::ImportCustomAttributeToBone(class UAnimSequence * TargetSequence,FbxProperty & InProperty,FName BoneName,const FString & CurveName,const FbxAnimCurve * FbxCurve,const FbxTimeSpan & AnimTimeSpan,const bool bReimport,float ValueScale=1.f)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133256)

Комментарий исходника

```
Import custom attribute (curve or not) to the associated bone.

@return Returns true if the given custom attribute was properly added to the bone, false otherwise.
```

<a id="sym-1139331"></a>

## UnFbx::FFbxLogger::FFbxLogger

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1871 · prototype

```
UnFbx::FFbxLogger::FFbxLogger()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127974)

<a id="sym-1139332"></a>

## UnFbx::FFbxLogger::~FFbxLogger

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1872 · prototype

```
UnFbx::FFbxLogger::~FFbxLogger()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127975)

<a id="sym-1139333"></a>

## UnFbx::FFbxLoggerSetter::FFbxLoggerSetter

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1895 · function

```
UnFbx::FFbxLoggerSetter::FFbxLoggerSetter(FFbxImporter * InImpoter,bool ShowLogMessageOnlyIfError=false)
```

AST · строки 1895–1910

```
1896 Инициализирует — : Importer(InImpoter)
1899 Если (Importer->Logger == NULL)
1901   Записывает в Logger.ShowLogMessageOnlyIfError значение ShowLogMessageOnlyIfError
1902   Вызывает Importer->SetLogger(&Logger)
1904 Иначе
1908   Записывает в Importer значение NULL
```

<a id="sym-1139334"></a>

## UnFbx::FFbxLoggerSetter::~FFbxLoggerSetter

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1912 · function

```
UnFbx::FFbxLoggerSetter::~FFbxLoggerSetter()
```

AST · строки 1912–1918

```
1914 Если (Importer)
1916   Вызывает Importer->ClearLogger()
```

<a id="sym-1139335"></a>

## UnFbx::FFbxScopedOperation::FFbxScopedOperation

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1924 · prototype

```
UnFbx::FFbxScopedOperation::FFbxScopedOperation(FFbxImporter * FbxImporter)
```

[Разбор связанной реализации](symbols-1128.md#sym-1127976)

<a id="sym-1139336"></a>

## UnFbx::FFbxScopedOperation::~FFbxScopedOperation

Source/Editor/UnrealEd/Public/FbxImporter.h, строка 1925 · prototype

```
UnFbx::FFbxScopedOperation::~FFbxScopedOperation()
```

[Разбор связанной реализации](symbols-1128.md#sym-1127977)

<a id="sym-1139337"></a>

## FbxMeshUtils::ImportStaticMeshLOD

Source/Editor/UnrealEd/Public/FbxMeshUtils.h, строка 23 · prototype

```
bool FbxMeshUtils::ImportStaticMeshLOD(UStaticMesh * BaseStaticMesh,const FString & Filename,int32 LODLevel,bool bAsync)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128590)

Комментарий исходника

```
Imports a mesh LOD to the given static mesh

@param BaseStaticMesh	The static mesh to import the LOD to
@param Filename			The filename of the FBX file containing the LOD
@param LODLevel			The level of the lod to import
@return					Whether or not the import succeeded
```

<a id="sym-1139338"></a>

## FbxMeshUtils::ImportStaticMeshHiResSourceModel

Source/Editor/UnrealEd/Public/FbxMeshUtils.h, строка 32 · prototype

```
bool FbxMeshUtils::ImportStaticMeshHiResSourceModel(UStaticMesh * BaseStaticMesh,const FString & Filename,bool bAsync)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128593)

Комментарий исходника

```
Imports a mesh as the high res source model of the given static mesh

@param BaseStaticMesh	The static mesh to import the high res source model to
@param Filename			The filename of the FBX file containing the mesh
@return					Whether or not the import succeeded
```

<a id="sym-1139339"></a>

## FbxMeshUtils::ImportSkeletalMeshLOD

Source/Editor/UnrealEd/Public/FbxMeshUtils.h, строка 42 · prototype

```
bool FbxMeshUtils::ImportSkeletalMeshLOD(USkeletalMesh * Mesh,const FString & Filename,int32 LODLevel,bool bAsync)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128596)

Комментарий исходника

```
Imports a skeletal mesh LOD to the given skeletal mesh

@param Mesh				The skeletal mesh to import the LOD to
@param Filename			The filename of the FBX file containing the LOD
@param LODLevel			The level of the lod to import
@return					Whether or not the import succeeded
```

<a id="sym-1139340"></a>

## FbxMeshUtils::ImportMeshLODDialog

Source/Editor/UnrealEd/Public/FbxMeshUtils.h, строка 52 · prototype

```
TFuture<bool> FbxMeshUtils::ImportMeshLODDialog(UObject * Mesh,int32 LODLevel,bool bNotifyCB=true,bool bReimportWithNewFile=false)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128603)

Комментарий исходника

```
Imports a mesh LOD to the given mesh
Opens file dialog to do so!

@param Mesh				The mesh to import the LOD to
@param LODLevel			The level of the lod to import
@return					Whether or not the import succeeded
```

<a id="sym-1139341"></a>

## FbxMeshUtils::ImportStaticMeshHiResSourceModelDialog

Source/Editor/UnrealEd/Public/FbxMeshUtils.h, строка 61 · prototype

```
bool FbxMeshUtils::ImportStaticMeshHiResSourceModelDialog(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128606)

Комментарий исходника

```
Imports a mesh as the high res source model of the given mesh
Opens file dialog to do so!

@param Mesh				The mesh to import the high res mesh to
@return					Whether or not the import succeeded
```

<a id="sym-1139342"></a>

## FbxMeshUtils::RemoveStaticMeshHiRes

Source/Editor/UnrealEd/Public/FbxMeshUtils.h, строка 69 · prototype

```
bool FbxMeshUtils::RemoveStaticMeshHiRes(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128607)

Комментарий исходника

```
Remove the nanite data for the specified staticmesh

@param Mesh				The mesh to import the high res mesh to
@return					Whether or not the import succeeded
```

<a id="sym-1139343"></a>

## FbxMeshUtils::SetImportOption

Source/Editor/UnrealEd/Public/FbxMeshUtils.h, строка 76 · prototype

```
void FbxMeshUtils::SetImportOption(UFbxImportUI * ImportUI)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128608)

Комментарий исходника

```
Sets import option before importing

@param ImportUI			The importUI you'd like to apply to
```

<a id="sym-1139344"></a>

## FPluginTemplateDescription::CustomizeDescriptorBeforeCreation

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 55 · function

```
void FPluginTemplateDescription::CustomizeDescriptorBeforeCreation(FPluginDescriptor & Descriptor)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1139345"></a>

## FPluginTemplateDescription::OnPluginCreated

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 58 · function

```
void FPluginTemplateDescription::OnPluginCreated(TSharedPtr<IPlugin> NewPlugin)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1139346"></a>

## FPluginTemplateDescription::ValidatePathForPlugin

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 61 · function

```
bool FPluginTemplateDescription::ValidatePathForPlugin(const FString & ProposedAbsolutePluginPath,FText & OutErrorMessage)
```

AST · строки 61–65

```
63 Записывает в OutErrorMessage значение FText::GetEmpty()
64 Возвращает true
```

<a id="sym-1139347"></a>

## FPluginTemplateDescription::UpdatePathWhenTemplateSelected

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 68 · function

```
void FPluginTemplateDescription::UpdatePathWhenTemplateSelected(FString & InOutPath)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1139348"></a>

## FPluginTemplateDescription::UpdatePathWhenTemplateUnselected

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 71 · function

```
void FPluginTemplateDescription::UpdatePathWhenTemplateUnselected(FString & InOutPath)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1139349"></a>

## FPluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 74 · function

```
void FPluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected(FText & OutPluginNameText)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1139350"></a>

## FPluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 77 · function

```
void FPluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected(FText & OutPluginNameText)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1139351"></a>

## FPluginTemplateDescription::FPluginTemplateDescription

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 80 · function

```
FPluginTemplateDescription::FPluginTemplateDescription(FText InName,FText InDescription,FString InOnDiskPath,bool InCanContainContent,EHostType::Type InModuleDescriptorType,ELoadingPhase::Type InLoadingPhase=ELoadingPhase::Default,bool InSupportsContentOnlyProjects=true,FString InPostCreatePythonScriptPath=FString (),FString InPostCreatePythonScriptArguments=FString ())
```

AST · строки 80–91

```
81 Инициализирует — : Name(InName) , Description(InDescription) , OnDiskPath(InOnDiskPath) , bCanContainContent(InCanContainContent) , ModuleDescriptorType(InModuleDescriptorType) , LoadingPhase(InLoadingPhase) , bSupportsContentOnlyProjects(InSupportsContentOnlyProjects) , PostCreatePythonScriptPath(InPostCreatePythonScriptPath) , PostCreatePythonScriptArguments(InPostCreatePythonScriptArguments)
90 Пустое тело функции.
```

<a id="sym-1139352"></a>

## FPluginTemplateDescription::~FPluginTemplateDescription

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 93 · prototype

```
FPluginTemplateDescription::~FPluginTemplateDescription()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139353"></a>

## FPluginEditorExtension::~FPluginEditorExtension

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 107 · prototype

```
FPluginEditorExtension::~FPluginEditorExtension()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139354"></a>

## FPluginEditorExtension::CommitEdits

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 108 · prototype

```
void FPluginEditorExtension::CommitEdits(FPluginDescriptor & Descriptor)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139355"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 112 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedPtr<FPluginEditorExtension>,FOnPluginBeingEdited,FPluginEditingContext &,IDetailLayoutBuilder &)
```

Явное объявление · строки 112–112

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<FPluginEditorExtension>,FOnPluginBeingEdited,FPluginEditingContext &,IDetailLayoutBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1139356"></a>

## IPluginsEditorFeature::RegisterPluginTemplate

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 127 · prototype

```
void IPluginsEditorFeature::RegisterPluginTemplate(TSharedRef<FPluginTemplateDescription> Template)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139357"></a>

## IPluginsEditorFeature::UnregisterPluginTemplate

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 132 · prototype

```
void IPluginsEditorFeature::UnregisterPluginTemplate(TSharedRef<FPluginTemplateDescription> Template)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139358"></a>

## IPluginsEditorFeature::RegisterPluginEditorExtension

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 137 · prototype

```
FPluginEditorExtensionHandle IPluginsEditorFeature::RegisterPluginEditorExtension(FOnPluginBeingEdited Extension)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139359"></a>

## IPluginsEditorFeature::UnregisterPluginEditorExtension

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 142 · prototype

```
void IPluginsEditorFeature::UnregisterPluginEditorExtension(FPluginEditorExtensionHandle ExtensionHandle)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139360"></a>

## IPluginsEditorFeature::GetAddedPluginTemplates

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 147 · prototype

```
const TArray<TSharedRef<FPluginTemplateDescription>> & IPluginsEditorFeature::GetAddedPluginTemplates() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139361"></a>

## IPluginsEditorFeature::GetDefaultPluginTemplates

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 152 · function

```
const TArray<TSharedRef<FPluginTemplateDescription>> & IPluginsEditorFeature::GetDefaultPluginTemplates() const
```

Границы Ctags · строки 152–156

```
154 Объявляет — static const TArray<TSharedRef<FPluginTemplateDescription>> EmptyResult;
155 Возвращает EmptyResult
```

<a id="sym-1139362"></a>

## IPluginsEditorFeature::OpenPluginEditor

Source/Editor/UnrealEd/Public/Features/IPluginsEditorFeature.h, строка 161 · prototype

```
void IPluginsEditorFeature::OpenPluginEditor(TSharedRef<IPlugin> PluginToEdit,TSharedPtr<SWidget> ParentWidget,FSimpleDelegate OnEditCommitted)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139363"></a>

## FFeedbackContextEditor::FFeedbackContextEditor

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 37 · prototype

```
FFeedbackContextEditor::FFeedbackContextEditor()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128640)

<a id="sym-1139364"></a>

## FFeedbackContextEditor::StartSlowTask

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 39 · prototype

```
void FFeedbackContextEditor::StartSlowTask(const FText & Task,bool bShowCancelButton=false)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128642)

<a id="sym-1139365"></a>

## FFeedbackContextEditor::FinalizeSlowTask

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 40 · prototype

```
void FFeedbackContextEditor::FinalizeSlowTask()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128643)

<a id="sym-1139366"></a>

## FFeedbackContextEditor::ProgressReported

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 41 · prototype

```
void FFeedbackContextEditor::ProgressReported(const float TotalProgressInterp,FText DisplayMessage)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128644)

<a id="sym-1139367"></a>

## FFeedbackContextEditor::IsPlayingInEditor

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 42 · prototype

```
bool FFeedbackContextEditor::IsPlayingInEditor() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128649)

<a id="sym-1139368"></a>

## FFeedbackContextEditor::SetContext

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 44 · function

```
void FFeedbackContextEditor::SetContext(FContextSupplier * InSupplier)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1139369"></a>

## FFeedbackContextEditor::ReceivedUserCancel

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 51 · prototype

```
bool FFeedbackContextEditor::ReceivedUserCancel()
```

Комментарий исходника

```
Whether or not the user has canceled out of the progress dialog 
(i.e. the ongoing slow task or the last one that ran).
The user cancel flag is reset when starting a new root slow task.
```

<a id="sym-1139370"></a>

## FFeedbackContextEditor::OnUserCancel

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 53 · prototype

```
void FFeedbackContextEditor::OnUserCancel()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128646)

<a id="sym-1139371"></a>

## FFeedbackContextEditor::YesNof

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 55 · function

```
bool FFeedbackContextEditor::YesNof(const FText & Question)
```

AST · строки 55–58

```
57 Возвращает EAppReturnType::Yes == FMessageDialog::Open( EAppMsgType::YesNo, Question )
```

<a id="sym-1139372"></a>

## FFeedbackContextEditor::ShowBuildProgressWindow

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 64 · prototype

```
TWeakPtr<class SBuildProgressWidget> FFeedbackContextEditor::ShowBuildProgressWindow()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128647)

Комментарий исходника

```
Show the Build Progress Window 
@return Handle to the Build Progress Widget created
```

<a id="sym-1139373"></a>

## FFeedbackContextEditor::CloseBuildProgressWindow

Source/Editor/UnrealEd/Public/FeedbackContextEditor.h, строка 67 · prototype

```
void FFeedbackContextEditor::CloseBuildProgressWindow()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128648)

Комментарий исходника

```
Close the Build Progress Window
```

<a id="sym-1139374"></a>

## UEditorLoadingAndSavingUtils::NewBlankMap

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 45 · prototype

```
UWorld * UEditorLoadingAndSavingUtils::NewBlankMap(bool bSaveExistingMap)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128788)

<a id="sym-1139375"></a>

## UEditorLoadingAndSavingUtils::NewMapFromTemplate

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 48 · prototype

```
UWorld * UEditorLoadingAndSavingUtils::NewMapFromTemplate(const FString & PathToTemplateLevel,bool bSaveExistingMap)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128789)

<a id="sym-1139376"></a>

## UEditorLoadingAndSavingUtils::LoadMapWithDialog

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 55 · prototype

```
UWorld * UEditorLoadingAndSavingUtils::LoadMapWithDialog()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128790)

Комментарий исходника

```
Prompts the user to save the current map if necessary, the presents a load dialog and
loads a new map if selected by the user.
```

<a id="sym-1139377"></a>

## UEditorLoadingAndSavingUtils::LoadMap

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 64 · prototype

```
UWorld * UEditorLoadingAndSavingUtils::LoadMap(const FString & Filename)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128786)

Комментарий исходника

```
Loads the specified map.  Does not prompt the user to save the current map.

@param	Filename		Level package filename, including path.
@return					true if the map was loaded successfully.
```

<a id="sym-1139378"></a>

## UEditorLoadingAndSavingUtils::SaveMap

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 75 · prototype

```
bool UEditorLoadingAndSavingUtils::SaveMap(UWorld * World,const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128787)

Комментарий исходника

```
Saves the specified map, returning true on success.

@param	World			The world to save.
@param	AssetPath		The valid content directory path and name for the asset.  E.g "/Game/MyMap"

@return					true if the map was saved successfully.
```

<a id="sym-1139379"></a>

## UEditorLoadingAndSavingUtils::SavePackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 86 · prototype

```
bool UEditorLoadingAndSavingUtils::SavePackages(const TArray<UPackage * > & PackagesToSave,bool bOnlyDirty)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128797)

Комментарий исходника

```
Save all packages.
Assume all dirty packages should be saved and check out from source control (if enabled).

@param		PackagesToSave				The list of packages to save.  Both map and content packages are supported
@param		bCheckDirty					If true, only packages that are dirty in PackagesToSave will be saved
@return									true on success, false on fail.
```

<a id="sym-1139380"></a>

## UEditorLoadingAndSavingUtils::SavePackagesWithDialog

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 97 · prototype

```
bool UEditorLoadingAndSavingUtils::SavePackagesWithDialog(const TArray<UPackage * > & PackagesToSave,bool bOnlyDirty)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128798)

Комментарий исходника

```
Save all packages. Optionally prompting the user to select which packages to save.
Prompt the user to select which dirty packages to save and check them out from source control (if enabled).

@param		PackagesToSave				The list of packages to save.  Both map and content packages are supported
@param		bCheckDirty					If true, only packages that are dirty in PackagesToSave will be saved
@return									true on success, false on fail.
```

<a id="sym-1139381"></a>

## UEditorLoadingAndSavingUtils::SaveDirtyPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 108 · prototype

```
bool UEditorLoadingAndSavingUtils::SaveDirtyPackages(const bool bSaveMapPackages,const bool bSaveContentPackages)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128799)

Комментарий исходника

```
Looks at all currently loaded packages and saves them if their "bDirty" flag is set.
Assume all dirty packages should be saved and check out from source control (if enabled).

@param	bSaveMapPackages			true if map packages should be saved
@param	bSaveContentPackages		true if we should save content packages.
@return								true on success, false on fail.
```

<a id="sym-1139382"></a>

## UEditorLoadingAndSavingUtils::SaveDirtyPackagesWithDialog

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 120 · prototype

```
bool UEditorLoadingAndSavingUtils::SaveDirtyPackagesWithDialog(const bool bSaveMapPackages,const bool bSaveContentPackages)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128800)

Комментарий исходника

```
Looks at all currently loaded packages and saves them if their "bDirty" flag is set.
Prompt the user to select which dirty packages to save and check them out from source control (if enabled).


@param	bSaveMapPackages			true if map packages should be saved
@param	bSaveContentPackages		true if we should save content packages.
@return								true on success, false on fail.
```

<a id="sym-1139383"></a>

## UEditorLoadingAndSavingUtils::SaveCurrentLevel

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 128 · prototype

```
bool UEditorLoadingAndSavingUtils::SaveCurrentLevel()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128801)

Комментарий исходника

```
Saves the active level, prompting the use for checkout if necessary.

@return	true on success, False on fail
```

<a id="sym-1139384"></a>

## UEditorLoadingAndSavingUtils::GetDirtyMapPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 136 · prototype

```
void UEditorLoadingAndSavingUtils::GetDirtyMapPackages(TArray<UPackage * > & OutDirtyPackages)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128802)

Комментарий исходника

```
Appends array with all currently dirty map packages.

@param OutDirtyPackages Array to append dirty packages to.
```

<a id="sym-1139385"></a>

## UEditorLoadingAndSavingUtils::GetDirtyContentPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 144 · prototype

```
void UEditorLoadingAndSavingUtils::GetDirtyContentPackages(TArray<UPackage * > & OutDirtyPackages)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128803)

Комментарий исходника

```
Appends array with all currently dirty content packages.

@param OutDirtyPackages Array to append dirty packages to.
```

<a id="sym-1139386"></a>

## UEditorLoadingAndSavingUtils::ImportScene

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 150 · prototype

```
void UEditorLoadingAndSavingUtils::ImportScene(const FString & Filename)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128804)

Комментарий исходника

```
Imports a file such as (FBX or obj) and spawns actors f into the current level
```

<a id="sym-1139387"></a>

## UEditorLoadingAndSavingUtils::ExportScene

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 157 · prototype

```
void UEditorLoadingAndSavingUtils::ExportScene(bool bExportSelectedActorsOnly)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128805)

Комментарий исходника

```
Exports the current scene
```

<a id="sym-1139388"></a>

## UEditorLoadingAndSavingUtils::UnloadPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 165 · prototype

```
void UEditorLoadingAndSavingUtils::UnloadPackages(const TArray<UPackage * > & PackagesToUnload,bool & bOutAnyPackagesUnloaded,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128806)

Комментарий исходника

```
Unloads a list of packages

@param PackagesToUnload Array of packages to unload.
```

<a id="sym-1139389"></a>

## UEditorLoadingAndSavingUtils::ReloadPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 176 · prototype

```
void UEditorLoadingAndSavingUtils::ReloadPackages(const TArray<UPackage * > & PackagesToReload,bool & bOutAnyPackagesReloaded,FText & OutErrorMessage,const EReloadPackagesInteractionMode InteractionMode=EReloadPackagesInteractionMode::Interactive)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128807)

Комментарий исходника

```
Helper function that attempts to reload the specified top-level packages.

@param	PackagesToReload		The list of packages that should be reloaded
@param	bOutAnyPackagesReloaded	True if the set of loaded packages was changed
@param	OutErrorMessage			An error message specifying any problems with reloading packages
@param	InteractionMode			Whether the function is allowed to ask the user questions (such as whether to reload dirty packages)
```

<a id="sym-1139390"></a>

## UEditorLoadingAndSavingUtils::FullyLoadPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 184 · prototype

```
void UEditorLoadingAndSavingUtils::FullyLoadPackages(const TArray<UPackage * > & Packages)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128808)

Комментарий исходника

```
Fully loads the given packages, so that UE no longer has a write lock on their on-disk files.

@param Packages Array of packages to fully load.
```

<a id="sym-1139391"></a>

## UEditorLoadingAndSavingUtils::FullyLoadAssets

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 192 · prototype

```
void UEditorLoadingAndSavingUtils::FullyLoadAssets(const TArray<UObject * > & Assets)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128809)

Комментарий исходника

```
Fully loads the given assets, so that UE no longer has a write lock on their on-disk files.

@param Assets Array of assets to fully load.
```

<a id="sym-1139392"></a>

## FEditorFileUtils::FShouldIgnorePackage::Default

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 206 · function

```
bool FEditorFileUtils::FShouldIgnorePackage::Default(UPackage *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 206–206

```
206 Возвращает false
```

<a id="sym-1139393"></a>

## FEditorFileUtils::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 217 · prototype

```
FEditorFileUtils::DECLARE_MULTICAST_DELEGATE(FOnLoadMapStart)
```

Явное объявление · строки 217–217

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoadMapStart). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1139394"></a>

## FEditorFileUtils::GetOnLoadMapStartDelegate

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 218 · prototype

```
FOnLoadMapStart & FEditorFileUtils::GetOnLoadMapStartDelegate()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128784)

<a id="sym-1139395"></a>

## FEditorFileUtils::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 220 · prototype

```
FEditorFileUtils::DECLARE_MULTICAST_DELEGATE_OneParam(FOnLoadMapEnd,const FString & Filename)
```

Явное объявление · строки 220–220

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoadMapEnd,const FString & Filename). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139396"></a>

## FEditorFileUtils::GetOnLoadMapEndDelegate

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 221 · prototype

```
FOnLoadMapEnd & FEditorFileUtils::GetOnLoadMapEndDelegate()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128785)

<a id="sym-1139397"></a>

## FEditorFileUtils::RegisterLevelFilename

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 225 · prototype

```
void FEditorFileUtils::RegisterLevelFilename(UObject * Object,const FString & NewLevelFilename)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128682)

Комментарий исходника

```
Sets the active level filename so that "Save" operates on this file and "SaveAs" must be used on others
```

<a id="sym-1139398"></a>

## FEditorFileUtils::ResetLevelFilenames

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 235 · prototype

```
void FEditorFileUtils::ResetLevelFilenames()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128734)

Комментарий исходника

```
Clears current level filename so that the user must SaveAs on next Save.
Called by NewMap() after the contents of the map are cleared.
Also called after loading a map template so that the template isn't overwritten.
```

<a id="sym-1139399"></a>

## FEditorFileUtils::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 240 · prototype

```
FEditorFileUtils::DECLARE_DELEGATE_OneParam(FOnLevelsChosen,const TArray<FAssetData> &)
```

Явное объявление · строки 240–240

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLevelsChosen,const TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139400"></a>

## FEditorFileUtils::DECLARE_DELEGATE

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 241 · prototype

```
FEditorFileUtils::DECLARE_DELEGATE(FOnLevelPickingCancelled)
```

Явное объявление · строки 241–241

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLevelPickingCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1139401"></a>

## FEditorFileUtils::OpenLevelPickingDialog

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 250 · prototype

```
void FEditorFileUtils::OpenLevelPickingDialog(const FOnLevelsChosen & OnLevelsChosen,const FOnLevelPickingCancelled & OnLevelPickingCancelled,bool bAllowMultipleSelection)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128719)

Комментарий исходника

```
Opens a non-modal dialog to allow the user to choose a level

@param	OnLevelsChosen				Delegate executed when one more more levels have been selected
@param	OnLevelPickingDialogClosed	Delegate executed when the level picking dialog is closed
@param	bAllowMultipleSelection		If true, more than one level can be chosen
```

<a id="sym-1139402"></a>

## FEditorFileUtils::IsValidMapFilename

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 256 · prototype

```
bool FEditorFileUtils::IsValidMapFilename(const FString & MapFilename,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128722)

Комментарий исходника

```
Returns true if the specified map filename is valid for loading or saving.
When returning false, OutErrorMessage is supplied with a display string describing the reason why the map name is invalid.
```

<a id="sym-1139403"></a>

## FEditorFileUtils::AttemptUnloadInactiveWorldPackage

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 262 · prototype

```
bool FEditorFileUtils::AttemptUnloadInactiveWorldPackage(UPackage * PackageToUnload,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128723)

Комментарий исходника

```
Unloads the specified package potentially containing an inactive world.
When returning false, OutErrorMessage is supplied with a display string describing the reason why the world could not be unloaded.
```

<a id="sym-1139404"></a>

## FEditorFileUtils::LoadMap

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 268 · prototype

```
bool FEditorFileUtils::LoadMap()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128724)

Комментарий исходника

```
Prompts the user to save the current map if necessary, the presents a load dialog and
loads a new map if selected by the user.
```

<a id="sym-1139405"></a>

## FEditorFileUtils::LoadMap

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 280 · prototype

```
bool FEditorFileUtils::LoadMap(const FString & Filename,bool LoadAsTemplate=false,const bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128732)

Комментарий исходника

```
Loads the specified map.  Does not prompt the user to save the current map.

@param	Filename		Map package filename, including path.

@param	LoadAsTemplate	Forces the map to load into an untitled outermost package
						preventing the map saving over the original file.
@param	bShowProgress	Whether to show a progress dialog as the map loads\
@return	true on success, false otherwise
```

<a id="sym-1139406"></a>

## FEditorFileUtils::SaveMap

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 293 · prototype

```
bool FEditorFileUtils::SaveMap(UWorld * World,const FString & Filename)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128733)

Комментарий исходника

```
Saves the specified map package, returning true on success.

@param	World			The world to save.
@param	Filename		Map package filename, including path.

@return					true if the map was saved successfully.
```

<a id="sym-1139407"></a>

## FEditorFileUtils::SaveLevel

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 304 · prototype

```
bool FEditorFileUtils::SaveLevel(ULevel * Level,const FString & DefaultFilename=TEXT (""),FString * OutSavedFilename=nullptr)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128748)

Комментарий исходника

```
Saves the specified level.  SaveAs is performed as necessary.

@param	Level				The level to be saved.
@param	DefaultFilename		File name to use for this level if it doesn't have one yet (or empty string to prompt)
@param	OutSavedFilename	When returning true, this string will be set to the filename of the saved level.

@return				true if the level was saved.
```

<a id="sym-1139408"></a>

## FEditorFileUtils::SaveMapDataPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 314 · prototype

```
bool FEditorFileUtils::SaveMapDataPackages(UWorld * World,bool bCheckDirty)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128747)

Комментарий исходника

```
Saves packages which contain map data but are not map packages themselves. 

@param	World				The world map data packages to be saved.
@param	bCheckDirty			If true, only packages that are dirty will be saved.

@return				true if the data packages were saved.
```

<a id="sym-1139409"></a>

## FEditorFileUtils::SaveAssetsAs

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 322 · prototype

```
void FEditorFileUtils::SaveAssetsAs(const TArray<UObject * > & Assets,TArray<UObject * > & OutSavedAssets)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128698)

Комментарий исходника

```
Does a SaveAs for the specified assets.

@param Assets The collection of assets to save.
@param SavedAssets The collection of corresponding saved assets (contains original asset if not resaved).
```

<a id="sym-1139410"></a>

## FEditorFileUtils::SaveLevelAs

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 331 · prototype

```
bool FEditorFileUtils::SaveLevelAs(ULevel * Level,FString * OutSavedFilename=nullptr)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128699)

Комментарий исходника

```
Does a saveAs for the specified level.

@param	Level				The Level to be SaveAs'd.
@param	OutSavedFilename	When returning true, this string will be set to the filename of the saved level.
@return						true if the world was saved.
```

<a id="sym-1139411"></a>

## FEditorFileUtils::GetAutoSaveFilename

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 341 · prototype

```
FString FEditorFileUtils::GetAutoSaveFilename(UPackage * const Package,const FString & AbsoluteAutosaveDir,const int32 AutoSaveIndex,const FString & PackageExt)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128693)

Комментарий исходника

```
Get the autosave filename for the given package.

@param	Package						Package to get the autosave filename for.
@param	AbsoluteAutosaveDir			Autosave directory.
@param	AutosaveIndex				Integer prepended to autosave filenames.
@param	PackageExt					Extension to use for the given package. Note: This must include the dot.
```

<a id="sym-1139412"></a>

## FEditorFileUtils::AutosaveMap

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 351 · prototype

```
bool FEditorFileUtils::AutosaveMap(const FString & AbsoluteAutosaveDir,const int32 AutosaveIndex,const bool bForceIfNotInList,const TSet<TWeakObjectPtr<UPackage>,TWeakObjectPtrSetKeyFuncs<TWeakObjectPtr<UPackage>>> & DirtyPackagesForAutoSave)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128735)

Комментарий исходника

```
Saves all levels to the specified directory.

@param	AbsoluteAutosaveDir			Autosave directory.
@param	AutosaveIndex				Integer prepended to autosave filenames..
@param	bForceIfNotInList			Should the save be forced if the package is dirty, but not in DirtyPackagesForAutoSave?
@param	DirtyPackagesForAutoSave	A set of packages that are considered by the auto-save system to be dirty, you should check this to see if a package needs saving
```

<a id="sym-1139413"></a>

## FEditorFileUtils::AutosaveMapEx

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 361 · prototype

```
EAutosaveContentPackagesResult::Type FEditorFileUtils::AutosaveMapEx(const FString & AbsoluteAutosaveDir,const int32 AutosaveIndex,const bool bForceIfNotInList,const TSet<TWeakObjectPtr<UPackage>,TWeakObjectPtrSetKeyFuncs<TWeakObjectPtr<UPackage>>> & DirtyPackagesForAutoSave)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128736)

Комментарий исходника

```
Saves all levels to the specified directory.

@param	AbsoluteAutosaveDir			Autosave directory.
@param	AutosaveIndex				Integer prepended to autosave filenames..
@param	bForceIfNotInList			Should the save be forced if the package is dirty, but not in DirtyPackagesForAutoSave?
@param	DirtyPackagesForAutoSave	A set of packages that are considered by the auto-save system to be dirty, you should check this to see if a package needs saving
```

<a id="sym-1139414"></a>

## FEditorFileUtils::AutosaveContentPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 373 · prototype

```
bool FEditorFileUtils::AutosaveContentPackages(const FString & AbsoluteAutosaveDir,const int32 AutosaveIndex,const bool bForceIfNotInList,const TSet<TWeakObjectPtr<UPackage>,TWeakObjectPtrSetKeyFuncs<TWeakObjectPtr<UPackage>>> & DirtyPackagesForAutoSave)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128737)

Комментарий исходника

```
Saves all asset packages to the specified directory.

@param	AbsoluteAutosaveDir			Autosave directory.
@param	AutosaveIndex				Integer prepended to autosave filenames.
@param	bForceIfNotInList			Should the save be forced if the package is dirty, but not in DirtyPackagesForAutoSave?
@param	DirtyPackagesForAutoSave	A set of packages that are considered by the auto-save system to be dirty, you should check this to see if a package needs saving

@return	true if one or more packages were autosaved; false otherwise
```

<a id="sym-1139415"></a>

## FEditorFileUtils::AutosaveContentPackagesEx

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 385 · prototype

```
EAutosaveContentPackagesResult::Type FEditorFileUtils::AutosaveContentPackagesEx(const FString & AbsoluteAutosaveDir,const int32 AutosaveIndex,const bool bForceIfNotInList,const TSet<TWeakObjectPtr<UPackage>,TWeakObjectPtrSetKeyFuncs<TWeakObjectPtr<UPackage>>> & DirtyPackagesForAutoSave)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128738)

Комментарий исходника

```
Saves all asset packages to the specified directory.

@param	AbsoluteAutosaveDir			Autosave directory.
@param	AutosaveIndex				Integer prepended to autosave filenames.
@param	bForceIfNotInList			Should the save be forced if the package is dirty, but not in DirtyPackagesForAutoSave?
@param	DirtyPackagesForAutoSave	A set of packages that are considered by the auto-save system to be dirty, you should check this to see if a package needs saving

@return	Success if saved at least one faile. NothingToDo if there was nothing to save. Failure on at least one auto-save failure.
```

<a id="sym-1139416"></a>

## FEditorFileUtils::SaveDirtyPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 401 · prototype

```
bool FEditorFileUtils::SaveDirtyPackages(const bool bPromptUserToSave,const bool bSaveMapPackages,const bool bSaveContentPackages,const bool bFastSave=false,const bool bNotifyNoPackagesSaved=false,const bool bCanBeDeclined=true,bool * bOutPackagesNeededSaving=NULL,const FShouldIgnorePackageFunctionRef & ShouldIgnorePackageFunction=FShouldIgnorePackage::Default,bool bSkipExternalObjectSave=false)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128749)

Комментарий исходника

```
Looks at all currently loaded packages and saves them if their "bDirty" flag is set, optionally prompting the user to select which packages to save)

@param	bPromptUserToSave			true if we should prompt the user to save dirty packages we found. false to assume all dirty packages should be saved.  Regardless of this setting the user will be prompted for checkout(if needed) unless bFastSave is set
@param	bSaveMapPackages			true if map packages should be saved
@param	bSaveContentPackages		true if we should save content packages. 
@param	bFastSave					true if we should do a fast save. (I.E dont prompt the user to save, dont prompt for checkout, and only save packages that are currently writable).  Note: Still prompts for SaveAs if a package needs a filename
@param	bNotifyNoPackagesSaved		true if a notification should be displayed when no packages need to be saved.
@param	bCanBeDeclined				true if the user prompt should contain a "Don't Save" button in addition to "Cancel", which won't result in a failure return code.
@param	bOutPackagesNeededSaving	when not NULL, will be set to true if there was any work to be done, and false otherwise.
@param	ShouldIgnorePackageFunction callback that allows filtering if package should be saved or not.
@param	bSkipExternalObjectSave		true if saved package should skip saving their own external packages.
@return								true on success, false on fail.
```

<a id="sym-1139417"></a>

## FEditorFileUtils::SaveDirtyContentPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 413 · prototype

```
bool FEditorFileUtils::SaveDirtyContentPackages(TArray<UClass * > & SaveContentClasses,const bool bPromptUserToSave,const bool bFastSave=false,const bool bNotifyNoPackagesSaved=false,const bool bCanBeDeclined=true)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128750)

Комментарий исходника

```
Looks at all currently loaded packages and saves them if their "bDirty" flag is set and they include specified clasees, optionally prompting the user to select which packages to save)

@param	SaveContentClasses			save only specified classes or children classes
@param	bPromptUserToSave			true if we should prompt the user to save dirty packages we found. false to assume all dirty packages should be saved.  Regardless of this setting the user will be prompted for checkout(if needed) unless bFastSave is set
@param	bFastSave					true if we should do a fast save. (I.E dont prompt the user to save, dont prompt for checkout, and only save packages that are currently writable).  Note: Still prompts for SaveAs if a package needs a filename
@param	bNotifyNoPackagesSaved		true if a notification should be displayed when no packages need to be saved.
@param	bCanBeDeclined				true if the user prompt should contain a "Don't Save" button in addition to "Cancel", which won't result in a failure return code.
@return								true on success, false on fail.
```

<a id="sym-1139418"></a>

## FEditorFileUtils::HasDirtyWorldPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 420 · prototype

```
bool FEditorFileUtils::HasDirtyWorldPackages(const FShouldIgnorePackageFunctionRef & ShouldIgnorePackageFunction=FShouldIgnorePackage::Default)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128772)

Комментарий исходника

```
Returns true if there currently are any dirty world packages.

@param ShouldIgnorePackageFunction Allows filtering out some dirty packages.
```

<a id="sym-1139419"></a>

## FEditorFileUtils::GetDirtyWorldPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 428 · prototype

```
void FEditorFileUtils::GetDirtyWorldPackages(TArray<UPackage * > & OutDirtyPackages,const FShouldIgnorePackageFunctionRef & ShouldIgnorePackageFunction=FShouldIgnorePackage::Default)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128774)

Комментарий исходника

```
Appends array with all currently dirty world packages.

@param OutDirtyPackages Array to append dirty packages to.
@param ShouldIgnorePackageFunction Allows filtering out some dirty packages.
```

<a id="sym-1139420"></a>

## FEditorFileUtils::HasDirtyContentPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 435 · prototype

```
bool FEditorFileUtils::HasDirtyContentPackages(const FShouldIgnorePackageFunctionRef & ShouldIgnorePackageFunction=FShouldIgnorePackage::Default)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128777)

Комментарий исходника

```
Returns true if there currently are any dirty content packages.

@param ShouldIgnorePackageFunction Allows filtering out some dirty packages.
```

<a id="sym-1139421"></a>

## FEditorFileUtils::GetDirtyContentPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 443 · prototype

```
void FEditorFileUtils::GetDirtyContentPackages(TArray<UPackage * > & OutDirtyPackages,const FShouldIgnorePackageFunctionRef & ShouldIgnorePackageFunction=FShouldIgnorePackage::Default)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128779)

Комментарий исходника

```
Appends array with all currently dirty content packages.

@param OutDirtyPackages Array to append dirty packages to.
@param ShouldIgnorePackageFunction Allows filtering out some dirty packages.
```

<a id="sym-1139422"></a>

## FEditorFileUtils::HasDirtyPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 450 · prototype

```
bool FEditorFileUtils::HasDirtyPackages(const FShouldIgnorePackageFunctionRef & ShouldIgnorePackageFunction=FShouldIgnorePackage::Default)
```

Комментарий исходника

```
Returns true if there currently are any dirty packages.

@param ShouldIgnorePackageFunction Allows filtering out some dirty packages.
```

<a id="sym-1139423"></a>

## FEditorFileUtils::GetDirtyPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 458 · prototype

```
void FEditorFileUtils::GetDirtyPackages(TArray<UPackage * > & OutDirtyPackages,const FShouldIgnorePackageFunctionRef & ShouldIgnorePackageFunction=FShouldIgnorePackage::Default)
```

Комментарий исходника

```
Appends array with all currently dirty packages

@param OutDirtyPackages Array to append dirty packages to.
@param ShouldIgnorePackageFunction Allows filtering out some dirty packages.
```

<a id="sym-1139424"></a>

## FEditorFileUtils::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 460 · prototype

```
FEditorFileUtils::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPrepareWorldsForExplicitSave,TArray<UWorld * > Worlds)
```

Явное объявление · строки 460–460

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPrepareWorldsForExplicitSave,TArray<UWorld * > Worlds). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139425"></a>

## FEditorFileUtils::PrepareWorldsForExplicitSave

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 471 · prototype

```
void FEditorFileUtils::PrepareWorldsForExplicitSave(TArray<UWorld * > Worlds)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128751)

Комментарий исходника

```
Broadcasts the OnPrepareWorldsForExplicitSave event to allow validation and changes to worlds before they're saved.
Used for Editor triggered explicit saves caused by user input such as ctrl+s, or clicking the save button.
Changes to worlds include dirtying the world itself or affecting its ExternalActors through Adds/Removes/Edits.


@param Worlds A list of the worlds that will be broadcasted.
```

<a id="sym-1139426"></a>

## FEditorFileUtils::SaveCurrentLevel

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 478 · prototype

```
bool FEditorFileUtils::SaveCurrentLevel()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128752)

Комментарий исходника

```
Saves the active level, prompting the use for checkout if necessary.

@return	true on success, False on fail
```

<a id="sym-1139427"></a>

## FEditorFileUtils::FPromptForCheckoutAndSaveParams::FPromptForCheckoutAndSaveParams

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 492 · function

```
FEditorFileUtils::FPromptForCheckoutAndSaveParams::FPromptForCheckoutAndSaveParams()
```

AST · строки 492–495

```
493 Инициализирует — : Title(NSLOCTEXT("PackagesDialogModule", "PackagesDialogTitle", "Save Content")), Message(NSLOCTEXT("PackagesDialogModule", "PackagesDialogMessage", "Select Content to Save"))
495 Пустое тело функции.
```

<a id="sym-1139428"></a>

## FEditorFileUtils::PromptForCheckoutAndSave

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 530 · prototype

```
EPromptReturnCode FEditorFileUtils::PromptForCheckoutAndSave(const TArray<UPackage * > & PackagesToSave,FPromptForCheckoutAndSaveParams & InOutParams)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128754)

Комментарий исходника

```
Optionally prompts the user for which of the provided packages should be saved, and then additionally prompts the user to check-out any of
the provided packages which are under source control. If the user cancels their way out of either dialog, no packages are saved. It is possible the user
will be prompted again, if the saving process fails for any reason. In that case, the user will be prompted on a package-by-package basis, allowing them
to retry saving, skip trying to save the current package, or to again cancel out of the entire dialog. If the user skips saving a package that failed to save,
the package will be added to the optional OutFailedPackages array, and execution will continue. After all packages are saved (or not), the user is provided with
a warning about any packages that were writable on disk but not in source control, as well as a warning about which packages failed to save.

@param		PackagesToSave				The list of packages to save.  Both map and content packages are supported 
@param		bCheckDirty					If true, only packages that are dirty in PackagesToSave will be saved	
@param		bPromptToSave				If true the user will be prompted with a list of packages to save, otherwise all passed in packages are saved
@param		Title						If bPromptToSave true provides a dialog title
@param		Message						If bPromptToSave true provides a dialog message
@param		OutFailedPackages			[out] If specified, will be filled in with all of the packages that failed to save successfully
@param		bAlreadyCheckedOut			If true, the user will not be prompted with the source control dialog
@param		bCanBeDeclined				If true, offer a "Don't Save" option in addition to "Cancel", which will not result in a cancellation return code.

@return		An enum value signifying success, failure, user declined, or cancellation. If any packages at all failed to save during execution, the return code will be 
			failure, even if other packages successfully saved. If the user cancels at any point during any prompt, the return code will be cancellation, even though it
			is possible some packages have been successfully saved (if the cancel comes on a later package that can't be saved for some reason). If the user opts the "Don't
			Save" option on the dialog, the return code will indicate the user has declined out of the prompt. This way calling code can distinguish between a decline and a cancel
			and then proceed as planned, or abort its operation accordingly.
```

<a id="sym-1139429"></a>

## FEditorFileUtils::PromptForCheckoutAndSave

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 531 · prototype

```
EPromptReturnCode FEditorFileUtils::PromptForCheckoutAndSave(const TArray<UPackage * > & PackagesToSave,bool bCheckDirty,bool bPromptToSave,const FText & Title,const FText & Message,TArray<UPackage * > * OutFailedPackages=NULL,bool bAlreadyCheckedOut=false,bool bCanBeDeclined=true)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128757)

<a id="sym-1139430"></a>

## FEditorFileUtils::PromptForCheckoutAndSave

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 532 · prototype

```
EPromptReturnCode FEditorFileUtils::PromptForCheckoutAndSave(const TArray<UPackage * > & PackagesToSave,bool bCheckDirty,bool bPromptToSave,TArray<UPackage * > * OutFailedPackages=NULL,bool bAlreadyCheckedOut=false,bool bCanBeDeclined=true)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128758)

<a id="sym-1139431"></a>

## FEditorFileUtils::Import

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 541 · prototype

```
void FEditorFileUtils::Import()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128700)

Комментарий исходника

```
Presents the user with a file dialog for importing.
If the import is not a merge (bMerging is false), AskSaveChanges() is called first.
```

<a id="sym-1139432"></a>

## FEditorFileUtils::Import

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 542 · prototype

```
void FEditorFileUtils::Import(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128701)

<a id="sym-1139433"></a>

## FEditorFileUtils::Export

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 543 · prototype

```
void FEditorFileUtils::Export(bool bExportSelectedActorsOnly)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128702)

<a id="sym-1139434"></a>

## FEditorFileUtils::PromptToCheckoutPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 562 · prototype

```
bool FEditorFileUtils::PromptToCheckoutPackages(bool bCheckDirty,const TArray<UPackage * > & PackagesToCheckOut,TArray<UPackage * > * OutPackagesCheckedOutOrMadeWritable=NULL,TArray<UPackage * > * OutPackagesNotNeedingCheckout=NULL,const bool bPromptingAfterModify=false,const bool bAllowSkip=false)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128706)

Комментарий исходника

```
Prompt the user with a check-box dialog allowing them to check out the provided packages
from source control, if desired

@param	bCheckDirty								If true, non-dirty packages won't be added to the dialog
@param	PackagesToCheckOut						Reference to array of packages to prompt the user with for possible check out
@param	OutPackagesCheckedOutOrMadeWritable		If not NULL, this array will be populated with packages that the user selected to check out or make writable.
@param	OutPackagesNotNeedingCheckout			If not NULL, this array will be populated with packages that the user was not prompted about and do not need to be checked out to save.  Useful for saving packages even if the user canceled the checkout dialog.
@param	bPromptingAfterModify					If true, we are prompting the user after an object has been modified, which changes the cancel button to "Ask me later".
@param	bAllowSkip								If true, user can skip the checkout / make writable.

@return	true if the user did not cancel out of the dialog and has potentially checked out some files
		(or if there is no source control integration); false if the user cancelled the dialog
```

<a id="sym-1139435"></a>

## FEditorFileUtils::CheckoutPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 574 · prototype

```
ECommandResult::Type FEditorFileUtils::CheckoutPackages(const TArray<UPackage * > & PkgsToCheckOut,TArray<UPackage * > * OutPackagesCheckedOut=NULL,const bool bErrorIfAlreadyCheckedOut=true,const bool bConfirmPackageBranchCheckOutStatus=true)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128709)

Комментарий исходника

```
Check out the specified packages from source control and report any errors while checking out

@param	PkgsToCheckOut							Reference to array of packages to check out 
@param	OutPackagesCheckedOut					If not NULL, this array will be populated with packages that were checked out.
@param	bErrorIfAlreadyCheckedOut				true to consider being unable to checkout a package because it is already checked out an error, false to allow this without error
@param	bConfirmPackageBranchCheckOutStatus		true to prompt user on whether a package that is checked out or modified in another branch should be checked out, false to silently attempt check out.

@return	true if all the packages were checked out successfully
```

<a id="sym-1139436"></a>

## FEditorFileUtils::CheckoutPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 585 · prototype

```
ECommandResult::Type FEditorFileUtils::CheckoutPackages(const TArray<FString> & PkgsToCheckOut,TArray<FString> * OutPackagesCheckedOut=NULL,const bool bErrorIfAlreadyCheckedOut=true)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128715)

Комментарий исходника

```
Check out the specified packages from source control and report any errors while checking out

@param	PkgsToCheckOut							Reference to array of package names to check out
@param	OutPackagesCheckedOut					If not NULL, this array will be populated with packages that were checked out.
@param	bErrorIfAlreadyCheckedOut				true to consider being unable to checkout a package because it is already checked out an error, false to allow this without error

@return	the result of the check out operation
```

<a id="sym-1139437"></a>

## FEditorFileUtils::PromptToCheckoutLevels

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 600 · prototype

```
bool FEditorFileUtils::PromptToCheckoutLevels(bool bCheckDirty,const TArray<ULevel * > & SpecificLevelsToCheckOut,TArray<UPackage * > * OutPackagesNotNeedingCheckout=NULL)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128717)

Комментарий исходника

```
Prompt the user with a check-box dialog allowing them to check out relevant level packages 
from source control

@param	bCheckDirty					If true, non-dirty packages won't be added to the dialog
@param	SpecificLevelsToCheckOut	If specified, only the provided levels' packages will display in the
									dialog if they are under source control; If nothing is specified, all levels
									referenced by GWorld whose packages are under source control will be displayed
@param	OutPackagesNotNeedingCheckout	If not null, this array will be populated with packages that the user was not prompted about and do not need to be checked out to save.  Useful for saving packages even if the user canceled the checkout dialog.

@return	true if the user did not cancel out of the dialog and has potentially checked out some files (or if there is
		no source control integration); false if the user cancelled the dialog
```

<a id="sym-1139438"></a>

## FEditorFileUtils::PromptToCheckoutLevels

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 613 · prototype

```
bool FEditorFileUtils::PromptToCheckoutLevels(bool bCheckDirty,ULevel * SpecificLevelToCheckOut)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128718)

Комментарий исходника

```
Overloaded version of PromptToCheckOutLevels which prompts the user with a check-box dialog allowing
them to check out the relevant level package if necessary

@param	bCheckDirty				If true, non-dirty packages won't be added to the dialog
@param	SpecificLevelToCheckOut	The level whose package will display in the dialog if it is
								under source control

@return	true if the user did not cancel out of the dialog and has potentially checked out some files (or if there is
		no source control integration); false if the user cancelled the dialog
```

<a id="sym-1139439"></a>

## FEditorFileUtils::LoadDefaultMapAtStartup

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 616 · prototype

```
void FEditorFileUtils::LoadDefaultMapAtStartup()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128761)

Комментарий исходника

```
Loads a simple example map
```

<a id="sym-1139440"></a>

## FEditorFileUtils::SaveWorlds

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 629 · prototype

```
bool FEditorFileUtils::SaveWorlds(UWorld * InWorld,const FString & RootPath,const TCHAR * Prefix,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128760)

Комментарий исходника

```
Save all packages corresponding to the specified world, with the option to override their path and also
apply a prefix.

@param   InWorld         The world to save (including its children)
@param	RootPath		Root Path override, replaces /Game/ in original name
@param	Prefix			Optional prefix for base filename, can be NULL
@param	OutFilenames	The file names of all successfully saved worlds will be added to this
@return					true if at least one level was saved.
						If bPIESaving, will be true is ALL worlds were saved.
```

<a id="sym-1139441"></a>

## FEditorFileUtils::IsLoadingStartupMap

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 632 · function

```
bool FEditorFileUtils::IsLoadingStartupMap()
```

AST · строки 632–632

```
632 Возвращает bIsLoadingDefaultStartupMap
```

<a id="sym-1139442"></a>

## FEditorFileUtils::ShouldSkipExternalObjectSave

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 635 · function

```
bool FEditorFileUtils::ShouldSkipExternalObjectSave()
```

AST · строки 635–635

```
635 Возвращает bSkipExternalObjectSave
```

<a id="sym-1139443"></a>

## FEditorFileUtils::GetFilterString

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 643 · prototype

```
FString FEditorFileUtils::GetFilterString(EFileInteraction Interaction)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128686)

Комментарий исходника

```
Returns a file filter string appropriate for a specific file interaction.

@param	Interaction		A file interaction to get a filter string for.
@return					A filter string.
```

<a id="sym-1139444"></a>

## FEditorFileUtils::FindAllPackageFiles

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 650 · prototype

```
void FEditorFileUtils::FindAllPackageFiles(TArray<FString> & OutPackages)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128762)

Комментарий исходника

```
Looks for package files in the known content paths on disk.

@param	OutPackages		All found package filenames.
```

<a id="sym-1139445"></a>

## FEditorFileUtils::FindAllSubmittablePackageFiles

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 658 · prototype

```
void FEditorFileUtils::FindAllSubmittablePackageFiles(TMap<FString,FSourceControlStatePtr> & OutPackages,const bool bIncludeMaps)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128763)

Комментарий исходника

```
Looks for source control submittable files in the known content paths on disk.

@param	OutPackages		All found package filenames and their source control state
@param	bIncludeMaps	If true, also adds maps to the list
```

<a id="sym-1139446"></a>

## FEditorFileUtils::FindAllSubmittableProjectFiles

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 665 · prototype

```
void FEditorFileUtils::FindAllSubmittableProjectFiles(TMap<FString,FSourceControlStatePtr> & OutProjectFiles)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128764)

Комментарий исходника

```
Looks for source control submittable non-package project files for the current project.

@param	OutProjectFiles	All found project filenames and their source control state.
```

<a id="sym-1139447"></a>

## FEditorFileUtils::FindAllConfigFiles

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 672 · prototype

```
void FEditorFileUtils::FindAllConfigFiles(TArray<FString> & OutConfigFiles)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128767)

Комментарий исходника

```
Looks for config files for the current project.

@param	OutConfigFiles	All found config filenames.
```

<a id="sym-1139448"></a>

## FEditorFileUtils::FindAllSubmittableConfigFiles

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 679 · prototype

```
void FEditorFileUtils::FindAllSubmittableConfigFiles(TMap<FString,FSourceControlStatePtr> & OutConfigFiles)
```

Комментарий исходника

```
Looks for source control submittable non-package config files for the current project.

@param	OutConfigFiles	All found config filenames and their source control state.
```

<a id="sym-1139449"></a>

## FEditorFileUtils::IsMapPackageAsset

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 687 · prototype

```
bool FEditorFileUtils::IsMapPackageAsset(const FString & ObjectPath)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128769)

Комментарий исходника

```
Helper function used to decide whether a package name is a map package or not. Map packages aren't added to the additional package list.

@param	ObjectPath		The path to the package to test
@return					True if package is a map
```

<a id="sym-1139450"></a>

## FEditorFileUtils::IsMapPackageAsset

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 696 · prototype

```
bool FEditorFileUtils::IsMapPackageAsset(const FString & ObjectPath,FString & MapFilePath)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128770)

Комментарий исходника

```
Helper function used to decide whether a package name is a map package or not. Map packages aren't added to the additional package list.

@param	ObjectPath		The path to the package to test
@param	MapFilePath		OUT parameter that returns the map file path if it exists.
@return					True if package is a map
```

<a id="sym-1139451"></a>

## FEditorFileUtils::ExtractPackageName

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 704 · prototype

```
FString FEditorFileUtils::ExtractPackageName(const FString & ObjectPath)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128771)

Комментарий исходника

```
Helper function used to extract the package name from the object path

@param	ObjectPath		The path to the package to test
@return					The package name from the string
```

<a id="sym-1139452"></a>

## FEditorFileUtils::GetFilename

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 709 · prototype

```
FString FEditorFileUtils::GetFilename(const FName & PackageName)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128683)

<a id="sym-1139453"></a>

## FEditorFileUtils::GetFilename

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 711 · prototype

```
FString FEditorFileUtils::GetFilename(UObject * LevelObject)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128684)

<a id="sym-1139454"></a>

## FEditorFileUtils::EnumerateDirtyWorldPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 716 · prototype

```
void FEditorFileUtils::EnumerateDirtyWorldPackages(const FEnumeratePackageFunctionRef & Callback)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128776)

<a id="sym-1139455"></a>

## FEditorFileUtils::EnumerateDirtyContentPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 718 · prototype

```
void FEditorFileUtils::EnumerateDirtyContentPackages(const FEnumeratePackageFunctionRef & Callback)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128781)

<a id="sym-1139456"></a>

## FEditorFileUtils::AddCheckoutPackageItems

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 721 · prototype

```
bool FEditorFileUtils::AddCheckoutPackageItems(bool bCheckDirty,const TArray<UPackage * > & PackagesToCheckOut,const TSet<FName> & ReadOnlyPackages,TArray<UPackage * > * OutPackagesNotNeedingCheckout,bool * bOutHavePackageToCheckOut)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128704)

Комментарий исходника

```
Private method used to build a list of items requiring checkout
```

<a id="sym-1139457"></a>

## FEditorFileUtils::UpdateCheckoutPackageItems

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 724 · prototype

```
void FEditorFileUtils::UpdateCheckoutPackageItems(bool bCheckDirty,TArray<UPackage * > PackagesToCheckOut,TSet<FName> ReadOnlyPackages,TArray<UPackage * > * OutPackagesNotNeedingCheckout)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128705)

Комментарий исходника

```
Callback from PackagesDialog used to update the list of items when the source control state changes
```

<a id="sym-1139458"></a>

## FEditorFileUtils::PromptToCheckoutPackagesInternal

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 727 · prototype

```
bool FEditorFileUtils::PromptToCheckoutPackagesInternal(bool bCheckDirty,const TArray<UPackage * > & PackagesToCheckOut,TArray<UPackage * > * OutPackagesCheckedOutOrMadeWritable,TArray<UPackage * > * OutPackagesNotNeedingCheckout,const bool bPromptingAfterModify,const bool bAllowSkip)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128707)

Комментарий исходника

```
Prompts for package checkout without reentrance check
```

<a id="sym-1139459"></a>

## FEditorFileUtils::AutomaticCheckoutOrPromptToRevertPackages

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 730 · prototype

```
bool FEditorFileUtils::AutomaticCheckoutOrPromptToRevertPackages(const TArray<UPackage * > & PackagesToCheckOut,TArray<UPackage * > * OutPackagesCheckedOutOrMadeWritable,TArray<UPackage * > * OutPackagesNotNeedingCheckout,TArray<UPackage * > * OutPackagesToRevert)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128759)

Комментарий исходника

```
Tries to checkout packages without prompting and only prompts (for revert) if that fails
```

<a id="sym-1139460"></a>

## FEditorFileUtils::MakePackagesWritable

Source/Editor/UnrealEd/Public/FileHelpers.h, строка 733 · prototype

```
void FEditorFileUtils::MakePackagesWritable(const TArray<UPackage * > & PackagesToMakeWritable,TArray<UPackage * > * OutPackagesMadeWritable,TArray<UPackage * > * OutPackagesMadeWritableFailed)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128708)

Комментарий исходника

```
Tries to make the given packages writable
```

<a id="sym-1139461"></a>

## FFractureToolDelegates::Get

Source/Editor/UnrealEd/Public/FractureToolDelegates.h, строка 14 · prototype

```
FFractureToolDelegates & FFractureToolDelegates::Get()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128810)

Комментарий исходника

```
Return a single FFractureToolDelegates object
```

<a id="sym-1139462"></a>

## FFractureToolDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/FractureToolDelegates.h, строка 20 · prototype

```
FFractureToolDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVisualizationSettingsChanged,bool)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisualizationSettingsChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139463"></a>

## FFractureToolDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/FractureToolDelegates.h, строка 23 · prototype

```
FFractureToolDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateExplodedView,uint8,uint8)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateExplodedView,uint8,uint8). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1139464"></a>

## FFractureToolDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/FractureToolDelegates.h, строка 26 · prototype

```
FFractureToolDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdateFractureLevelView,uint8)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateFractureLevelView,uint8). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139465"></a>

## FFractureToolDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/FractureToolDelegates.h, строка 29 · prototype

```
FFractureToolDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdateVisualizationSettings,bool)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateVisualizationSettings,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139466"></a>

## FGPUSkinCacheVisualizationMenuCommands::FGPUSkinCacheVisualizationRecord::FGPUSkinCacheVisualizationRecord

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 30 · function

```
FGPUSkinCacheVisualizationMenuCommands::FGPUSkinCacheVisualizationRecord::FGPUSkinCacheVisualizationRecord()
```

AST · строки 30–35

```
31 Инициализирует — : Name() , Command() , Type(FGPUSkinCacheVisualizationType::Overview)
34 Пустое тело функции.
```

<a id="sym-1139467"></a>

## FGPUSkinCacheVisualizationMenuCommands::FGPUSkinCacheVisualizationMenuCommands

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 41 · prototype

```
FGPUSkinCacheVisualizationMenuCommands::FGPUSkinCacheVisualizationMenuCommands()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128811)

<a id="sym-1139468"></a>

## FGPUSkinCacheVisualizationMenuCommands::CreateCommandConstIterator

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 43 · prototype

```
TCommandConstIterator FGPUSkinCacheVisualizationMenuCommands::CreateCommandConstIterator() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128815)

<a id="sym-1139469"></a>

## FGPUSkinCacheVisualizationMenuCommands::BuildVisualisationSubMenu

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 45 · prototype

```
void FGPUSkinCacheVisualizationMenuCommands::BuildVisualisationSubMenu(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128813)

<a id="sym-1139470"></a>

## FGPUSkinCacheVisualizationMenuCommands::RegisterCommands

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 47 · prototype

```
void FGPUSkinCacheVisualizationMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128816)

<a id="sym-1139471"></a>

## FGPUSkinCacheVisualizationMenuCommands::BindCommands

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 49 · prototype

```
void FGPUSkinCacheVisualizationMenuCommands::BindCommands(FUICommandList & CommandList,const TSharedPtr<FEditorViewportClient> & Client) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128817)

<a id="sym-1139472"></a>

## FGPUSkinCacheVisualizationMenuCommands::IsPopulated

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 51 · function

```
bool FGPUSkinCacheVisualizationMenuCommands::IsPopulated() const
```

AST · строки 51–54

```
53 Возвращает CommandMap.Num() > 0
```

<a id="sym-1139473"></a>

## FGPUSkinCacheVisualizationMenuCommands::BuildCommandMap

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 57 · prototype

```
void FGPUSkinCacheVisualizationMenuCommands::BuildCommandMap()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128812)

<a id="sym-1139474"></a>

## FGPUSkinCacheVisualizationMenuCommands::AddCommandTypeToMenu

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 58 · prototype

```
bool FGPUSkinCacheVisualizationMenuCommands::AddCommandTypeToMenu(FMenuBuilder & Menu,const FGPUSkinCacheVisualizationType Type,bool bSeparatorBefore=false) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128814)

<a id="sym-1139475"></a>

## FGPUSkinCacheVisualizationMenuCommands::ChangeGPUSkinCacheVisualizationMode

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 60 · prototype

```
void FGPUSkinCacheVisualizationMenuCommands::ChangeGPUSkinCacheVisualizationMode(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128818)

<a id="sym-1139476"></a>

## FGPUSkinCacheVisualizationMenuCommands::IsGPUSkinCacheVisualizationModeSelected

Source/Editor/UnrealEd/Public/GPUSkinCacheVisualizationMenuCommands.h, строка 61 · prototype

```
bool FGPUSkinCacheVisualizationMenuCommands::IsGPUSkinCacheVisualizationModeSelected(TWeakPtr<FEditorViewportClient> WeakClient,FName InName)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128819)

<a id="sym-1139477"></a>

## FGameModeInfoCustomizer::FGameModeInfoCustomizer

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 38 · function

```
FGameModeInfoCustomizer::FGameModeInfoCustomizer(UObject * InOwningObject,FName InGameModePropertyName)
```

AST · строки 38–43

```
40 Записывает в OwningObject значение InOwningObject
41 Записывает в GameModePropertyName значение InGameModePropertyName
42 Записывает в CachedGameModeClass значение nullptr
```

<a id="sym-1139478"></a>

## FGameModeInfoCustomizer::CreateGameModePropertyLabelWidget

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 46 · function

```
TSharedRef<SWidget> FGameModeInfoCustomizer::CreateGameModePropertyLabelWidget(FName PropertyName)
```

AST · строки 46–62

```
48 Объявляет — FProperty* Prop = FindFieldChecked<FProperty>(AGameModeBase::StaticClass(), PropertyName);
50 Объявляет — FString DisplayName = Prop->GetDisplayNameText().ToString();
51 Если (DisplayName.Len() == 0)
53   Записывает в DisplayName значение Prop->GetName()
55 Записывает в DisplayName значение FName::NameToDisplayString(DisplayName, false)
57 Возвращает SNew(STextBlock) .Text(FText::FromString(DisplayName)) .ToolTip(IDocumentation::Get()->CreateToolTip(Prop->GetToolTipText(), NULL, TEXT("Shared/Types/AGameMode"), Prop->GetName())) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1139479"></a>

## FGameModeInfoCustomizer::CustomizeGameModeDefaultClass

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 65 · function

```
void FGameModeInfoCustomizer::CustomizeGameModeDefaultClass(IDetailGroup & Group,FName DefaultClassPropertyName)
```

AST · строки 65–116

```
68 Объявляет — FClassProperty* ClassProp = FindFieldChecked<FClassProperty>(AGameModeBase::StaticClass(), DefaultClassPropertyName);
70 Объявляет — UClass* MetaClass = ClassProp->MetaClass;
71 Объявляет — const bool bAllowNone = !(ClassProp->PropertyFlags & CPF_NoClear);
77 Операция — Group.AddWidgetRow() .NameContent() [ CreateGameModePropertyLabelWidget(DefaultClassPropertyName) ] .ValueContent() .MaxDesiredWidth(0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(125.0f) [ SNew(SClassPropertyEntryBox) .AllowNone(bAllowNone) .MetaClass(MetaClass) .IsEnabled(this, &FGameModeInfoCustomizer::AllowModifyGameMode) .SelectedClass(this, &FGameModeInfoCustomizer::OnGetDefaultClass, DefaultClassPropertyName) .OnSetClass(FOnSetClass::CreateSP(this, &FGameModeInfoCustomizer::OnSetDefaultClass, DefaultClassPropertyName)) ] ] +SHorizontalBox::Slot() .AutoWidth() [ PropertyCustomizationHelpers::MakeUseSelectedButton(FSimpleDelegate::CreateSP(this, &FGameModeInfoCustomizer::OnMakeSelectedDefaultClassClicked, DefaultClassPropertyName)) ] +SHorizontalBox::Slot() .AutoWidth() [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FGameModeInfoCustomizer::OnBrowseDefaultClassClicked, DefaultClassPropertyName)) ] +SHorizontalBox::Slot() .AutoWidth() [ PropertyCustomizationHelpers::MakeNewBlueprintButton(FSimpleDelegate::CreateSP(this, &FGameModeInfoCustomizer::OnMakeNewDefaultClassClicked, DefaultClassPropertyName)) ] ]
```

<a id="sym-1139480"></a>

## FGameModeInfoCustomizer::CustomizeGameModeSetting

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 119 · function

```
void FGameModeInfoCustomizer::CustomizeGameModeSetting(IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder)
```

AST · строки 119–187

```
122 Записывает в DefaultGameModeClassHandle значение LayoutBuilder.GetProperty(GameModePropertyName)
123 Вызывает check(DefaultGameModeClassHandle.IsValid())
125 Объявляет — IDetailPropertyRow& DefaultGameModeRow = CategoryBuilder.AddProperty(DefaultGameModeClassHandle);
127 Объявляет — const bool bAllowNone = !(DefaultGameModeClassHandle->GetProperty()->PropertyFlags & CPF_NoClear);
132 Операция — DefaultGameModeRow .ShowPropertyButtons(false) .CustomWidget() .NameContent() [ DefaultGameModeClassHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(125.0f) [ SNew(SClassPropertyEntryBox) .AllowNone(bAllowNone) .MetaClass(AGameModeBase::StaticClass()) .SelectedClass(this, &FGameModeInfoCustomizer::GetCurrentGameModeClass) .OnSetClass(FOnSetClass::CreateSP(this, &FGameModeInfoCustomizer::SetCurrentGameModeClass)) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeUseSelectedButton(FSimpleDelegate::CreateSP(this, &FGameModeInfoCustomizer::OnUseSelectedGameModeClicked)) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FGameModeInfoCustomizer::OnBrowseGameModeClicked)) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeNewBlueprintButton(FSimpleDelegate::CreateSP(this, &FGameModeInfoCustomizer::OnClickNewGameMode)) ] ]
177 Объявляет — static FName SelectedGameModeDetailsName(TEXT("SelectedGameModeDetails"));
178 Объявляет — IDetailGroup& Group = CategoryBuilder.AddGroup(SelectedGameModeDetailsName, LOCTEXT("SelectedGameModeDetails", "Selected GameMode"));
181 Вызывает CustomizeGameModeDefaultClass(Group, GET_MEMBER_NAME_CHECKED(AGameModeBase, DefaultPawnClass))
182 Вызывает CustomizeGameModeDefaultClass(Group, GET_MEMBER_NAME_CHECKED(AGameModeBase, HUDClass))
183 Вызывает CustomizeGameModeDefaultClass(Group, GET_MEMBER_NAME_CHECKED(AGameModeBase, PlayerControllerClass))
184 Вызывает CustomizeGameModeDefaultClass(Group, GET_MEMBER_NAME_CHECKED(AGameModeBase, GameStateClass))
185 Вызывает CustomizeGameModeDefaultClass(Group, GET_MEMBER_NAME_CHECKED(AGameModeBase, PlayerStateClass))
186 Вызывает CustomizeGameModeDefaultClass(Group, GET_MEMBER_NAME_CHECKED(AGameModeBase, SpectatorClass))
```

<a id="sym-1139481"></a>

## FGameModeInfoCustomizer::GetCurrentGameModeClass

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 190 · function

```
const UClass * FGameModeInfoCustomizer::GetCurrentGameModeClass() const
```

AST · строки 190–206

```
192 Объявляет — FString ClassName;
193 Вызывает DefaultGameModeClassHandle->GetValueAsFormattedString(ClassName)
196 Вызывает ConstructorHelpers::StripObjectClass(ClassName)
199 Объявляет — const UClass* GameModeClass = CachedGameModeClass.Get();
200 Если ((!GameModeClass || GameModeClass->GetPathName() != ClassName) && !UE::IsSavingPackage())
202   Записывает в GameModeClass значение FEditorClassUtils::GetClassFromString(ClassName)
203   Записывает в CachedGameModeClass значение MakeWeakObjectPtr(const_cast<UClass*>(GameModeClass))
205 Возвращает GameModeClass
```

<a id="sym-1139482"></a>

## FGameModeInfoCustomizer::SetCurrentGameModeClass

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 208 · function

```
void FGameModeInfoCustomizer::SetCurrentGameModeClass(const UClass * NewGameModeClass)
```

AST · строки 208–214

```
210 Если (DefaultGameModeClassHandle->SetValueFromFormattedString((NewGameModeClass) ? NewGameModeClass->GetPathName() : TEXT("None")) == FPropertyAccess::Success)
212   Записывает в CachedGameModeClass значение MakeWeakObjectPtr(const_cast<UClass*>(NewGameModeClass))
```

<a id="sym-1139483"></a>

## FGameModeInfoCustomizer::GetCurrentGameModeCDO

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 217 · function

```
AGameModeBase * FGameModeInfoCustomizer::GetCurrentGameModeCDO() const
```

AST · строки 217–228

```
219 Объявляет — UClass* GameModeClass = const_cast<UClass*>( GetCurrentGameModeClass() );
220 Если (GameModeClass != NULL)
222   Возвращает GameModeClass->GetDefaultObject<AGameModeBase>()
224 Иначе
226   Возвращает NULL
```

<a id="sym-1139484"></a>

## FGameModeInfoCustomizer::OnGetDefaultClass

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 231 · function

```
const UClass * FGameModeInfoCustomizer::OnGetDefaultClass(FName ClassPropertyName) const
```

AST · строки 231–241

```
233 Объявляет — UClass* CurrentDefaultClass = NULL;
234 Объявляет — const UClass* GameModeClass = GetCurrentGameModeClass();
235 Если (GameModeClass != NULL)
237   Объявляет — FClassProperty* ClassProp = FindFieldChecked<FClassProperty>(GameModeClass, ClassPropertyName);
238   Записывает в CurrentDefaultClass значение (UClass*)ClassProp->GetObjectPropertyValue(ClassProp->ContainerPtrToValuePtr<void>(GetCurrentGameModeCDO()))
240 Возвращает CurrentDefaultClass
```

<a id="sym-1139485"></a>

## FGameModeInfoCustomizer::OnSetDefaultClass

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 244 · function

```
void FGameModeInfoCustomizer::OnSetDefaultClass(const UClass * NewDefaultClass,FName ClassPropertyName)
```

AST · строки 244–260

```
246 Объявляет — const UClass* GameModeClass = GetCurrentGameModeClass();
247 Если (GameModeClass != NULL && AllowModifyGameMode())
249   Объявляет — FClassProperty* ClassProp = FindFieldChecked<FClassProperty>(GameModeClass, ClassPropertyName);
250   Объявляет — const UClass** DefaultClassPtr = ClassProp->ContainerPtrToValuePtr<const UClass*>(GetCurrentGameModeCDO());
251   Записывает в *DefaultClassPtr значение NewDefaultClass
253   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(GameModeClass->ClassGeneratedBy);
254   Если (Blueprint)
257     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1139486"></a>

## FGameModeInfoCustomizer::CanBrowseDefaultClass

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 262 · function

```
bool FGameModeInfoCustomizer::CanBrowseDefaultClass(FName ClassPropertyName) const
```

AST · строки 262–265

```
264 Возвращает CanSyncToClass(OnGetDefaultClass(ClassPropertyName))
```

<a id="sym-1139487"></a>

## FGameModeInfoCustomizer::OnBrowseDefaultClassClicked

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 267 · function

```
void FGameModeInfoCustomizer::OnBrowseDefaultClassClicked(FName ClassPropertyName)
```

AST · строки 267–270

```
269 Вызывает SyncBrowserToClass(OnGetDefaultClass(ClassPropertyName))
```

<a id="sym-1139488"></a>

## FGameModeInfoCustomizer::OnMakeNewDefaultClassClicked

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 272 · function

```
void FGameModeInfoCustomizer::OnMakeNewDefaultClassClicked(FName ClassPropertyName)
```

AST · строки 272–284

```
274 Объявляет — FClassProperty* ClassProp = FindFieldChecked<FClassProperty>(AGameModeBase::StaticClass(), ClassPropertyName);
276 Объявляет — UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprintFromClass(LOCTEXT("CreateNewBlueprint", "Create New Blueprint"), ClassProp->MetaClass, FString::Printf(TEXT("New%s"),*ClassProp->MetaClass->GetName()));
278 Если (Blueprint != NULL && Blueprint->GeneratedClass)
280   Вызывает OnSetDefaultClass(Blueprint->GeneratedClass, ClassPropertyName)
282   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
```

<a id="sym-1139489"></a>

## FGameModeInfoCustomizer::OnMakeSelectedDefaultClassClicked

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 286 · function

```
void FGameModeInfoCustomizer::OnMakeSelectedDefaultClassClicked(FName ClassPropertyName)
```

AST · строки 286–296

```
288 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
290 Объявляет — FClassProperty* ClassProp = FindFieldChecked<FClassProperty>(AGameModeBase::StaticClass(), ClassPropertyName);
291 Объявляет — const UClass* SelectedClass = GEditor->GetFirstSelectedClass(ClassProp->MetaClass);
292 Если (SelectedClass)
294   Вызывает OnSetDefaultClass(SelectedClass, ClassPropertyName)
```

<a id="sym-1139490"></a>

## FGameModeInfoCustomizer::CanBrowseGameMode

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 298 · function

```
bool FGameModeInfoCustomizer::CanBrowseGameMode() const
```

AST · строки 298–301

```
300 Возвращает CanSyncToClass(GetCurrentGameModeClass())
```

<a id="sym-1139491"></a>

## FGameModeInfoCustomizer::OnBrowseGameModeClicked

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 303 · function

```
void FGameModeInfoCustomizer::OnBrowseGameModeClicked()
```

AST · строки 303–306

```
305 Вызывает SyncBrowserToClass(GetCurrentGameModeClass())
```

<a id="sym-1139492"></a>

## FGameModeInfoCustomizer::CanSyncToClass

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 308 · function

```
bool FGameModeInfoCustomizer::CanSyncToClass(const UClass * Class) const
```

AST · строки 308–311

```
310 Возвращает (Class != NULL && Class->ClassGeneratedBy != NULL)
```

<a id="sym-1139493"></a>

## FGameModeInfoCustomizer::SyncBrowserToClass

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 313 · function

```
void FGameModeInfoCustomizer::SyncBrowserToClass(const UClass * Class)
```

AST · строки 313–325

```
315 Если (CanSyncToClass(Class))
317   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy);
318   Если (ensure(Blueprint != NULL))
320     Объявляет — TArray<UObject*> SyncObjects;
321     Вызывает SyncObjects.Add(Blueprint)
322     Вызывает GEditor->SyncBrowserToObjects(SyncObjects)
```

<a id="sym-1139494"></a>

## FGameModeInfoCustomizer::OnUseSelectedGameModeClicked

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 327 · function

```
void FGameModeInfoCustomizer::OnUseSelectedGameModeClicked()
```

AST · строки 327–336

```
329 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
331 Объявляет — const UClass* SelectedClass = GEditor->GetFirstSelectedClass(AGameModeBase::StaticClass());
332 Если (SelectedClass)
334   Вызывает DefaultGameModeClassHandle->SetValueFromFormattedString(SelectedClass->GetPathName())
```

<a id="sym-1139495"></a>

## FGameModeInfoCustomizer::OnClickNewGameMode

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 338 · function

```
void FGameModeInfoCustomizer::OnClickNewGameMode()
```

AST · строки 338–347

```
341 Объявляет — UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprintFromClass(LOCTEXT("CreateNewGameMode", "Create New GameMode"), AGameModeBase::StaticClass(), TEXT("NewGameMode"));
343 Если (Blueprint != NULL && Blueprint->GeneratedClass)
345   Вызывает DefaultGameModeClassHandle->SetValueFromFormattedString(Blueprint->GeneratedClass->GetPathName())
```

<a id="sym-1139496"></a>

## FGameModeInfoCustomizer::AllowModifyGameMode

Source/Editor/UnrealEd/Public/GameModeInfoCustomizer.h, строка 350 · function

```
bool FGameModeInfoCustomizer::AllowModifyGameMode() const
```

AST · строки 350–355

```
353 Объявляет — const UBlueprintGeneratedClass* GameModeBPClass = Cast<UBlueprintGeneratedClass>(GetCurrentGameModeClass());
354 Возвращает (GameModeBPClass != NULL)
```

<a id="sym-1139497"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 49 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnNodeTextCommitted,const FText &,ETextCommit::Type,UEdGraphNode *)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNodeTextCommitted,const FText &,ETextCommit::Type,UEdGraphNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1139498"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 50 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnNodeVerifyTextCommit,const FText &,UEdGraphNode *,FText &)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnNodeVerifyTextCommit,const FText &,UEdGraphNode *,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1139499"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 51 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnGraphContentMenuDismissed)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphContentMenuDismissed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1139500"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 52 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnGraphEditorTickDelegate,const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGraphEditorTickDelegate,const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1139501"></a>

## FGraphAppearanceInfo::FGraphAppearanceInfo

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 59 · function

```
FGraphAppearanceInfo::FGraphAppearanceInfo()
```

AST · строки 59–63

```
60 Инициализирует — : CornerImage(NULL) , InstructionFade(1.f)
62 Пустое тело функции.
```

<a id="sym-1139502"></a>

## FActionMenuContent::FActionMenuContent

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 84 · function

```
FActionMenuContent::FActionMenuContent(TSharedRef<SWidget> InContent,TSharedPtr<SWidget> InWidgetToFocus=TSharedPtr<SWidget> ())
```

AST · строки 84–88

```
85 Инициализирует — : Content( InContent ) , WidgetToFocus( InWidgetToFocus )
87 Пустое тело функции.
```

<a id="sym-1139503"></a>

## FActionMenuContent::FActionMenuContent

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 90 · function

```
FActionMenuContent::FActionMenuContent()
```

AST · строки 90–93

```
91 Инициализирует — : Content(SNullWidget::NullWidget)
92 Пустое тело функции.
```

<a id="sym-1139504"></a>

## SGraphEditor::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 107 · prototype

```
SGraphEditor::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,const FGraphPanelSelectionSet &)
```

Явное объявление · строки 107–107

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,const FGraphPanelSelectionSet &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139505"></a>

## SGraphEditor::DECLARE_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 112 · prototype

```
SGraphEditor::DECLARE_DELEGATE_ThreeParams(FOnDropActor,const TArray<TWeakObjectPtr<class AActor>> &,class UEdGraph *,const FVector2D &)
```

Явное объявление · строки 112–112

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDropActor,const TArray<TWeakObjectPtr<class AActor>> &,class UEdGraph *,const FVector2D &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1139506"></a>

## SGraphEditor::DECLARE_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 113 · prototype

```
SGraphEditor::DECLARE_DELEGATE_ThreeParams(FOnDropActors,const TArray<TWeakObjectPtr<class AActor>> &,class UEdGraph *,const FVector2f &)
```

Явное объявление · строки 113–113

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDropActors,const TArray<TWeakObjectPtr<class AActor>> &,class UEdGraph *,const FVector2f &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1139507"></a>

## SGraphEditor::DECLARE_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 116 · prototype

```
SGraphEditor::DECLARE_DELEGATE_ThreeParams(FOnDropStreamingLevel,const TArray<TWeakObjectPtr<class ULevelStreaming>> &,class UEdGraph *,const FVector2D &)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDropStreamingLevel,const TArray<TWeakObjectPtr<class ULevelStreaming>> &,class UEdGraph *,const FVector2D &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1139508"></a>

## SGraphEditor::DECLARE_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 117 · prototype

```
SGraphEditor::DECLARE_DELEGATE_ThreeParams(FOnDropStreamingLevels,const TArray<TWeakObjectPtr<class ULevelStreaming>> &,class UEdGraph *,const FVector2f &)
```

Явное объявление · строки 117–117

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDropStreamingLevels,const TArray<TWeakObjectPtr<class ULevelStreaming>> &,class UEdGraph *,const FVector2f &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1139509"></a>

## SGraphEditor::DECLARE_DELEGATE

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 119 · prototype

```
SGraphEditor::DECLARE_DELEGATE(FActionMenuClosed)
```

Явное объявление · строки 119–119

```
Объявляет одноадресный делегат. Аргументы объявления — (FActionMenuClosed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1139510"></a>

## SGraphEditor::DECLARE_DELEGATE_RetVal_FiveParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 122 · prototype

```
SGraphEditor::DECLARE_DELEGATE_RetVal_FiveParams(FActionMenuContent,FOnCreateActionMenu,UEdGraph *,const FVector2D &,const TArray<UEdGraphPin * > &,bool,FActionMenuClosed)
```

Явное объявление · строки 122–122

```
Объявляет одноадресный делегат. Аргументы объявления — (FActionMenuContent,FOnCreateActionMenu,UEdGraph *,const FVector2D &,const TArray<UEdGraphPin * > &,bool,FActionMenuClosed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:90  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1139511"></a>

## SGraphEditor::DECLARE_DELEGATE_RetVal_FiveParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 123 · prototype

```
SGraphEditor::DECLARE_DELEGATE_RetVal_FiveParams(FActionMenuContent,FOnCreateActionMenuAtLocation,UEdGraph *,const FVector2f &,const TArray<UEdGraphPin * > &,bool,FActionMenuClosed)
```

Явное объявление · строки 123–123

```
Объявляет одноадресный делегат. Аргументы объявления — (FActionMenuContent,FOnCreateActionMenuAtLocation,UEdGraph *,const FVector2f &,const TArray<UEdGraphPin * > &,bool,FActionMenuClosed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:90  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1139512"></a>

## SGraphEditor::DECLARE_DELEGATE_RetVal_FiveParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 125 · prototype

```
SGraphEditor::DECLARE_DELEGATE_RetVal_FiveParams(FActionMenuContent,FOnCreateNodeOrPinMenu,UEdGraph *,const UEdGraphNode *,const UEdGraphPin *,FMenuBuilder *,bool)
```

Явное объявление · строки 125–125

```
Объявляет одноадресный делегат. Аргументы объявления — (FActionMenuContent,FOnCreateNodeOrPinMenu,UEdGraph *,const UEdGraphNode *,const UEdGraphPin *,FMenuBuilder *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:90  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1139513"></a>

## SGraphEditor::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 128 · prototype

```
SGraphEditor::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnSpawnNodeByShortcut,FInputChord,const FVector2D &)
```

Явное объявление · строки 128–128

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnSpawnNodeByShortcut,FInputChord,const FVector2D &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1139514"></a>

## SGraphEditor::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 129 · prototype

```
SGraphEditor::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnSpawnNodeByShortcutAtLocation,FInputChord,const FVector2f &)
```

Явное объявление · строки 129–129

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnSpawnNodeByShortcutAtLocation,FInputChord,const FVector2f &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1139515"></a>

## SGraphEditor::DECLARE_DELEGATE

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 131 · prototype

```
SGraphEditor::DECLARE_DELEGATE(FOnNodeSpawnedByKeymap)
```

Явное объявление · строки 131–131

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNodeSpawnedByKeymap). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1139516"></a>

## SGraphEditor::DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 133 · prototype

```
SGraphEditor::DECLARE_DELEGATE_TwoParams(FOnDisallowedPinConnection,const UEdGraphPin *,const UEdGraphPin *)
```

Явное объявление · строки 133–133

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDisallowedPinConnection,const UEdGraphPin *,const UEdGraphPin *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1139517"></a>

## SGraphEditor::DECLARE_DELEGATE

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 135 · prototype

```
SGraphEditor::DECLARE_DELEGATE(FOnDoubleClicked)
```

Явное объявление · строки 135–135

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDoubleClicked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1139518"></a>

## SGraphEditor::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 137 · prototype

```
SGraphEditor::DECLARE_DELEGATE_OneParam(FOnNodeSingleClicked,UObject *)
```

Явное объявление · строки 137–137

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNodeSingleClicked,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139519"></a>

## SGraphEditor::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 139 · prototype

```
SGraphEditor::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnMouseButtonDown,const FGeometry &,const FPointerEvent &)
```

Явное объявление · строки 139–139

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnMouseButtonDown,const FGeometry &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1139520"></a>

## SGraphEditor::FGraphEditorEvents::FGraphEditorEvents

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 145 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SGraphEditor::FGraphEditorEvents::FGraphEditorEvents()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139521"></a>

## SGraphEditor::FGraphEditorEvents::FGraphEditorEvents

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 146 · prototype

```
SGraphEditor::FGraphEditorEvents::FGraphEditorEvents(const FGraphEditorEvents & InEvents)
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139522"></a>

## SGraphEditor::FGraphEditorEvents::~FGraphEditorEvents

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 147 · prototype

```
SGraphEditor::FGraphEditorEvents::~FGraphEditorEvents()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139523"></a>

## SGraphEditor::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 187 · function

```
SGraphEditor::SLATE_BEGIN_ARGS(SGraphEditor)
```

AST · строки 187–197

```
188 Инициализирует — : _AdditionalCommands( static_cast<FUICommandList*>(NULL) ) , _IsEditable(true) , _DisplayAsReadOnly(false) , _IsEmpty(false) , _GraphToEdit(NULL) , _AutoExpandActionMenu(false) , _ShowGraphStateOverlay(true) , _AllowConnectionSlicing(true) , _GraphSupportsInvalidation(false)
197 Пустое тело функции.
```

<a id="sym-1139524"></a>

## SGraphEditor::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 199 · prototype

```
SGraphEditor::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,AdditionalCommands)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1139525"></a>

## SGraphEditor::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 226 · prototype

```
SGraphEditor::SLATE_ATTRIBUTE(bool,ShowGraphStateOverlay)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Show overlay elements for the graph state such as the PIE and read-only borders and text
```

<a id="sym-1139526"></a>

## SGraphEditor::GetCurrentGraph

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 241 · function

```
UEdGraph * SGraphEditor::GetCurrentGraph() const
```

AST · строки 241–244

```
243 Возвращает EdGraphObj
```

<a id="sym-1139527"></a>

## SGraphEditor::GetPasteLocation

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 247 · function

```
FVector2D SGraphEditor::GetPasteLocation() const
```

Границы Ctags · строки 247–257

```
249 Если (Implementation.IsValid())
251   Возвращает FVector2D(Implementation->GetPasteLocation2f())
253 Иначе
255   Возвращает FVector2D::ZeroVector
```

<a id="sym-1139528"></a>

## SGraphEditor::GetPasteLocation2f

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 258 · function

```
UE::Slate::FDeprecateVector2DResult SGraphEditor::GetPasteLocation2f() const
```

AST с фрагментами · строки 258–263

```
260 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return UE::Slate::CastToVector2f(GetPasteLocation());
262 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1139529"></a>

## SGraphEditor::SetViewLocation

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 267 · function

```
void SGraphEditor::SetViewLocation(const FVector2D & Location,float ZoomAmount,const FGuid & BookmarkId=FGuid ())
```

AST · строки 267–273

```
269 Если (Implementation.IsValid())
271   Вызывает Implementation->SetViewLocation(UE::Slate::CastToVector2f(Location), ZoomAmount, BookmarkId)
```

<a id="sym-1139530"></a>

## SGraphEditor::SetViewLocation

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 274 · function

```
void SGraphEditor::SetViewLocation(const FVector2f & Location,float ZoomAmount,const FGuid & BookmarkId=FGuid ())
```

AST с фрагментами · строки 274–279

```
276 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetViewLocation(FVector2D(Location), ZoomAmount, BookmarkId);
278 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1139531"></a>

## SGraphEditor::GetViewLocation

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 288 · function

```
void SGraphEditor::GetViewLocation(FVector2D & OutLocation,float & OutZoomAmount)
```

AST · строки 288–296

```
290 Если (Implementation.IsValid())
292   Объявляет — FVector2f TempLocation;
293   Вызывает Implementation->GetViewLocation(TempLocation, OutZoomAmount)
294   Записывает в OutLocation значение FVector2D(TempLocation)
```

<a id="sym-1139532"></a>

## SGraphEditor::GetViewLocation

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 297 · function

```
void SGraphEditor::GetViewLocation(FVector2f & OutLocation,float & OutZoomAmount)
```

AST · строки 297–304

```
299 Объявляет — FVector2D TempLocation;
300 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GetViewLocation(TempLocation, OutZoomAmount);
302 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutLocation = UE::Slate::CastToVector2f(TempLocation);
```

<a id="sym-1139533"></a>

## SGraphEditor::GetViewBookmark

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 311 · function

```
void SGraphEditor::GetViewBookmark(FGuid & OutBookmarkId)
```

AST · строки 311–317

```
313 Если (Implementation.IsValid())
315   Вызывает Implementation->GetViewBookmark(OutBookmarkId)
```

<a id="sym-1139534"></a>

## SGraphEditor::IsNodeTitleVisible

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 320 · function

```
bool SGraphEditor::IsNodeTitleVisible(const class UEdGraphNode * Node,bool bRequestRename)
```

AST · строки 320–328

```
322 Объявляет — bool bResult = false;
323 Если (Implementation.IsValid())
325   Записывает в bResult значение Implementation->IsNodeTitleVisible(Node, bRequestRename)
327 Возвращает bResult
```

<a id="sym-1139535"></a>

## SGraphEditor::LockToGraphEditor

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 331 · function

```
void SGraphEditor::LockToGraphEditor(TWeakPtr<SGraphEditor> Other)
```

AST · строки 331–337

```
333 Если (Implementation.IsValid())
335   Вызывает Implementation->LockToGraphEditor(Other)
```

<a id="sym-1139536"></a>

## SGraphEditor::UnlockFromGraphEditor

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 340 · function

```
void SGraphEditor::UnlockFromGraphEditor(TWeakPtr<SGraphEditor> Other)
```

AST · строки 340–346

```
342 Если (Implementation.IsValid())
344   Вызывает Implementation->UnlockFromGraphEditor(Other)
```

<a id="sym-1139537"></a>

## SGraphEditor::JumpToNode

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 349 · function

```
void SGraphEditor::JumpToNode(const class UEdGraphNode * JumpToMe,bool bRequestRename=false,bool bSelectNode=true)
```

AST · строки 349–355

```
351 Если (Implementation.IsValid())
353   Вызывает Implementation->JumpToNode(JumpToMe, bRequestRename, bSelectNode)
```

<a id="sym-1139538"></a>

## SGraphEditor::JumpToPin

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 358 · function

```
void SGraphEditor::JumpToPin(const class UEdGraphPin * JumpToMe)
```

AST · строки 358–364

```
360 Если (Implementation.IsValid())
362   Вызывает Implementation->JumpToPin(JumpToMe)
```

<a id="sym-1139539"></a>

## SGraphEditor::SetPinVisibility

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 375 · function

```
void SGraphEditor::SetPinVisibility(EPinVisibility InVisibility)
```

AST · строки 375–381

```
377 Если (Implementation.IsValid())
379   Вызывает Implementation->SetPinVisibility(InVisibility)
```

<a id="sym-1139540"></a>

## SGraphEditor::RegisterActiveTimer

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 384 · function

```
TSharedRef<FActiveTimerHandle> SGraphEditor::RegisterActiveTimer(float TickPeriod,FWidgetActiveTimerDelegate TickFunction)
```

AST · строки 384–391

```
386 Если (Implementation.IsValid())
388   Возвращает Implementation->RegisterActiveTimer(TickPeriod, TickFunction)
390 Возвращает TSharedPtr<FActiveTimerHandle>().ToSharedRef()
```

<a id="sym-1139541"></a>

## SGraphEditor::GetSelectedNodes

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 394 · function

```
const FGraphPanelSelectionSet & SGraphEditor::GetSelectedNodes() const
```

Границы Ctags · строки 394–406

```
396 Объявляет — static FGraphPanelSelectionSet NoSelection;
398 Если (Implementation.IsValid())
400   Возвращает Implementation->GetSelectedNodes()
402 Иначе
404   Возвращает NoSelection
```

<a id="sym-1139542"></a>

## SGraphEditor::ClearSelectionSet

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 409 · function

```
void SGraphEditor::ClearSelectionSet()
```

AST · строки 409–415

```
411 Если (Implementation.IsValid())
413   Вызывает Implementation->ClearSelectionSet()
```

<a id="sym-1139543"></a>

## SGraphEditor::SetNodeSelection

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 418 · function

```
void SGraphEditor::SetNodeSelection(UEdGraphNode * Node,bool bSelect)
```

AST · строки 418–424

```
420 Если (Implementation.IsValid())
422   Вызывает Implementation->SetNodeSelection(Node, bSelect)
```

<a id="sym-1139544"></a>

## SGraphEditor::SelectAllNodes

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 427 · function

```
void SGraphEditor::SelectAllNodes()
```

AST · строки 427–433

```
429 Если (Implementation.IsValid())
431   Вызывает Implementation->SelectAllNodes()
```

<a id="sym-1139545"></a>

## SGraphEditor::GetGraphPinForMenu

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 435 · function

```
class:UEdGraphPin * SGraphEditor::GetGraphPinForMenu()
```

AST · строки 435–445

```
437 Если ( Implementation.IsValid() )
439   Возвращает Implementation->GetGraphPinForMenu()
441 Иначе
443   Возвращает NULL
```

<a id="sym-1139546"></a>

## SGraphEditor::GetGraphNodeForMenu

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 447 · function

```
class:UEdGraphNode * SGraphEditor::GetGraphNodeForMenu()
```

AST · строки 447–457

```
449 Если ( Implementation.IsValid() )
451   Возвращает Implementation->GetGraphNodeForMenu()
453 Иначе
455   Возвращает NULL
```

<a id="sym-1139547"></a>

## SGraphEditor::ZoomToFit

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 460 · function

```
void SGraphEditor::ZoomToFit(bool bOnlySelection)
```

AST · строки 460–466

```
462 Если (Implementation.IsValid())
464   Возвращает Implementation->ZoomToFit(bOnlySelection)
```

<a id="sym-1139548"></a>

## SGraphEditor::GetBoundsForSelectedNodes

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 469 · function

```
bool SGraphEditor::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

AST · строки 469–476

```
471 Если (Implementation.IsValid())
473   Возвращает Implementation->GetBoundsForSelectedNodes(Rect, Padding)
475 Возвращает false
```

<a id="sym-1139549"></a>

## SGraphEditor::GetBoundsForNode

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 479 · function

```
bool SGraphEditor::GetBoundsForNode(const UEdGraphNode * InNode,class FSlateRect & Rect,float Padding) const
```

AST · строки 479–486

```
481 Если (Implementation.IsValid())
483   Возвращает Implementation->GetBoundsForNode(InNode, Rect, Padding)
485 Возвращает false
```

<a id="sym-1139550"></a>

## SGraphEditor::StraightenConnections

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 488 · function

```
void SGraphEditor::StraightenConnections()
```

AST · строки 488–494

```
490 Если (Implementation.IsValid())
492   Возвращает Implementation->StraightenConnections()
```

<a id="sym-1139551"></a>

## SGraphEditor::StraightenConnections

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 496 · function

```
void SGraphEditor::StraightenConnections(UEdGraphPin * SourcePin,UEdGraphPin * PinToAlign=nullptr) const
```

AST · строки 496–502

```
498 Если (Implementation.IsValid())
500   Возвращает Implementation->StraightenConnections(SourcePin, PinToAlign)
```

<a id="sym-1139552"></a>

## SGraphEditor::RefreshNode

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 504 · function

```
void SGraphEditor::RefreshNode(UEdGraphNode & Node)
```

AST · строки 504–510

```
506 Если (Implementation.IsValid())
508   Возвращает Implementation->RefreshNode(Node)
```

<a id="sym-1139553"></a>

## SGraphEditor::OnModuleReloaded

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 513 · prototype

```
void SGraphEditor::OnModuleReloaded()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128916)

Комментарий исходника

```
Invoked to let this widget know that the GraphEditor module has been reloaded
```

<a id="sym-1139554"></a>

## SGraphEditor::OnModuleUnloading

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 516 · prototype

```
void SGraphEditor::OnModuleUnloading()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128917)

Комментарий исходника

```
Invoked to let this widget know that the GraphEditor module is being unloaded.
```

<a id="sym-1139555"></a>

## SGraphEditor::NotifyPrePropertyChange

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 518 · prototype

```
void SGraphEditor::NotifyPrePropertyChange(const FString & PropertyName)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128919)

<a id="sym-1139556"></a>

## SGraphEditor::NotifyPostPropertyChange

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 519 · prototype

```
void SGraphEditor::NotifyPostPropertyChange(const FPropertyChangedEvent & PropertyChangeEvent,const FString & PropertyName)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128920)

<a id="sym-1139557"></a>

## SGraphEditor::NotifyGraphChanged

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 522 · function

```
void SGraphEditor::NotifyGraphChanged()
```

AST · строки 522–528

```
524 Если (Implementation.IsValid())
526   Вызывает Implementation->NotifyGraphChanged()
```

<a id="sym-1139558"></a>

## SGraphEditor::GetTitleBar

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 531 · function

```
TSharedPtr<SWidget> SGraphEditor::GetTitleBar() const
```

AST · строки 531–538

```
533 Если (Implementation.IsValid())
535   Возвращает Implementation->GetTitleBar()
537 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1139559"></a>

## SGraphEditor::AddNotification

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 541 · function

```
void SGraphEditor::AddNotification(FNotificationInfo & Info,bool bSuccess)
```

AST · строки 541–547

```
543 Если (Implementation.IsValid())
545   Вызывает Implementation->AddNotification(Info, bSuccess)
```

<a id="sym-1139560"></a>

## SGraphEditor::AddNotification

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 549 · function

```
TSharedPtr<SNotificationItem> SGraphEditor::AddNotification(FNotificationInfo & Info)
```

AST · строки 549–561

```
551 Если (Implementation.IsValid())
553   Объявляет — TSharedPtr<SNotificationItem> Notification = Implementation->AddNotification(Info);
555   Если (Notification.IsValid())
557     Возвращает Notification
560 Возвращает nullptr
```

<a id="sym-1139561"></a>

## SGraphEditor::CaptureKeyboard

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 564 · function

```
void SGraphEditor::CaptureKeyboard()
```

AST · строки 564–570

```
566 Если (Implementation.IsValid())
568   Вызывает Implementation->CaptureKeyboard()
```

<a id="sym-1139562"></a>

## SGraphEditor::SetNodeFactory

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 573 · function

```
void SGraphEditor::SetNodeFactory(const TSharedRef<class FGraphNodeFactory> & NewNodeFactory)
```

AST · строки 573–579

```
575 Если (Implementation.IsValid())
577   Вызывает Implementation->SetNodeFactory(NewNodeFactory)
```

<a id="sym-1139563"></a>

## SGraphEditor::ResetAllNodesUnrelatedStates

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 582 · prototype

```
void SGraphEditor::ResetAllNodesUnrelatedStates()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128921)

Комментарий исходника

```
Common methods for MaterialEditor and BlueprintEditor's focusing related nodes feature
```

<a id="sym-1139564"></a>

## SGraphEditor::FocusCommentNodes

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 584 · prototype

```
void SGraphEditor::FocusCommentNodes(TArray<UEdGraphNode * > & CommentNodes,TArray<UEdGraphNode * > & RelatedNodes)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128922)

<a id="sym-1139565"></a>

## SGraphEditor::OnCollapseNodes

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 586 · function

```
void SGraphEditor::OnCollapseNodes()
```

AST · строки 586–592

```
588 Если (Implementation.IsValid())
590   Вызывает Implementation->OnCollapseNodes()
```

<a id="sym-1139566"></a>

## SGraphEditor::CanCollapseNodes

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 594 · function

```
bool SGraphEditor::CanCollapseNodes() const
```

AST · строки 594–597

```
596 Возвращает Implementation.IsValid() ? Implementation->CanCollapseNodes() : false
```

<a id="sym-1139567"></a>

## SGraphEditor::OnExpandNodes

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 599 · function

```
void SGraphEditor::OnExpandNodes()
```

AST · строки 599–605

```
601 Если (Implementation.IsValid())
603   Вызывает Implementation->OnExpandNodes()
```

<a id="sym-1139568"></a>

## SGraphEditor::CanExpandNodes

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 607 · function

```
bool SGraphEditor::CanExpandNodes() const
```

AST · строки 607–610

```
609 Возвращает Implementation.IsValid() ? Implementation->CanExpandNodes() : false
```

<a id="sym-1139569"></a>

## SGraphEditor::OnAlignTop

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 612 · function

```
void SGraphEditor::OnAlignTop()
```

AST · строки 612–618

```
614 Если (Implementation.IsValid())
616   Вызывает Implementation->OnAlignTop()
```

<a id="sym-1139570"></a>

## SGraphEditor::OnAlignMiddle

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 620 · function

```
void SGraphEditor::OnAlignMiddle()
```

AST · строки 620–626

```
622 Если (Implementation.IsValid())
624   Вызывает Implementation->OnAlignMiddle()
```

<a id="sym-1139571"></a>

## SGraphEditor::OnAlignBottom

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 628 · function

```
void SGraphEditor::OnAlignBottom()
```

AST · строки 628–634

```
630 Если (Implementation.IsValid())
632   Вызывает Implementation->OnAlignBottom()
```

<a id="sym-1139572"></a>

## SGraphEditor::OnAlignLeft

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 636 · function

```
void SGraphEditor::OnAlignLeft()
```

AST · строки 636–642

```
638 Если (Implementation.IsValid())
640   Вызывает Implementation->OnAlignLeft()
```

<a id="sym-1139573"></a>

## SGraphEditor::OnAlignCenter

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 644 · function

```
void SGraphEditor::OnAlignCenter()
```

AST · строки 644–650

```
646 Если (Implementation.IsValid())
648   Вызывает Implementation->OnAlignCenter()
```

<a id="sym-1139574"></a>

## SGraphEditor::OnAlignRight

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 652 · function

```
void SGraphEditor::OnAlignRight()
```

AST · строки 652–658

```
654 Если (Implementation.IsValid())
656   Вызывает Implementation->OnAlignRight()
```

<a id="sym-1139575"></a>

## SGraphEditor::OnStraightenConnections

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 661 · function

```
void SGraphEditor::OnStraightenConnections()
```

AST · строки 661–667

```
663 Если (Implementation.IsValid())
665   Вызывает Implementation->OnStraightenConnections()
```

<a id="sym-1139576"></a>

## SGraphEditor::OnDistributeNodesH

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 670 · function

```
void SGraphEditor::OnDistributeNodesH()
```

AST · строки 670–676

```
672 Если (Implementation.IsValid())
674   Вызывает Implementation->OnDistributeNodesH()
```

<a id="sym-1139577"></a>

## SGraphEditor::OnDistributeNodesV

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 678 · function

```
void SGraphEditor::OnDistributeNodesV()
```

AST · строки 678–684

```
680 Если (Implementation.IsValid())
682   Вызывает Implementation->OnDistributeNodesV()
```

<a id="sym-1139578"></a>

## SGraphEditor::OnStackNodesH

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 686 · function

```
void SGraphEditor::OnStackNodesH()
```

AST · строки 686–692

```
688 Если (Implementation.IsValid())
690   Вызывает Implementation->OnStackNodesH()
```

<a id="sym-1139579"></a>

## SGraphEditor::OnStackNodesV

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 694 · function

```
void SGraphEditor::OnStackNodesV()
```

AST · строки 694–700

```
696 Если (Implementation.IsValid())
698   Вызывает Implementation->OnStackNodesV()
```

<a id="sym-1139580"></a>

## SGraphEditor::GetNumberOfSelectedNodes

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 702 · function

```
int32 SGraphEditor::GetNumberOfSelectedNodes() const
```

AST · строки 702–709

```
704 Если (Implementation.IsValid())
706   Возвращает Implementation->GetNumberOfSelectedNodes()
708 Возвращает 0
```

<a id="sym-1139581"></a>

## SGraphEditor::GetSingleSelectedNode

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 713 · function

```
UEdGraphNode * SGraphEditor::GetSingleSelectedNode() const
```

AST · строки 713–720

```
715 Если (Implementation.IsValid())
717   Возвращает Implementation->GetSingleSelectedNode()
719 Возвращает nullptr
```

<a id="sym-1139582"></a>

## SGraphEditor::FindGraphEditorForGraph

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 723 · prototype

```
TSharedPtr<SGraphEditor> SGraphEditor::FindGraphEditorForGraph(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128923)

Комментарий исходника

```
Returns the first graph editor that is viewing the specified graph
```

<a id="sym-1139583"></a>

## SGraphEditor::GetGraphPanel

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 727 · function

```
SGraphPanel * SGraphEditor::GetGraphPanel() const
```

AST · строки 727–734

```
729 Если (Implementation.IsValid())
731   Возвращает Implementation->GetGraphPanel()
733 Возвращает nullptr
```

<a id="sym-1139584"></a>

## SGraphEditor::SetOnTick

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 737 · function

```
void SGraphEditor::SetOnTick(FOnGraphEditorTickDelegate InOnTickDelegate)
```

AST · строки 737–743

```
739 Если (Implementation.IsValid())
741   Вызывает Implementation->SetOnTick(InOnTickDelegate)
```

<a id="sym-1139585"></a>

## SGraphEditor::OnGraphChanged

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 747 · function

```
void SGraphEditor::OnGraphChanged(const struct FEdGraphEditAction & InAction)
```

AST · строки 747–753

```
749 Если (Implementation.IsValid())
751   Вызывает Implementation->OnGraphChanged(InAction)
```

<a id="sym-1139586"></a>

## SGraphEditor::RegisterGraphEditor

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 756 · prototype

```
void SGraphEditor::RegisterGraphEditor(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128918)

<a id="sym-1139587"></a>

## SGraphEditor::ConstructImplementation

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 758 · prototype

```
void SGraphEditor::ConstructImplementation(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128909)

<a id="sym-1139588"></a>

## SGraphEditor::UpgradeDeprecatedDelegates

Source/Editor/UnrealEd/Public/GraphEditor.h, строка 759 · prototype

```
void SGraphEditor::UpgradeDeprecatedDelegates(FGraphEditorEvents & EventsToUpdate)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128910)

<a id="sym-1139589"></a>

## UHierarchicalLODSettings::IsValidFlattenMaterial

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 56 · prototype

```
bool UHierarchicalLODSettings::IsValidFlattenMaterial(const UMaterialInterface * InBaseMaterial,bool bShowToaster)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128973)

<a id="sym-1139590"></a>

## UHierarchicalLODSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 58 · prototype

```
void UHierarchicalLODSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128974)

<a id="sym-1139591"></a>

## FHierarchicalLODBuilder::FHierarchicalLODBuilder

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 70 · prototype

```
FHierarchicalLODBuilder::FHierarchicalLODBuilder(UWorld * InWorld,bool bInPersistentLevelOnly=false)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128975)

<a id="sym-1139592"></a>

## FHierarchicalLODBuilder::FHierarchicalLODBuilder

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 73 · prototype

```
FHierarchicalLODBuilder::FHierarchicalLODBuilder()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128976)

Комментарий исходника

```
DO NOT USE. This constructor is for internal usage only for hot-reload purposes.
```

<a id="sym-1139593"></a>

## FHierarchicalLODBuilder::Build

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 78 · prototype

```
void FHierarchicalLODBuilder::Build()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128977)

Комментарий исходника

```
Build, Builds the clusters and spawn LODActors with their merged Static Meshes
```

<a id="sym-1139594"></a>

## FHierarchicalLODBuilder::PreviewBuild

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 83 · prototype

```
void FHierarchicalLODBuilder::PreviewBuild()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128978)

Комментарий исходника

```
PreviewBuild, Builds the clusters and spawns LODActors but without actually creating/merging new StaticMeshes
```

<a id="sym-1139595"></a>

## FHierarchicalLODBuilder::ClearHLODs

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 88 · prototype

```
void FHierarchicalLODBuilder::ClearHLODs()
```

[Разбор связанной реализации](symbols-1129.md#sym-1129000)

Комментарий исходника

```
Clear all the HLODs and the ALODActors that were created for them
```

<a id="sym-1139596"></a>

## FHierarchicalLODBuilder::ClearPreviewBuild

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 93 · prototype

```
void FHierarchicalLODBuilder::ClearPreviewBuild()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129001)

Комментарий исходника

```
Clear only the ALODActorsPreview
```

<a id="sym-1139597"></a>

## FHierarchicalLODBuilder::BuildMeshesForLODActors

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 96 · prototype

```
void FHierarchicalLODBuilder::BuildMeshesForLODActors(bool bForceAll)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129002)

Комментарий исходника

```
Builds the LOD meshes for all LODActors inside of the World's Levels
```

<a id="sym-1139598"></a>

## FHierarchicalLODBuilder::SaveMeshesForActors

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 99 · prototype

```
void FHierarchicalLODBuilder::SaveMeshesForActors()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129005)

Комментарий исходника

```
Saves HLOD meshes for actors in all the World's levels
```

<a id="sym-1139599"></a>

## FHierarchicalLODBuilder::GetMeshesPackagesToSave

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 102 · prototype

```
void FHierarchicalLODBuilder::GetMeshesPackagesToSave(ULevel * InLevel,TSet<UPackage * > & InHLODPackagesToSave,const FString & PreviousLevelName="")
```

[Разбор связанной реализации](symbols-1130.md#sym-1129004)

Комментарий исходника

```
Get the list of mesh packages to save for a given level
```

<a id="sym-1139600"></a>

## FHierarchicalLODBuilder::DeleteEmptyHLODPackages

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 105 · prototype

```
void FHierarchicalLODBuilder::DeleteEmptyHLODPackages(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129003)

Комментарий исходника

```
Delete HLOD packages that are empty.
```

<a id="sym-1139601"></a>

## FHierarchicalLODBuilder::NeedsBuild

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 111 · prototype

```
bool FHierarchicalLODBuilder::NeedsBuild(bool bInForce=false) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129006)

Комментарий исходника

```
@param	bInForce	Whether to force the recalculation of this actor's build flag. If this is false then the cached flag is used an only recalculated every so often.
@return whether a build is needed (i.e. any LOD actors are dirty)
```

<a id="sym-1139602"></a>

## FHierarchicalLODBuilder::BuildMeshForLODActor

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 119 · prototype

```
void FHierarchicalLODBuilder::BuildMeshForLODActor(ALODActor * LODActor,const uint32 LODLevel)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129008)

Комментарий исходника

```
Build a single LOD Actor's mesh

@param LODActor - LODActor to build mesh for
@param LODLevel - LODLevel to build the mesh for
```

<a id="sym-1139603"></a>

## FHierarchicalLODBuilder::BuildClusters

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 127 · prototype

```
void FHierarchicalLODBuilder::BuildClusters(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128979)

Комментарий исходника

```
Builds the clusters (HLODs) for InLevel

@param InLevel - Level for which the HLODs are currently being build
```

<a id="sym-1139604"></a>

## FHierarchicalLODBuilder::GenerateAsSingleCluster

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 130 · prototype

```
void FHierarchicalLODBuilder::GenerateAsSingleCluster(const int32 NumHLODLevels,ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128989)

Комментарий исходника

```
Generates a single cluster for the ULevel (across all HLOD levels)
```

<a id="sym-1139605"></a>

## FHierarchicalLODBuilder::InitializeClusters

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 139 · prototype

```
void FHierarchicalLODBuilder::InitializeClusters(ULevel * InLevel,const int32 LODIdx,float CullCost,bool const bVolumesOnly)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128990)

Комментарий исходника

```
Initializes the clusters, creating one for each actor within the level eligble for HLOD-ing

@param InLevel - Level for which the HLODs are currently being build
@param LODIdx - LOD index we are building
@param CullCost - Test variable for tweaking HighestCost
```

<a id="sym-1139606"></a>

## FHierarchicalLODBuilder::MergeClustersAndBuildActors

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 149 · prototype

```
void FHierarchicalLODBuilder::MergeClustersAndBuildActors(ULevel * InLevel,const int32 LODIdx,float HighestCost,int32 MinNumActors)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129009)

Комментарий исходника

```
Merges clusters and builds actors for resulting (valid) clusters

@param InLevel - Level for which the HLODs are currently being build
@param LODIdx - LOD index we are building, used for determining which StaticMesh LOD to use
@param HighestCost - Allowed HighestCost for this LOD level
@param MinNumActors - Minimum number of actors for this LOD level
```

<a id="sym-1139607"></a>

## FHierarchicalLODBuilder::FindMST

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 154 · prototype

```
void FHierarchicalLODBuilder::FindMST()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128994)

Комментарий исходника

```
Finds the minimal spanning tree MST for the clusters by sorting on their cost ( Lower == better )
```

<a id="sym-1139608"></a>

## FHierarchicalLODBuilder::HandleHLODVolumes

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 161 · prototype

```
void FHierarchicalLODBuilder::HandleHLODVolumes(ULevel * InLevel,int32 LODIdx)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128996)

Комментарий исходника

```
Retrieves HierarchicalLODVolumes and creates a cluster for each individual one

@param InLevel	Level for which the HLODs are currently being build
@param LODIdx		LOD index to process
```

<a id="sym-1139609"></a>

## FHierarchicalLODBuilder::ShouldBuildHLODForLevel

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 170 · prototype

```
bool FHierarchicalLODBuilder::ShouldBuildHLODForLevel(const UWorld * World,const ULevel * Level) const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128997)

Комментарий исходника

```
Determine whether or not this level should have HLODs built for it in the specified world

@param World - The world the level is part of
@param Level - The level to test
@return bool
```

<a id="sym-1139610"></a>

## FHierarchicalLODBuilder::ShouldGenerateCluster

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 178 · prototype

```
bool FHierarchicalLODBuilder::ShouldGenerateCluster(AActor * Actor,const int32 HLODLevelIndex)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128999)

Комментарий исходника

```
Determine whether or not this actor is eligble for HLOD creation

@param Actor - Actor to test
@return bool
```

<a id="sym-1139611"></a>

## FHierarchicalLODBuilder::CreateLODActor

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 190 · prototype

```
ALODActor * FHierarchicalLODBuilder::CreateLODActor(const FLODCluster & InCluster,ULevel * InLevel,const int32 LODIdx)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129011)

Комментарий исходника

```
if criteria matches, creates new LODActor and replace current Actors with that. We don't need
this clears previous actors and sets to this new actor
this is required when new LOD is created from these actors, this will be replaced
to save memory and to reduce memory increase during this process, we discard previous actors and replace with this actor

@param InLevel - Level for which currently the HLODs are being build
@param LODIdx - LOD index to build
@return ALODActor*
```

<a id="sym-1139612"></a>

## FHierarchicalLODBuilder::DeleteLODActors

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 198 · prototype

```
void FHierarchicalLODBuilder::DeleteLODActors(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129007)

Комментарий исходника

```
Deletes LOD actors from the world	

@param InLevel - Level to delete the actors from
@return void
```

<a id="sym-1139613"></a>

## FHierarchicalLODBuilder::CreateTempLODActorLevel

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 204 · prototype

```
void FHierarchicalLODBuilder::CreateTempLODActorLevel(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128984)

Комментарий исходника

```
Create a temporary level in which we'll spawn newly created LODActor.
This is to avoid dirtying the main level when no changes are detected.
```

<a id="sym-1139614"></a>

## FHierarchicalLODBuilder::ApplyClusteringChanges

Source/Editor/UnrealEd/Public/HierarchicalLOD.h, строка 209 · prototype

```
void FHierarchicalLODBuilder::ApplyClusteringChanges(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128987)

Комментарий исходника

```
Delete the temporary LODActor level.
```

<a id="sym-1139615"></a>

## AHierarchicalLODVolume::IsEditorOnly

Source/Editor/UnrealEd/Public/HierarchicalLODVolume.h, строка 16 · function

```
bool AHierarchicalLODVolume::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-1139616"></a>

## AHierarchicalLODVolume::NeedsLoadForClient

Source/Editor/UnrealEd/Public/HierarchicalLODVolume.h, строка 17 · function

```
bool AHierarchicalLODVolume::NeedsLoadForClient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-1139617"></a>

## AHierarchicalLODVolume::NeedsLoadForServer

Source/Editor/UnrealEd/Public/HierarchicalLODVolume.h, строка 18 · function

```
bool AHierarchicalLODVolume::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-1139618"></a>

## AHierarchicalLODVolume::IsLevelBoundsRelevant

Source/Editor/UnrealEd/Public/HierarchicalLODVolume.h, строка 19 · function

```
bool AHierarchicalLODVolume::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-1139619"></a>

## AHierarchicalLODVolume::IsActorIncluded

Source/Editor/UnrealEd/Public/HierarchicalLODVolume.h, строка 21 · prototype

```
bool AHierarchicalLODVolume::IsActorIncluded(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129014)

<a id="sym-1139620"></a>

## AHierarchicalLODVolume::AppliesToHLODLevel

Source/Editor/UnrealEd/Public/HierarchicalLODVolume.h, строка 24 · prototype

```
bool AHierarchicalLODVolume::AppliesToHLODLevel(int32 LODIdx) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129013)

<a id="sym-1139621"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/IActorEditorContextClient.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnActorEditorContextClientChanged,struct IActorEditorContextClient *)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorEditorContextClientChanged,struct IActorEditorContextClient *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139622"></a>

## FActorEditorContextClientDisplayInfo::FActorEditorContextClientDisplayInfo

Source/Editor/UnrealEd/Public/IActorEditorContextClient.h, строка 20 · function

```
FActorEditorContextClientDisplayInfo::FActorEditorContextClientDisplayInfo()
```

AST · строки 20–20

```
20 Инициализирует — : Brush(nullptr)
20 Пустое тело функции.
```

<a id="sym-1139623"></a>

## IActorEditorContextClient::OnExecuteActorEditorContextAction

Source/Editor/UnrealEd/Public/IActorEditorContextClient.h, строка 37 · prototype

```
void IActorEditorContextClient::OnExecuteActorEditorContextAction(UWorld * InWorld,const EActorEditorContextAction & InType,AActor * InActor=nullptr)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139624"></a>

## IActorEditorContextClient::CaptureActorEditorContextState

Source/Editor/UnrealEd/Public/IActorEditorContextClient.h, строка 38 · prototype

```
void IActorEditorContextClient::CaptureActorEditorContextState(UWorld * InWorld,UActorEditorContextStateCollection * InStateCollection) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139625"></a>

## IActorEditorContextClient::RestoreActorEditorContextState

Source/Editor/UnrealEd/Public/IActorEditorContextClient.h, строка 39 · prototype

```
void IActorEditorContextClient::RestoreActorEditorContextState(UWorld * InWorld,const UActorEditorContextStateCollection * InStateCollection)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139626"></a>

## IActorEditorContextClient::GetActorEditorContextDisplayInfo

Source/Editor/UnrealEd/Public/IActorEditorContextClient.h, строка 40 · prototype

```
bool IActorEditorContextClient::GetActorEditorContextDisplayInfo(UWorld * InWorld,FActorEditorContextClientDisplayInfo & OutDiplayInfo) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139627"></a>

## IActorEditorContextClient::CanResetContext

Source/Editor/UnrealEd/Public/IActorEditorContextClient.h, строка 41 · prototype

```
bool IActorEditorContextClient::CanResetContext(UWorld * InWorld) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139628"></a>

## IActorEditorContextClient::GetActorEditorContextWidget

Source/Editor/UnrealEd/Public/IActorEditorContextClient.h, строка 42 · prototype

```
TSharedRef<SWidget> IActorEditorContextClient::GetActorEditorContextWidget(UWorld * InWorld) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139629"></a>

## IActorEditorContextClient::GetOnActorEditorContextClientChanged

Source/Editor/UnrealEd/Public/IActorEditorContextClient.h, строка 43 · prototype

```
FOnActorEditorContextClientChanged & IActorEditorContextClient::GetOnActorEditorContextClientChanged()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139630"></a>

## IAssetViewport::StartPlayInEditorSession

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 25 · prototype

```
void IAssetViewport::StartPlayInEditorSession(class UGameViewportClient * PlayClient,const bool bInSimulateInEditor)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139631"></a>

## IAssetViewport::EndPlayInEditorSession

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 30 · prototype

```
void IAssetViewport::EndPlayInEditorSession()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139632"></a>

## IAssetViewport::SwapViewportsForSimulateInEditor

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 36 · prototype

```
void IAssetViewport::SwapViewportsForSimulateInEditor()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139633"></a>

## IAssetViewport::SwapViewportsForPlayInEditor

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 42 · prototype

```
void IAssetViewport::SwapViewportsForPlayInEditor()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139634"></a>

## IAssetViewport::OnSimulateSessionStarted

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 45 · prototype

```
void IAssetViewport::OnSimulateSessionStarted()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139635"></a>

## IAssetViewport::OnSimulateSessionFinished

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 48 · prototype

```
void IAssetViewport::OnSimulateSessionFinished()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139636"></a>

## IAssetViewport::RegisterGameViewportIfPIE

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 53 · prototype

```
void IAssetViewport::RegisterGameViewportIfPIE()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139637"></a>

## IAssetViewport::HasPlayInEditorViewport

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 58 · prototype

```
bool IAssetViewport::HasPlayInEditorViewport() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139638"></a>

## IAssetViewport::GetSharedActiveViewport

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 60 · prototype

```
TSharedPtr<FSceneViewport> IAssetViewport::GetSharedActiveViewport() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139639"></a>

## IAssetViewport::GetAssetViewportClient

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 65 · prototype

```
FEditorViewportClient & IAssetViewport::GetAssetViewportClient()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139640"></a>

## IAssetViewport::GetActiveViewport

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 72 · prototype

```
FViewport * IAssetViewport::GetActiveViewport()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139641"></a>

## IAssetViewport::MakeImmersive

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 80 · prototype

```
void IAssetViewport::MakeImmersive(const bool bWantImmersive,const bool bAllowAnimation)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139642"></a>

## IAssetViewport::IsImmersive

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 85 · prototype

```
bool IAssetViewport::IsImmersive() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139643"></a>

## IAssetViewport::ToggleGameView

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 90 · prototype

```
void IAssetViewport::ToggleGameView()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139644"></a>

## IAssetViewport::IsInGameView

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 95 · prototype

```
bool IAssetViewport::IsInGameView() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139645"></a>

## IAssetViewport::AddOverlayWidget

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 98 · prototype

```
void IAssetViewport::AddOverlayWidget(TSharedRef<SWidget> OverlaidWidget,int32 ZOrder=INDEX_NONE)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139646"></a>

## IAssetViewport::RemoveOverlayWidget

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 101 · prototype

```
void IAssetViewport::RemoveOverlayWidget(TSharedRef<SWidget> OverlaidWidget)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139647"></a>

## IAssetViewport::AsWidget

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 104 · prototype

```
TSharedRef<const SWidget> IAssetViewport::AsWidget() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139648"></a>

## IAssetViewport::AsWidget

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 107 · prototype

```
TSharedRef<SWidget> IAssetViewport::AsWidget()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139649"></a>

## IAssetViewport::GetViewportWidget

Source/Editor/UnrealEd/Public/IAssetViewport.h, строка 110 · prototype

```
TWeakPtr<class SViewport> IAssetViewport::GetViewportWidget()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139650"></a>

## UE::PIE::IOutOfDateAssetCompilation::~IOutOfDateAssetCompilation

Source/Editor/UnrealEd/Public/IOutOfDateAssetCompilation.h, строка 19 · prototype

```
UE::PIE::IOutOfDateAssetCompilation::~IOutOfDateAssetCompilation()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139651"></a>

## UE::PIE::IOutOfDateAssetCompilation::GetModularFeatureName

Source/Editor/UnrealEd/Public/IOutOfDateAssetCompilation.h, строка 21 · function

```
FName UE::PIE::IOutOfDateAssetCompilation::GetModularFeatureName()
```

AST · строки 21–25

```
23 Объявляет — static FName FeatureName = FName("OutOfDateAssetCompilation");
24 Возвращает FeatureName
```

<a id="sym-1139652"></a>

## UE::PIE::IOutOfDateAssetCompilation::HandleOutOfDateAssets

Source/Editor/UnrealEd/Public/IOutOfDateAssetCompilation.h, строка 27 · function

```
bool UE::PIE::IOutOfDateAssetCompilation::HandleOutOfDateAssets(const FRequestPlaySessionParams & InPlaySessionParams,TArray<UObject * > & OutAssetsWithErrors) const
```

AST · строки 27–31

```
29 Вызывает QUICK_SCOPE_CYCLE_COUNTER(IOutOfDateAssetCompilation_HandleOutOfDateAssets)
30 Возвращает HandleOutOfDateAssets_Internal(InPlaySessionParams, OutAssetsWithErrors)
```

<a id="sym-1139653"></a>

## UE::PIE::IOutOfDateAssetCompilation::HandleOutOfDateAssets_Internal

Source/Editor/UnrealEd/Public/IOutOfDateAssetCompilation.h, строка 33 · prototype

```
bool UE::PIE::IOutOfDateAssetCompilation::HandleOutOfDateAssets_Internal(const FRequestPlaySessionParams & InPlaySessionParams,TArray<UObject * > & OutAssetsWithErrors) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139654"></a>

## UE::PIE::IOutOfDateAssetCompilation::ShowCompilationErrorsDialog

Source/Editor/UnrealEd/Public/IOutOfDateAssetCompilation.h, строка 36 · prototype

```
UE_API bool UE::PIE::IOutOfDateAssetCompilation::ShowCompilationErrorsDialog(TConstArrayView<UObject * > InAssetsWithErrors,const FText & AssetTypeText,TFunction<void (const TWeakObjectPtr<UObject> &)> InOpenAssetFunc)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131765)

Комментарий исходника

```
Present user with dialog showing all assets with errors, returns whether the user chose to ignore the errors
```

<a id="sym-1139655"></a>

## IPIEAuthorizer::~IPIEAuthorizer

Source/Editor/UnrealEd/Public/IPIEAuthorizer.h, строка 18 · prototype

```
IPIEAuthorizer::~IPIEAuthorizer()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139656"></a>

## IPIEAuthorizer::GetModularFeatureName

Source/Editor/UnrealEd/Public/IPIEAuthorizer.h, строка 20 · function

```
FName IPIEAuthorizer::GetModularFeatureName()
```

AST · строки 20–24

```
22 Объявляет — static FName FeatureName = FName(TEXT("PIEAuthorizer"));
23 Возвращает FeatureName
```

<a id="sym-1139657"></a>

## IPIEAuthorizer::IsPIEAuthorized

Source/Editor/UnrealEd/Public/IPIEAuthorizer.h, строка 35 · prototype

```
UE_API TValueOrError<bool,FText> IPIEAuthorizer::IsPIEAuthorized(bool bIsSimulateInEditor)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129016)

Комментарий исходника

```
Helper function that can be used to iterate through all registered implementations of IPIEAuthorizer
to gate play-in-editor functionality, where a PIE session may be
undesirable given some external plugin's state.

@param bIsSimulateInEditor Whether the request is for Simulate In Editor (SIE) or Play In Editor (PIE)
@return Whether PIE is allowed and optional error description if denied.
@note This function will not require any interactions with users and can be called for "silent" queries
```

<a id="sym-1139658"></a>

## IPIEAuthorizer::RequestPIEPermission

Source/Editor/UnrealEd/Public/IPIEAuthorizer.h, строка 45 · prototype

```
TValueOrError<bool,FText> IPIEAuthorizer::RequestPIEPermission(bool bIsSimulateInEditor) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129017)

Комментарий исходника

```
Potentially blocking methods that can be used to gate play-in-editor functionality, where a PIE session may be
undesirable given some external plugin's state.

@param bIsSimulateInEditor Whether the request is for Simulate In Editor (SIE) or Play In Editor (PIE)
@return Whether PIE is allowed and optional error description if denied.
@note This method might require interactions with users.
```

<a id="sym-1139659"></a>

## IPIEAuthorizer::IsPIEAuthorizedInternal

Source/Editor/UnrealEd/Public/IPIEAuthorizer.h, строка 56 · prototype

```
TValueOrError<bool,FText> IPIEAuthorizer::IsPIEAuthorizedInternal(bool bIsSimulateInEditor) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139660"></a>

## IPIEAuthorizer::RequestPIEPermissionInternal

Source/Editor/UnrealEd/Public/IPIEAuthorizer.h, строка 66 · prototype

```
UE_API TValueOrError<bool,FText> IPIEAuthorizer::RequestPIEPermissionInternal(bool bIsSimulateInEditor) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129018)

Комментарий исходника

```
Used to gate play-in-editor functionality, where a PIE session may be
undesirable given some external plugin's state.

@param bIsSimulateInEditor Whether the request is for Simulate In Editor (SIE) or Play In Editor (PIE)
@return Whether PIE is allowed and optional error description if denied.
@note This method might require interactions with users.
```

<a id="sym-1139661"></a>

## IPIEAuthorizer::RequestPIEPermission

Source/Editor/UnrealEd/Public/IPIEAuthorizer.h, строка 69 · prototype

```
UE_API bool IPIEAuthorizer::RequestPIEPermission(bool bIsSimulateInEditor,class FString & OutReason) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129019)

<a id="sym-1139662"></a>

## IPackageAutoSaver::IPackageAutoSaver

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 14 · function

```
IPackageAutoSaver::IPackageAutoSaver()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1139663"></a>

## IPackageAutoSaver::~IPackageAutoSaver

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 18 · prototype

```
IPackageAutoSaver::~IPackageAutoSaver()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139664"></a>

## IPackageAutoSaver::UpdateAutoSaveCount

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 25 · prototype

```
void IPackageAutoSaver::UpdateAutoSaveCount(const float DeltaSeconds)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139665"></a>

## IPackageAutoSaver::ResetAutoSaveTimer

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 28 · prototype

```
void IPackageAutoSaver::ResetAutoSaveTimer()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139666"></a>

## IPackageAutoSaver::ForceAutoSaveTimer

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 31 · prototype

```
void IPackageAutoSaver::ForceAutoSaveTimer()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139667"></a>

## IPackageAutoSaver::SuspendAutoSave

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 38 · prototype

```
void IPackageAutoSaver::SuspendAutoSave()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139668"></a>

## IPackageAutoSaver::ResumeAutoSave

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 41 · prototype

```
void IPackageAutoSaver::ResumeAutoSave()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139669"></a>

## IPackageAutoSaver::IsAutoSaveSuspended

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 44 · prototype

```
bool IPackageAutoSaver::IsAutoSaveSuspended() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139670"></a>

## IPackageAutoSaver::ForceMinimumTimeTillAutoSave

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 51 · prototype

```
void IPackageAutoSaver::ForceMinimumTimeTillAutoSave(const float TimeTillAutoSave=10.0f)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139671"></a>

## IPackageAutoSaver::AttemptAutoSave

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 60 · prototype

```
bool IPackageAutoSaver::AttemptAutoSave(const bool bForceAutoSave=false)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139672"></a>

## IPackageAutoSaver::IsAutoSaving

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 63 · prototype

```
bool IPackageAutoSaver::IsAutoSaving(const EPackageAutoSaveType AutoSaveType=EPackageAutoSaveType::Transient) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139673"></a>

## IPackageAutoSaver::LoadRestoreFile

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 66 · prototype

```
void IPackageAutoSaver::LoadRestoreFile()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139674"></a>

## IPackageAutoSaver::UpdateRestoreFile

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 73 · prototype

```
void IPackageAutoSaver::UpdateRestoreFile(const bool bRestoreEnabled)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139675"></a>

## IPackageAutoSaver::HasPackagesToRestore

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 76 · prototype

```
bool IPackageAutoSaver::HasPackagesToRestore() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139676"></a>

## IPackageAutoSaver::OfferToRestorePackages

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 79 · prototype

```
void IPackageAutoSaver::OfferToRestorePackages()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139677"></a>

## IPackageAutoSaver::OnPackagesDeleted

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 82 · prototype

```
void IPackageAutoSaver::OnPackagesDeleted(const TArray<UPackage * > & DeletedPackages)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139678"></a>

## IPackageAutoSaver::DisableRestorePromptAndDeclinePackageRecovery

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 90 · prototype

```
void IPackageAutoSaver::DisableRestorePromptAndDeclinePackageRecovery()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139679"></a>

## FPackageAutoSaverScopeGuard::FPackageAutoSaverScopeGuard

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 99 · prototype

```
UE_API FPackageAutoSaverScopeGuard::FPackageAutoSaverScopeGuard()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131509)

<a id="sym-1139680"></a>

## FPackageAutoSaverScopeGuard::FPackageAutoSaverScopeGuard

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 100 · prototype

```
UE_API FPackageAutoSaverScopeGuard::FPackageAutoSaverScopeGuard(FPackageAutoSaverScopeGuard && Other)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131510)

<a id="sym-1139681"></a>

## FPackageAutoSaverScopeGuard::~FPackageAutoSaverScopeGuard

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 101 · prototype

```
UE_API FPackageAutoSaverScopeGuard::~FPackageAutoSaverScopeGuard()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131511)

<a id="sym-1139682"></a>

## FPackageAutoSaverScopeGuard::operator =

Source/Editor/UnrealEd/Public/IPackageAutoSaver.h, строка 102 · prototype

```
UE_API FPackageAutoSaverScopeGuard & FPackageAutoSaverScopeGuard::operator =(FPackageAutoSaverScopeGuard && Other)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131512)

<a id="sym-1139683"></a>

## IPreviewLODController::~IPreviewLODController

Source/Editor/UnrealEd/Public/IPreviewLODController.h, строка 15 · prototype

```
IPreviewLODController::~IPreviewLODController()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139684"></a>

## IPreviewLODController::GetCurrentLOD

Source/Editor/UnrealEd/Public/IPreviewLODController.h, строка 18 · prototype

```
int32 IPreviewLODController::GetCurrentLOD() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139685"></a>

## IPreviewLODController::IsLODSelected

Source/Editor/UnrealEd/Public/IPreviewLODController.h, строка 21 · prototype

```
bool IPreviewLODController::IsLODSelected(int32 LODIndex) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139686"></a>

## IPreviewLODController::GetLODCount

Source/Editor/UnrealEd/Public/IPreviewLODController.h, строка 24 · prototype

```
int32 IPreviewLODController::GetLODCount() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139687"></a>

## IPreviewLODController::SetLODLevel

Source/Editor/UnrealEd/Public/IPreviewLODController.h, строка 27 · prototype

```
void IPreviewLODController::SetLODLevel(int32 LODIndex)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139688"></a>

## IPreviewLODController::FillLODCommands

Source/Editor/UnrealEd/Public/IPreviewLODController.h, строка 30 · function

```
void IPreviewLODController::FillLODCommands(TArray<TSharedPtr<FUICommandInfo>> & Commands)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1139689"></a>

## IPreviewLODController::GetAutoLODStartingIndex

Source/Editor/UnrealEd/Public/IPreviewLODController.h, строка 36 · function

```
int32 IPreviewLODController::GetAutoLODStartingIndex() const
```

AST · строки 36–36

```
36 Возвращает INDEX_NONE
```

<a id="sym-1139690"></a>

## IPreviewProfileController::~IPreviewProfileController

Source/Editor/UnrealEd/Public/IPreviewProfileController.h, строка 16 · prototype

```
IPreviewProfileController::~IPreviewProfileController()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139691"></a>

## IPreviewProfileController::GetPreviewProfiles

Source/Editor/UnrealEd/Public/IPreviewProfileController.h, строка 19 · prototype

```
TArray<FString> IPreviewProfileController::GetPreviewProfiles(int32 & OutCurrentProfileIndex) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139692"></a>

## IPreviewProfileController::SetActiveProfile

Source/Editor/UnrealEd/Public/IPreviewProfileController.h, строка 22 · prototype

```
bool IPreviewProfileController::SetActiveProfile(const FString & ProfileName)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139693"></a>

## IPreviewProfileController::GetActiveProfile

Source/Editor/UnrealEd/Public/IPreviewProfileController.h, строка 25 · prototype

```
FString IPreviewProfileController::GetActiveProfile() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139694"></a>

## IPreviewProfileController::HasAnyUserProfiles

Source/Editor/UnrealEd/Public/IPreviewProfileController.h, строка 28 · prototype

```
bool IPreviewProfileController::HasAnyUserProfiles() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139695"></a>

## IPreviewProfileController::DECLARE_EVENT

Source/Editor/UnrealEd/Public/IPreviewProfileController.h, строка 31 · prototype

```
IPreviewProfileController::DECLARE_EVENT(IPreviewProfileController,FOnPreviewProfileListChanged)
```

Явное объявление · строки 31–31

```
Объявляет событие. Аргументы объявления — (IPreviewProfileController,FOnPreviewProfileListChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1139696"></a>

## IPreviewProfileController::OnPreviewProfileListChanged

Source/Editor/UnrealEd/Public/IPreviewProfileController.h, строка 32 · prototype

```
FOnPreviewProfileListChanged & IPreviewProfileController::OnPreviewProfileListChanged()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139697"></a>

## IPreviewProfileController::DECLARE_EVENT

Source/Editor/UnrealEd/Public/IPreviewProfileController.h, строка 35 · prototype

```
IPreviewProfileController::DECLARE_EVENT(IPreviewProfileController,FOnPreviewProfileChanged)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (IPreviewProfileController,FOnPreviewProfileChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1139698"></a>

## IPreviewProfileController::OnPreviewProfileChanged

Source/Editor/UnrealEd/Public/IPreviewProfileController.h, строка 36 · prototype

```
FOnPreviewProfileChanged & IPreviewProfileController::OnPreviewProfileChanged()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139699"></a>

## IProjectExternalContentInterface::IProjectExternalContentInterface

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 17 · prototype

```
IProjectExternalContentInterface::IProjectExternalContentInterface()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139700"></a>

## IProjectExternalContentInterface::IProjectExternalContentInterface

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 18 · prototype

```
IProjectExternalContentInterface::IProjectExternalContentInterface(const IProjectExternalContentInterface &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1139701"></a>

## IProjectExternalContentInterface::~IProjectExternalContentInterface

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 19 · prototype

```
IProjectExternalContentInterface::~IProjectExternalContentInterface()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139702"></a>

## IProjectExternalContentInterface::operator =

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 21 · prototype

```
IProjectExternalContentInterface & IProjectExternalContentInterface::operator =(const IProjectExternalContentInterface &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1139703"></a>

## IProjectExternalContentInterface::IsEnabled

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 24 · prototype

```
bool IProjectExternalContentInterface::IsEnabled() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139704"></a>

## IProjectExternalContentInterface::HasExternalContent

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 27 · function

```
bool IProjectExternalContentInterface::HasExternalContent(const FString & VersePath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1139705"></a>

## IProjectExternalContentInterface::IsExternalContentLoaded

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 30 · function

```
bool IProjectExternalContentInterface::IsExternalContentLoaded(const FString & VersePath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1139706"></a>

## IProjectExternalContentInterface::GetExternalContentVersePaths

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 33 · function

```
TArray<FString> IProjectExternalContentInterface::GetExternalContentVersePaths() const
```

AST · строки 33–33

```
33 Возвращает {}
```

<a id="sym-1139707"></a>

## IProjectExternalContentInterface::DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 40 · prototype

```
IProjectExternalContentInterface::DECLARE_DELEGATE_TwoParams(FAddExternalContentComplete,bool,const TArray<TSharedRef<IPlugin>> &)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FAddExternalContentComplete,bool,const TArray<TSharedRef<IPlugin>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1139708"></a>

## IProjectExternalContentInterface::AddExternalContent

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 48 · function

```
void IProjectExternalContentInterface::AddExternalContent(const UE::Core::FVersePath & VersePath,TSharedPtr<IPlugin> ReferencingPlugin={},FAddExternalContentComplete CompleteCallback={})
```

Передаёт управление CompleteCallback.ExecuteIfBound с аргументами false, /*Plugins=*/{}. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает CompleteCallback.ExecuteIfBound(false, /*Plugins=*/{})
```

<a id="sym-1139709"></a>

## IProjectExternalContentInterface::AddExternalContent

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 54 · function

```
void IProjectExternalContentInterface::AddExternalContent(const FString & VersePath,FAddExternalContentComplete CompleteCallback=FAddExternalContentComplete ())
```

Передаёт управление CompleteCallback.ExecuteIfBound с аргументами false, /*Plugins=*/{}. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает CompleteCallback.ExecuteIfBound(false, /*Plugins=*/{})
```

<a id="sym-1139710"></a>

## IProjectExternalContentInterface::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 60 · prototype

```
IProjectExternalContentInterface::DECLARE_DELEGATE_OneParam(FRemoveExternalContentComplete,bool)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FRemoveExternalContentComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139711"></a>

## IProjectExternalContentInterface::RemoveExternalContent

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 65 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void IProjectExternalContentInterface::RemoveExternalContent(TConstArrayView<FString> VersePaths,FRemoveExternalContentComplete CompleteCallback=FRemoveExternalContentComplete ())
```

Передаёт управление CompleteCallback.ExecuteIfBound с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает CompleteCallback.ExecuteIfBound(false)
```

<a id="sym-1139712"></a>

## IProjectExternalContentInterface::RemoveExternalContent

Source/Editor/UnrealEd/Public/IProjectExternalContentInterface.h, строка 71 · function

```
void IProjectExternalContentInterface::RemoveExternalContent(const FString & VersePath,FRemoveExternalContentComplete CompleteCallback=FRemoveExternalContentComplete ())
```

AST · строки 71–74

```
73 Вызывает RemoveExternalContent(MakeArrayView(&VersePath, 1), MoveTemp(CompleteCallback))
```

<a id="sym-1139713"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessBlueprintBinding.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetPropertyAccessContextId,FName)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetPropertyAccessContextId,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139714"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessBlueprintBinding.h, строка 20 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanSetPropertyAccessContextId,FName)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanSetPropertyAccessContextId,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139715"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/IPropertyAccessBlueprintBinding.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal(FName,FOnGetPropertyAccessContextId)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FOnGetPropertyAccessContextId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1139716"></a>

## IPropertyAccessBlueprintBinding::~IPropertyAccessBlueprintBinding

Source/Editor/UnrealEd/Public/IPropertyAccessBlueprintBinding.h, строка 29 · prototype

```
IPropertyAccessBlueprintBinding::~IPropertyAccessBlueprintBinding()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139717"></a>

## IPropertyAccessBlueprintBinding::CanBindToContext

Source/Editor/UnrealEd/Public/IPropertyAccessBlueprintBinding.h, строка 48 · prototype

```
bool IPropertyAccessBlueprintBinding::CanBindToContext(const FContext & InContext) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139718"></a>

## IPropertyAccessBlueprintBinding::MakeBindingMenuExtender

Source/Editor/UnrealEd/Public/IPropertyAccessBlueprintBinding.h, строка 64 · prototype

```
TSharedPtr<FExtender> IPropertyAccessBlueprintBinding::MakeBindingMenuExtender(const FContext & InContext,const FBindingMenuArgs & InArgs) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139719"></a>

## FPropertyAccessHandle::GetId

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 39 · function

```
int32 FPropertyAccessHandle::GetId() const
```

AST · строки 39–39

```
39 Возвращает Id
```

<a id="sym-1139720"></a>

## FPropertyAccessHandle::IsValid

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 42 · function

```
bool FPropertyAccessHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда INDEX_NONE.

AST · строки 42–42

```
42 Возвращает Id != INDEX_NONE
```

<a id="sym-1139721"></a>

## FPropertyAccessHandle::GetType

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 45 · function

```
EPropertyAccessHandleType FPropertyAccessHandle::GetType() const
```

AST · строки 45–45

```
45 Возвращает Type
```

<a id="sym-1139722"></a>

## FPropertyAccessHandle::FPropertyAccessHandle

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 47 · prototype

```
FPropertyAccessHandle::FPropertyAccessHandle()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139723"></a>

## FPropertyAccessHandle::FPropertyAccessHandle

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 49 · function

```
FPropertyAccessHandle::FPropertyAccessHandle(int32 InId,EPropertyAccessHandleType InType)
```

AST · строки 49–53

```
50 Инициализирует — : Id(InId) , Type(InType)
52 Пустое тело функции.
```

<a id="sym-1139724"></a>

## FPropertyAccessHandle::operator ==

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 55 · function

```
bool FPropertyAccessHandle::operator ==(const FPropertyAccessHandle & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 55–58

```
57 Возвращает Id == Other.Id
```

<a id="sym-1139725"></a>

## GetTypeHash

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 68 · function

```
uint32 GetTypeHash(const FPropertyAccessHandle & Value)
```

AST · строки 68–71

```
70 Возвращает HashCombine(GetTypeHash(Value.GetId()), GetTypeHash(Value.GetType()))
```

<a id="sym-1139726"></a>

## FCompiledPropertyAccessHandle::FCompiledPropertyAccessHandle

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 77 · prototype

```
FCompiledPropertyAccessHandle::FCompiledPropertyAccessHandle()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139727"></a>

## FCompiledPropertyAccessHandle::GetId

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 80 · function

```
int32 FCompiledPropertyAccessHandle::GetId() const
```

AST · строки 80–80

```
80 Возвращает Id
```

<a id="sym-1139728"></a>

## FCompiledPropertyAccessHandle::GetBatchId

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 83 · function

```
int32 FCompiledPropertyAccessHandle::GetBatchId() const
```

AST · строки 83–83

```
83 Возвращает BatchId
```

<a id="sym-1139729"></a>

## FCompiledPropertyAccessHandle::IsValid

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 86 · function

```
bool FCompiledPropertyAccessHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда INDEX_NONE.

AST · строки 86–86

```
86 Возвращает Id != INDEX_NONE
```

<a id="sym-1139730"></a>

## FCompiledPropertyAccessHandle::FCompiledPropertyAccessHandle

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 91 · function

```
FCompiledPropertyAccessHandle::FCompiledPropertyAccessHandle(int32 InId,int32 InBatchId,EPropertyAccessHandleType InType)
```

AST · строки 91–96

```
92 Инициализирует — : Id(InId) , BatchId(InBatchId) , Type(InType)
95 Пустое тело функции.
```

<a id="sym-1139731"></a>

## IPropertyAccessLibraryCompiler::~IPropertyAccessLibraryCompiler

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 112 · prototype

```
IPropertyAccessLibraryCompiler::~IPropertyAccessLibraryCompiler()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139732"></a>

## IPropertyAccessLibraryCompiler::BeginCompilation

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 115 · prototype

```
void IPropertyAccessLibraryCompiler::BeginCompilation()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139733"></a>

## IPropertyAccessLibraryCompiler::BeginCompilation

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 118 · function

```
void IPropertyAccessLibraryCompiler::BeginCompilation(const UClass * InClass)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1139734"></a>

## IPropertyAccessLibraryCompiler::AddCopy

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 122 · prototype

```
FPropertyAccessHandle IPropertyAccessLibraryCompiler::AddCopy(TArrayView<FString> InSourcePath,TArrayView<FString> InDestPath,const FName & InContextId,UObject * InAssociatedObject=nullptr)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139735"></a>

## IPropertyAccessLibraryCompiler::AddCopy

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 125 · function

```
int32 IPropertyAccessLibraryCompiler::AddCopy(TArrayView<FString> InSourcePath,TArrayView<FString> InDestPath,EPropertyAccessBatchType InBatchType,UObject * InAssociatedObject=nullptr)
```

AST · строки 125–129

```
127 Объявляет — FPropertyAccessHandle Handle = AddCopy(InSourcePath, InDestPath, FName(NAME_None), InAssociatedObject);
128 Возвращает Handle.GetId()
```

<a id="sym-1139736"></a>

## IPropertyAccessLibraryCompiler::AddAccess

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 133 · prototype

```
FPropertyAccessHandle IPropertyAccessLibraryCompiler::AddAccess(TArrayView<FString> InPath,UObject * InAssociatedObject=nullptr)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139737"></a>

## IPropertyAccessLibraryCompiler::FinishCompilation

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 136 · prototype

```
bool IPropertyAccessLibraryCompiler::FinishCompilation()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139738"></a>

## IPropertyAccessLibraryCompiler::IterateErrors

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 139 · prototype

```
void IPropertyAccessLibraryCompiler::IterateErrors(TFunctionRef<void (const FText &,UObject *)> InFunction) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139739"></a>

## IPropertyAccessLibraryCompiler::GetCompiledHandle

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 142 · prototype

```
FCompiledPropertyAccessHandle IPropertyAccessLibraryCompiler::GetCompiledHandle(FPropertyAccessHandle InHandle) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139740"></a>

## IPropertyAccessLibraryCompiler::GetCompiledHandleAccessType

Source/Editor/UnrealEd/Public/IPropertyAccessCompiler.h, строка 145 · prototype

```
EPropertyAccessCopyType IPropertyAccessLibraryCompiler::GetCompiledHandleAccessType(FPropertyAccessHandle InHandle) const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139741"></a>

## FBindingChainElement::FBindingChainElement

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 30 · function

```
FBindingChainElement::FBindingChainElement(FProperty * InProperty,int32 InArrayIndex=INDEX_NONE)
```

AST · строки 30–33

```
31 Инициализирует — : Field(InProperty) , ArrayIndex(InArrayIndex)
33 Пустое тело функции.
```

<a id="sym-1139742"></a>

## FBindingChainElement::FBindingChainElement

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 35 · function

```
FBindingChainElement::FBindingChainElement(UFunction * InFunction)
```

AST · строки 35–38

```
36 Инициализирует — : Field(InFunction) , ArrayIndex(INDEX_NONE)
38 Пустое тело функции.
```

<a id="sym-1139743"></a>

## FRedirectorBindingInfo::FRedirectorBindingInfo

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 53 · function

```
FRedirectorBindingInfo::FRedirectorBindingInfo(FName InName,const FText & InDescription,UStruct * InStruct)
```

AST · строки 53–57

```
54 Инициализирует — : Name(InName) , Description(InDescription) , Struct(InStruct)
57 Пустое тело функции.
```

<a id="sym-1139744"></a>

## FBindingContextStruct::FBindingContextStruct

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 75 · prototype

```
FBindingContextStruct::FBindingContextStruct()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139745"></a>

## FBindingContextStruct::FBindingContextStruct

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 77 · function

```
FBindingContextStruct::FBindingContextStruct(UStruct * InStruct,const FSlateBrush * InIcon=nullptr,const FText & InDisplayText=FText::GetEmpty (),const FText & InTooltipText=FText::GetEmpty (),const FText & InSection=FText::GetEmpty ())
```

AST · строки 77–83

```
78 Инициализирует — : Struct(InStruct) , Icon(InIcon) , DisplayText(InDisplayText) , TooltipText(InTooltipText) , Section(InSection)
83 Пустое тело функции.
```

<a id="sym-1139746"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 109 · prototype

```
DECLARE_DELEGATE_RetVal(FString,FOnGenerateBindingName)
```

Явное объявление · строки 109–109

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FOnGenerateBindingName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1139747"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 112 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnGotoBinding,FName)
```

Явное объявление · строки 112–112

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnGotoBinding,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139748"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 115 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanGotoBinding,FName)
```

Явное объявление · строки 115–115

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanGotoBinding,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139749"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 118 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCanAcceptPropertyOrChildrenWithBindingChain,FProperty *,TConstArrayView<FBindingChainElement>)
```

Явное объявление · строки 118–118

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanAcceptPropertyOrChildrenWithBindingChain,FProperty *,TConstArrayView<FBindingChainElement>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1139750"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 121 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanAcceptPropertyOrChildren,FProperty *)
```

Явное объявление · строки 121–121

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanAcceptPropertyOrChildren,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139751"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 124 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCanBindPropertyWithBindingChain,FProperty *,TConstArrayView<FBindingChainElement>)
```

Явное объявление · строки 124–124

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanBindPropertyWithBindingChain,FProperty *,TConstArrayView<FBindingChainElement>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1139752"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 127 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanBindProperty,FProperty *)
```

Явное объявление · строки 127–127

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanBindProperty,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139753"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 130 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanBindFunction,UFunction *)
```

Явное объявление · строки 130–130

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanBindFunction,UFunction *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139754"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 133 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanBindToClass,UClass *)
```

Явное объявление · строки 133–133

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanBindToClass,UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139755"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 136 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanBindToContextStruct,UStruct *)
```

Явное объявление · строки 136–136

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanBindToContextStruct,UStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139756"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 139 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCanBindToContextStructWithIndex,UStruct *,int32)
```

Явное объявление · строки 139–139

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanBindToContextStructWithIndex,UStruct *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1139757"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 142 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanBindToSubObjectClass,UClass *)
```

Явное объявление · строки 142–142

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanBindToSubObjectClass,UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139758"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 145 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnAddBinding,FName,const TArray<FBindingChainElement> &)
```

Явное объявление · строки 145–145

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddBinding,FName,const TArray<FBindingChainElement> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1139759"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 148 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRemoveBinding,FName)
```

Явное объявление · строки 148–148

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRemoveBinding,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139760"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 151 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanRemoveBinding,FName)
```

Явное объявление · строки 151–151

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanRemoveBinding,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139761"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 154 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnNewFunctionBindingCreated,UEdGraph *,UFunction *)
```

Явное объявление · строки 154–154

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNewFunctionBindingCreated,UEdGraph *,UFunction *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1139762"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 157 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(UStruct *,FOnResolveIndirection,const TArray<FBindingChainElement> &)
```

Явное объявление · строки 157–157

```
Объявляет одноадресный делегат. Аргументы объявления — (UStruct *,FOnResolveIndirection,const TArray<FBindingChainElement> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139763"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 160 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnDrop,const FGeometry &,const FDragDropEvent &)
```

Явное объявление · строки 160–160

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDrop,const FGeometry &,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1139764"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 163 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnHasAnyBindings)
```

Явное объявление · строки 163–163

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnHasAnyBindings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1139765"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 166 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnCanUseCustomGenerateMenu)
```

Явное объявление · строки 166–166

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanUseCustomGenerateMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1139766"></a>

## FPropertyBindingWidgetArgs::FPropertyBindingWidgetArgs

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 173 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPropertyBindingWidgetArgs::FPropertyBindingWidgetArgs()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139767"></a>

## FPropertyBindingWidgetArgs::FPropertyBindingWidgetArgs

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 174 · prototype

```
FPropertyBindingWidgetArgs::FPropertyBindingWidgetArgs(const FPropertyBindingWidgetArgs &)
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139768"></a>

## FPropertyBindingWidgetArgs::FPropertyBindingWidgetArgs

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 175 · prototype

```
FPropertyBindingWidgetArgs::FPropertyBindingWidgetArgs(FPropertyBindingWidgetArgs &&)
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139769"></a>

## FPropertyBindingWidgetArgs::operator =

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 176 · prototype

```
FPropertyBindingWidgetArgs & FPropertyBindingWidgetArgs::operator =(const FPropertyBindingWidgetArgs &)
```

Явное объявление · строки 176–176

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1139770"></a>

## FPropertyBindingWidgetArgs::operator =

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 177 · prototype

```
FPropertyBindingWidgetArgs & FPropertyBindingWidgetArgs::operator =(FPropertyBindingWidgetArgs &&)
```

Явное объявление · строки 177–177

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1139771"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 379 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(int32,FOnPropertyAccessDetermineBatchId,const FPropertyAccessCopyContext &)
```

Явное объявление · строки 379–379

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnPropertyAccessDetermineBatchId,const FPropertyAccessCopyContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1139772"></a>

## FPropertyAccessLibraryCompilerArgs::FPropertyAccessLibraryCompilerArgs

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 384 · function

```
FPropertyAccessLibraryCompilerArgs::FPropertyAccessLibraryCompilerArgs(FPropertyAccessLibrary & InLibrary,const UClass * InClassContext)
```

AST · строки 384–387

```
385 Инициализирует — : Library(InLibrary) , ClassContext(InClassContext)
387 Пустое тело функции.
```

<a id="sym-1139773"></a>

## IPropertyAccessEditor::~IPropertyAccessEditor

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 404 · prototype

```
IPropertyAccessEditor::~IPropertyAccessEditor()
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139774"></a>

## IPropertyAccessEditor::MakePropertyBindingWidget

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 412 · prototype

```
TSharedRef<SWidget> IPropertyAccessEditor::MakePropertyBindingWidget(UBlueprint * InBlueprint,const FPropertyBindingWidgetArgs & InArgs=FPropertyBindingWidgetArgs ()) const
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139775"></a>

## IPropertyAccessEditor::FillPropertyMenu

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 422 · prototype

```
void IPropertyAccessEditor::FillPropertyMenu(FMenuBuilder & MenuBuilder,const FPropertyBindingWidgetArgs & InArgs,FName InPropertyName,UStruct * InOwnerStruct,TArray<TSharedPtr<FBindingChainElement>> InBindingChain) const
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139776"></a>

## IPropertyAccessEditor::MakePropertyBindingWidget

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 431 · prototype

```
TSharedRef<SWidget> IPropertyAccessEditor::MakePropertyBindingWidget(const TArray<FBindingContextStruct> & InBindingContextStructs,const FPropertyBindingWidgetArgs & InArgs=FPropertyBindingWidgetArgs ()) const
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139777"></a>

## IPropertyAccessEditor::ResolvePropertyAccess

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 434 · prototype

```
FPropertyAccessResolveResult IPropertyAccessEditor::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,FProperty * & OutProperty,int32 & OutArrayIndex) const
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139778"></a>

## IPropertyAccessEditor::ResolvePropertyAccess

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 461 · prototype

```
FPropertyAccessResolveResult IPropertyAccessEditor::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,const FResolvePropertyAccessArgs & InArgs) const
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139779"></a>

## IPropertyAccessEditor::ResolveLeafProperty

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 464 · function

```
EPropertyAccessResolveResult IPropertyAccessEditor::ResolveLeafProperty(const UStruct * InStruct,TArrayView<FString> InPath,FProperty * & OutProperty,int32 & OutArrayIndex) const
```

AST · строки 464–468

```
466 Объявляет — const FPropertyAccessResolveResult Result = ResolvePropertyAccess(InStruct, InPath, OutProperty, OutArrayIndex);
467 Возвращает Result.Result
```

<a id="sym-1139780"></a>

## IPropertyAccessEditor::GetPropertyCompatibility

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 471 · prototype

```
EPropertyAccessCompatibility IPropertyAccessEditor::GetPropertyCompatibility(const FProperty * InPropertyA,const FProperty * InPropertyB) const
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139781"></a>

## IPropertyAccessEditor::GetPinTypeCompatibility

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 474 · prototype

```
EPropertyAccessCompatibility IPropertyAccessEditor::GetPinTypeCompatibility(const FEdGraphPinType & InPinTypeA,const FEdGraphPinType & InPinTypeB) const
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139782"></a>

## IPropertyAccessEditor::MakeStringPath

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 477 · prototype

```
void IPropertyAccessEditor::MakeStringPath(const TArray<FBindingChainElement> & InBindingChain,TArray<FString> & OutStringPath) const
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139783"></a>

## IPropertyAccessEditor::MakePropertyAccessCompiler

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 480 · prototype

```
TUniquePtr<IPropertyAccessLibraryCompiler> IPropertyAccessEditor::MakePropertyAccessCompiler(const FPropertyAccessLibraryCompilerArgs & InArgs) const
```

Явное объявление · строки 480–480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139784"></a>

## IPropertyAccessEditor::MakeTextPath

Source/Editor/UnrealEd/Public/IPropertyAccessEditor.h, строка 485 · prototype

```
FText IPropertyAccessEditor::MakeTextPath(const TArray<FString> & InPath,const UStruct * InStruct=nullptr) const
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139785"></a>

## ISocketManager::GetSelectedSocket

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 16 · prototype

```
UStaticMeshSocket * ISocketManager::GetSelectedSocket() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139786"></a>

## ISocketManager::GetSelectedSockets

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 19 · prototype

```
TArray<UStaticMeshSocket * > ISocketManager::GetSelectedSockets() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139787"></a>

## ISocketManager::HasSelectedSockets

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 22 · prototype

```
bool ISocketManager::HasSelectedSockets() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139788"></a>

## ISocketManager::SetSelectedSocket

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 25 · prototype

```
void ISocketManager::SetSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139789"></a>

## ISocketManager::AddSelectedSocket

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 28 · prototype

```
void ISocketManager::AddSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139790"></a>

## ISocketManager::RemoveSelectedSocket

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 31 · prototype

```
void ISocketManager::RemoveSelectedSocket(const UStaticMeshSocket * InSelectedSocket)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139791"></a>

## ISocketManager::DeleteSelectedSocket

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 35 · prototype

```
void ISocketManager::DeleteSelectedSocket()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139792"></a>

## ISocketManager::DeleteSelectedSockets

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 38 · prototype

```
void ISocketManager::DeleteSelectedSockets()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139793"></a>

## ISocketManager::DuplicateSelectedSocket

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 42 · prototype

```
void ISocketManager::DuplicateSelectedSocket()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139794"></a>

## ISocketManager::DuplicateSelectedSockets

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 45 · prototype

```
void ISocketManager::DuplicateSelectedSockets()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139795"></a>

## ISocketManager::RequestRenameSelectedSocket

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 48 · prototype

```
void ISocketManager::RequestRenameSelectedSocket()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139796"></a>

## ISocketManager::UpdateStaticMesh

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 51 · prototype

```
void ISocketManager::UpdateStaticMesh()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1139797"></a>

## ISocketManager::CreateSocketManager

Source/Editor/UnrealEd/Public/ISocketManager.h, строка 54 · prototype

```
TSharedPtr<ISocketManager> ISocketManager::CreateSocketManager(TSharedPtr<class IStaticMeshEditor> InStaticMeshEditor,FSimpleDelegate InOnSocketSelectionChanged)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132655)

Комментарий исходника

```
Creates a socket manager instance.
```

<a id="sym-1139798"></a>

## FExistingMeshLodSectionData::FExistingMeshLodSectionData

Source/Editor/UnrealEd/Public/ImportUtils/SkelImport.h, строка 28 · function

```
FExistingMeshLodSectionData::FExistingMeshLodSectionData(FName InImportedMaterialSlotName,bool InbCastShadow,bool InbVisibleInRayTracing,bool InbRecomputeTangents,ESkinVertexColorChannel InRecomputeTangentsVertexMaskChannel,int32 InGenerateUpTo,bool InbDisabled)
```

AST · строки 28–36

```
29 Инициализирует — : ImportedMaterialSlotName(InImportedMaterialSlotName) , bCastShadow(InbCastShadow) , bVisibleInRayTracing(InbVisibleInRayTracing) , bRecomputeTangents(InbRecomputeTangents) , RecomputeTangentsVertexMaskChannel(InRecomputeTangentsVertexMaskChannel) , GenerateUpTo(InGenerateUpTo) , bDisabled(InbDisabled)
36 Пустое тело функции.
```

<a id="sym-1139799"></a>

## FStreamableRenderAssetData::Save

Source/Editor/UnrealEd/Public/ImportUtils/SkelImport.h, строка 54 · function

```
void FStreamableRenderAssetData::Save(const USkeletalMesh * SkeletalMesh)
```

AST · строки 54–60

```
56 Записывает в NumCinematicMipLevels значение SkeletalMesh->NumCinematicMipLevels
57 Записывает в NoRefStreamingLODBias значение SkeletalMesh->GetNoRefStreamingLODBias()
58 Записывает в NeverStream значение SkeletalMesh->NeverStream
59 Записывает в bGlobalForceMipLevelsToBeResident значение SkeletalMesh->bGlobalForceMipLevelsToBeResident
```

<a id="sym-1139800"></a>

## FStreamableRenderAssetData::Restore

Source/Editor/UnrealEd/Public/ImportUtils/SkelImport.h, строка 61 · function

```
void FStreamableRenderAssetData::Restore(USkeletalMesh * SkeletalMesh) const
```

AST · строки 61–67

```
63 Записывает в SkeletalMesh->NumCinematicMipLevels значение NumCinematicMipLevels
64 Вызывает SkeletalMesh->SetNoRefStreamingLODBias(NoRefStreamingLODBias)
65 Записывает в SkeletalMesh->NeverStream значение NeverStream
66 Записывает в SkeletalMesh->bGlobalForceMipLevelsToBeResident значение bGlobalForceMipLevelsToBeResident
```

<a id="sym-1139801"></a>

## SkeletalMeshImportUtils::SaveExistingSkelMeshData

Source/Editor/UnrealEd/Public/ImportUtils/SkeletalMeshImportUtils.h, строка 19 · prototype

```
TSharedPtr<FExistingSkelMeshData> SkeletalMeshImportUtils::SaveExistingSkelMeshData(USkeletalMesh * SourceSkeletalMesh,bool bSaveMaterials,int32 ReimportLODIndex)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129039)

Комментарий исходника

```
Backups the given SkeletalMesh into a FExistingSkelMeshData
```

<a id="sym-1139802"></a>

## SkeletalMeshImportUtils::RestoreExistingSkelMeshData

Source/Editor/UnrealEd/Public/ImportUtils/SkeletalMeshImportUtils.h, строка 22 · prototype

```
void SkeletalMeshImportUtils::RestoreExistingSkelMeshData(const TSharedPtr<const FExistingSkelMeshData> & MeshData,USkeletalMesh * SkeletalMesh,int32 ReimportLODIndex,bool bCanShowDialog,bool bImportSkinningOnly,bool bForceMaterialReset)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129043)

Комментарий исходника

```
Restore a backed up FExistingSkelMeshData into a SkeletalMesh asset
```

<a id="sym-1139803"></a>

## SkeletalMeshImportUtils::ProcessImportMeshInfluences

Source/Editor/UnrealEd/Public/ImportUtils/SkeletalMeshImportUtils.h, строка 24 · prototype

```
void SkeletalMeshImportUtils::ProcessImportMeshInfluences(FSkeletalMeshImportData & ImportData,const FString & SkeletalMeshName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129035)

<a id="sym-1139804"></a>

## SkeletalMeshImportUtils::ProcessImportMeshMaterials

Source/Editor/UnrealEd/Public/ImportUtils/SkeletalMeshImportUtils.h, строка 25 · prototype

```
void SkeletalMeshImportUtils::ProcessImportMeshMaterials(TArray<FSkeletalMaterial> & Materials,FSkeletalMeshImportData & ImportData)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129033)

<a id="sym-1139805"></a>

## SkeletalMeshImportUtils::ProcessImportMeshSkeleton

Source/Editor/UnrealEd/Public/ImportUtils/SkeletalMeshImportUtils.h, строка 26 · prototype

```
bool SkeletalMeshImportUtils::ProcessImportMeshSkeleton(const USkeleton * SkeletonAsset,FReferenceSkeleton & RefSkeleton,int32 & SkeletalDepth,FSkeletalMeshImportData & ImportData)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129034)

<a id="sym-1139806"></a>

## SkeletalMeshImportUtils::ApplySkinning

Source/Editor/UnrealEd/Public/ImportUtils/SkeletalMeshImportUtils.h, строка 27 · prototype

```
void SkeletalMeshImportUtils::ApplySkinning(USkeletalMesh * SkeletalMesh,FSkeletalMeshLODModel & SrcLODModel,FSkeletalMeshLODModel & DestLODModel)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129042)

<a id="sym-1139807"></a>

## StaticMeshImportUtils::DecomposeUCXMesh

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 108 · prototype

```
bool StaticMeshImportUtils::DecomposeUCXMesh(const TArray<FVector3f> & CollisionVertices,const TArray<int32> & CollisionFaceIdx,UBodySetup * BodySetup)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129058)

<a id="sym-1139808"></a>

## StaticMeshImportUtils::AddBoxGeomFromTris

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 123 · prototype

```
bool StaticMeshImportUtils::AddBoxGeomFromTris(const TArray<FPoly> & Tris,FKAggregateGeom * AggGeom,const TCHAR * ObjName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129059)

Комментарий исходника

```
Function for adding a box collision primitive to the supplied collision geometry based on the mesh of the box.

We keep a list of triangle normals found so far. For each normal direction,
we should have 2 distances from the origin (2 parallel box faces). If the
mesh is a box, we should have 3 distinct normal directions, and 2 distances
found for each. The difference between these distances should be the box
dimensions. The 3 directions give us the key axes, and therefore the
box transformation matrix. This shouldn't rely on any vertex-ordering on
the triangles (normals are compared +ve & -ve). It also shouldn't matter
about how many triangles make up each side (but it will take longer).
We get the centre of the box from the centre of its AABB.
```

<a id="sym-1139809"></a>

## StaticMeshImportUtils::AddSphereGeomFromVerts

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 132 · prototype

```
bool StaticMeshImportUtils::AddSphereGeomFromVerts(const TArray<FVector3f> & Verts,FKAggregateGeom * AggGeom,const TCHAR * ObjName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129060)

Комментарий исходника

```
Function for adding a sphere collision primitive to the supplied collision geometry based on a set of Verts.

Simply put an AABB around mesh and use that to generate center and radius.
It checks that the AABB is square, and that all vertices are either at the
center, or within 5% of the radius distance away.
```

<a id="sym-1139810"></a>

## StaticMeshImportUtils::AddCapsuleGeomFromVerts

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 134 · prototype

```
bool StaticMeshImportUtils::AddCapsuleGeomFromVerts(const TArray<FVector3f> & Verts,FKAggregateGeom * AggGeom,const TCHAR * ObjName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129061)

<a id="sym-1139811"></a>

## StaticMeshImportUtils::AddConvexGeomFromVertices

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 137 · prototype

```
bool StaticMeshImportUtils::AddConvexGeomFromVertices(const TArray<FVector3f> & Verts,FKAggregateGeom * AggGeom,const TCHAR * ObjName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129062)

Комментарий исходника

```
Utility for adding one convex hull from the given verts
```

<a id="sym-1139812"></a>

## StaticMeshImportUtils::SaveExistingStaticMeshData

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 139 · prototype

```
TSharedPtr<FExistingStaticMeshData> StaticMeshImportUtils::SaveExistingStaticMeshData(UStaticMesh * ExistingMesh,bool bImportMaterials,int32 LodIndex)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129063)

<a id="sym-1139813"></a>

## StaticMeshImportUtils::SaveExistingStaticMeshData

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 141 · prototype

```
TSharedPtr<FExistingStaticMeshData> StaticMeshImportUtils::SaveExistingStaticMeshData(UStaticMesh * ExistingMesh,UnFbx::FBXImportOptions * ImportOptions,int32 LodIndex)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129064)

<a id="sym-1139814"></a>

## StaticMeshImportUtils::RestoreExistingMeshSettings

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 144 · prototype

```
void StaticMeshImportUtils::RestoreExistingMeshSettings(const FExistingStaticMeshData * ExistingMesh,UStaticMesh * NewMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129066)

Комментарий исходника

```
This function is call before building the mesh when we do a re-import
```

<a id="sym-1139815"></a>

## StaticMeshImportUtils::UpdateSomeLodsImportMeshData

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 146 · prototype

```
void StaticMeshImportUtils::UpdateSomeLodsImportMeshData(UStaticMesh * NewMesh,TArray<int32> * ReimportLodList)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129067)

<a id="sym-1139816"></a>

## StaticMeshImportUtils::RestoreExistingMeshData

Source/Editor/UnrealEd/Public/ImportUtils/StaticMeshImportUtils.h, строка 148 · prototype

```
void StaticMeshImportUtils::RestoreExistingMeshData(const TSharedPtr<const FExistingStaticMeshData> & ExistingMeshDataPtr,UStaticMesh * NewMesh,int32 LodLevel,bool bCanShowDialog,bool bForceConflictingMaterialReset)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129069)

<a id="sym-1139817"></a>

## UEditorInstancedPlacementSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Public/Instances/EditorPlacementSettings.h, строка 20 · prototype

```
void UEditorInstancedPlacementSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129070)

<a id="sym-1139818"></a>

## UEditorInstancedPlacementSettings::PostLoad

Source/Editor/UnrealEd/Public/Instances/EditorPlacementSettings.h, строка 21 · prototype

```
void UEditorInstancedPlacementSettings::PostLoad()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129071)

<a id="sym-1139819"></a>

## UEditorInstancedPlacementSettings::Serialize

Source/Editor/UnrealEd/Public/Instances/EditorPlacementSettings.h, строка 22 · prototype

```
void UEditorInstancedPlacementSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129072)

<a id="sym-1139820"></a>

## UEditorInstancedPlacementSettings::RegisterISMDescriptors

Source/Editor/UnrealEd/Public/Instances/EditorPlacementSettings.h, строка 24 · prototype

```
void UEditorInstancedPlacementSettings::RegisterISMDescriptors(AInstancedPlacementPartitionActor * ParentPartitionActor,TSortedMap<int32,TArray<FTransform>> & ISMDefinition) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129073)

<a id="sym-1139821"></a>

## FFunctionFromNodeHelper::FunctionFromNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 66 · prototype

```
UFunction * FFunctionFromNodeHelper::FunctionFromNode(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129291)

<a id="sym-1139822"></a>

## FFunctionFromNodeHelper::FFunctionFromNodeHelper

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 68 · prototype

```
FFunctionFromNodeHelper::FFunctionFromNodeHelper(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129290)

<a id="sym-1139823"></a>

## FBasePinChangeHelper::NodeIsNotTransient

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 74 · function

```
bool FBasePinChangeHelper::NodeIsNotTransient(const UK2Node * Node)
```

AST · строки 74–79

```
76 Возвращает (NULL != Node) && !Node->HasAnyFlags(RF_Transient) && (NULL != Cast<UEdGraph>(Node->GetOuter()))
```

<a id="sym-1139824"></a>

## FBasePinChangeHelper::~FBasePinChangeHelper

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 81 · prototype

```
FBasePinChangeHelper::~FBasePinChangeHelper()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1139825"></a>

## FBasePinChangeHelper::EditCompositeTunnelNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 83 · function

```
void FBasePinChangeHelper::EditCompositeTunnelNode(class UK2Node_Tunnel * TunnelNode)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1139826"></a>

## FBasePinChangeHelper::EditMacroInstance

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 85 · function

```
void FBasePinChangeHelper::EditMacroInstance(class UK2Node_MacroInstance * MacroInstance,UBlueprint * Blueprint)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1139827"></a>

## FBasePinChangeHelper::EditCallSite

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 87 · function

```
void FBasePinChangeHelper::EditCallSite(class UK2Node_CallFunction * CallSite,UBlueprint * Blueprint)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1139828"></a>

## FBasePinChangeHelper::EditDelegates

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 89 · function

```
void FBasePinChangeHelper::EditDelegates(class UK2Node_BaseMCDelegate * CallSite,UBlueprint * Blueprint)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1139829"></a>

## FBasePinChangeHelper::EditCreateDelegates

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 91 · function

```
void FBasePinChangeHelper::EditCreateDelegates(class UK2Node_CreateDelegate * CallSite)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1139830"></a>

## FBasePinChangeHelper::Broadcast

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 93 · prototype

```
void FBasePinChangeHelper::Broadcast(UBlueprint * InBlueprint,class UK2Node_EditablePinBase * InTargetNode,UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129090)

<a id="sym-1139831"></a>

## FParamsChangedHelper::EditCompositeTunnelNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 102 · prototype

```
void FParamsChangedHelper::EditCompositeTunnelNode(class UK2Node_Tunnel * TunnelNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129091)

<a id="sym-1139832"></a>

## FParamsChangedHelper::EditMacroInstance

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 104 · prototype

```
void FParamsChangedHelper::EditMacroInstance(class UK2Node_MacroInstance * MacroInstance,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129092)

<a id="sym-1139833"></a>

## FParamsChangedHelper::EditCallSite

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 106 · prototype

```
void FParamsChangedHelper::EditCallSite(class UK2Node_CallFunction * CallSite,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129093)

<a id="sym-1139834"></a>

## FParamsChangedHelper::EditDelegates

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 108 · prototype

```
void FParamsChangedHelper::EditDelegates(class UK2Node_BaseMCDelegate * CallSite,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129094)

<a id="sym-1139835"></a>

## FParamsChangedHelper::EditCreateDelegates

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 110 · prototype

```
void FParamsChangedHelper::EditCreateDelegates(class UK2Node_CreateDelegate * CallSite)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129095)

<a id="sym-1139836"></a>

## FUCSComponentId::FUCSComponentId

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 117 · prototype

```
FUCSComponentId::FUCSComponentId(const class UK2Node_AddComponent * UCSNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129096)

<a id="sym-1139837"></a>

## FUCSComponentId::GetAssociatedGuid

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 118 · function

```
FGuid FUCSComponentId::GetAssociatedGuid() const
```

AST · строки 118–118

```
118 Возвращает GraphNodeGuid
```

<a id="sym-1139838"></a>

## FCompilerRelevantNodeLink::FCompilerRelevantNodeLink

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 131 · function

```
FCompilerRelevantNodeLink::FCompilerRelevantNodeLink(UK2Node * InNode,UEdGraphPin * InLinkedPin)
```

AST · строки 131–135

```
132 Инициализирует — : Node(InNode) , LinkedPin(InLinkedPin)
134 Пустое тело функции.
```

<a id="sym-1139839"></a>

## FBlueprintEditorUtils::RefreshAllNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 148 · prototype

```
void FBlueprintEditorUtils::RefreshAllNodes(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129099)

Комментарий исходника

```
Schedules and refreshes all nodes in the blueprint, making sure that nodes that affect function signatures get regenerated first
```

<a id="sym-1139840"></a>

## FBlueprintEditorUtils::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 151 · prototype

```
FBlueprintEditorUtils::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRefreshAllNodes,UBlueprint *)
```

Явное объявление · строки 151–151

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRefreshAllNodes,UBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139841"></a>

## FBlueprintEditorUtils::ReconstructAllNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 157 · prototype

```
void FBlueprintEditorUtils::ReconstructAllNodes(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129100)

Комментарий исходника

```
Reconstructs all nodes in the blueprint, node reconstruction order determined by FCompareNodePriority.
```

<a id="sym-1139842"></a>

## FBlueprintEditorUtils::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 160 · prototype

```
FBlueprintEditorUtils::DECLARE_MULTICAST_DELEGATE_OneParam(FOnReconstructAllNodes,UBlueprint *)
```

Явное объявление · строки 160–160

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReconstructAllNodes,UBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1139843"></a>

## FBlueprintEditorUtils::RefreshExternalBlueprintDependencyNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 166 · prototype

```
void FBlueprintEditorUtils::RefreshExternalBlueprintDependencyNodes(UBlueprint * Blueprint,UStruct * RefreshOnlyChild=NULL)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129102)

Комментарий исходника

```
Optimized refresh of nodes that depend on external blueprints.  Refreshes the nodes, but does not recompile the skeleton class
```

<a id="sym-1139844"></a>

## FBlueprintEditorUtils::RefreshGraphNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 173 · prototype

```
void FBlueprintEditorUtils::RefreshGraphNodes(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129103)

Комментарий исходника

```
Refresh the nodes of an individual graph.

@param	Graph	The graph to refresh.
```

<a id="sym-1139845"></a>

## FBlueprintEditorUtils::ReplaceDeprecatedNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 178 · prototype

```
void FBlueprintEditorUtils::ReplaceDeprecatedNodes(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129101)

Комментарий исходника

```
Replaces any deprecated nodes with new ones
```

<a id="sym-1139846"></a>

## FBlueprintEditorUtils::PreloadMembers

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 183 · prototype

```
void FBlueprintEditorUtils::PreloadMembers(UObject * InObject)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129104)

Комментарий исходника

```
Preloads the object and all the members it owns (nodes, pins, etc)
```

<a id="sym-1139847"></a>

## FBlueprintEditorUtils::PreloadConstructionScript

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 188 · prototype

```
void FBlueprintEditorUtils::PreloadConstructionScript(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129105)

Комментарий исходника

```
Preloads the construction script, and all templates therein, for the given Blueprint object
```

<a id="sym-1139848"></a>

## FBlueprintEditorUtils::PreloadConstructionScript

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 193 · prototype

```
void FBlueprintEditorUtils::PreloadConstructionScript(USimpleConstructionScript * SimpleConstructionScript)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129106)

Комментарий исходника

```
Preloads the given construction script, and all templates therein
```

<a id="sym-1139849"></a>

## FBlueprintEditorUtils::PatchNewCDOIntoLinker

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 198 · prototype

```
void FBlueprintEditorUtils::PatchNewCDOIntoLinker(UObject * CDO,FLinkerLoad * Linker,int32 ExportIndex,FUObjectSerializeContext * InLoadContext)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129107)

Комментарий исходника

```
Helper function to patch the new CDO into the linker where the old one existed
```

<a id="sym-1139850"></a>

## FBlueprintEditorUtils::RemoveStaleFunctions

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 203 · prototype

```
void FBlueprintEditorUtils::RemoveStaleFunctions(UBlueprintGeneratedClass * Class,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129122)

Комментарий исходника

```
Procedure used to remove old function implementations and child properties from data only blueprints.
```

<a id="sym-1139851"></a>

## FBlueprintEditorUtils::RefreshVariables

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 208 · prototype

```
void FBlueprintEditorUtils::RefreshVariables(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129123)

Комментарий исходника

```
Synchronizes Blueprint's GeneratedClass's properties with the NewVariable declarations in the blueprint
```

<a id="sym-1139852"></a>

## FBlueprintEditorUtils::PreloadBlueprintSpecificData

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 211 · prototype

```
void FBlueprintEditorUtils::PreloadBlueprintSpecificData(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129124)

Комментарий исходника

```
Helper function to punch through and honor UAnimGraphNode_Base::PreloadRequiredAssets, which formerly relied on loading assets during compile
```

<a id="sym-1139853"></a>

## FBlueprintEditorUtils::LinkExternalDependencies

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 216 · prototype

```
void FBlueprintEditorUtils::LinkExternalDependencies(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129125)

Комментарий исходника

```
Links external dependencies
```

<a id="sym-1139854"></a>

## FBlueprintEditorUtils::PatchCDOSubobjectsIntoExport

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 219 · prototype

```
void FBlueprintEditorUtils::PatchCDOSubobjectsIntoExport(UObject * PreviousCDO,UObject * NewCDO)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129127)

<a id="sym-1139855"></a>

## FBlueprintEditorUtils::RecreateClassMetaData

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 222 · prototype

```
void FBlueprintEditorUtils::RecreateClassMetaData(UBlueprint * Blueprint,UClass * Class,bool bRemoveExistingMetaData)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129126)

Комментарий исходника

```
Recreates class meta data
```

<a id="sym-1139856"></a>

## FBlueprintEditorUtils::PropagateParentBlueprintDefaults

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 227 · prototype

```
void FBlueprintEditorUtils::PropagateParentBlueprintDefaults(UClass * ClassToPropagate)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129130)

Комментарий исходника

```
Copies the default properties of all parent blueprint classes in the chain to the specified blueprint's skeleton CDO
```

<a id="sym-1139857"></a>

## FBlueprintEditorUtils::PostDuplicateBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 230 · prototype

```
void FBlueprintEditorUtils::PostDuplicateBlueprint(UBlueprint * Blueprint,bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129131)

Комментарий исходника

```
Called on a Blueprint after it has been duplicated
```

<a id="sym-1139858"></a>

## FBlueprintEditorUtils::RemoveGeneratedClasses

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 233 · prototype

```
void FBlueprintEditorUtils::RemoveGeneratedClasses(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129134)

Комментарий исходника

```
Consigns the blueprint's generated classes to oblivion
```

<a id="sym-1139859"></a>

## FBlueprintEditorUtils::FindBlueprintForNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 241 · prototype

```
UBlueprint * FBlueprintEditorUtils::FindBlueprintForNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129142)

Комментарий исходника

```
Helper function to get the blueprint that ultimately owns a node.

@param	InNode	Node to find the blueprint for.
@return	The corresponding blueprint or NULL.
```

<a id="sym-1139860"></a>

## FBlueprintEditorUtils::FindBlueprintForNodeChecked

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 250 · prototype

```
TNotNull<UBlueprint * > FBlueprintEditorUtils::FindBlueprintForNodeChecked(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129143)

Комментарий исходника

```
Helper function to get the blueprint that ultimately owns a node.
This will assert if the node is inside a deleted graph.

@param	InNode	Node to find the blueprint for.
@return	A valid blueprint.
```

<a id="sym-1139861"></a>

## FBlueprintEditorUtils::FindBlueprintForGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 258 · prototype

```
UBlueprint * FBlueprintEditorUtils::FindBlueprintForGraph(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129144)

Комментарий исходника

```
Helper function to get the blueprint that ultimately owns a graph.

@param	InGraph	Graph to find the blueprint for.
@return	The corresponding blueprint or NULL.
```

<a id="sym-1139862"></a>

## FBlueprintEditorUtils::FindBlueprintForGraphChecked

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 267 · prototype

```
TNotNull<UBlueprint * > FBlueprintEditorUtils::FindBlueprintForGraphChecked(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129145)

Комментарий исходника

```
Helper function to get the blueprint that ultimately owns a graph.
This will assert if the graph is for a deleted function.

@param	InGraph	Graph to find the blueprint for.
@return	A valid blueprint.
```

<a id="sym-1139863"></a>

## FBlueprintEditorUtils::GetSkeletonClass

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 270 · prototype

```
UClass * FBlueprintEditorUtils::GetSkeletonClass(UClass * FromClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129146)

Комментарий исходника

```
Helper function to get the SkeletonClass, returns nullptr for UClasses that are not generated by a UBlueprint
```

<a id="sym-1139864"></a>

## FBlueprintEditorUtils::GetSkeletonClass

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 271 · prototype

```
const UClass * FBlueprintEditorUtils::GetSkeletonClass(const UClass * FromClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129147)

<a id="sym-1139865"></a>

## FBlueprintEditorUtils::GetMostUpToDateClass

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 274 · prototype

```
UClass * FBlueprintEditorUtils::GetMostUpToDateClass(UClass * FromClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129148)

Комментарий исходника

```
Helper function to get the most up to date class , returns FromClass for native types, SkeletonClass for UBlueprint generated classes
```

<a id="sym-1139866"></a>

## FBlueprintEditorUtils::GetMostUpToDateClass

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 275 · prototype

```
const UClass * FBlueprintEditorUtils::GetMostUpToDateClass(const UClass * FromClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129149)

<a id="sym-1139867"></a>

## FBlueprintEditorUtils::PropertyStillExists

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 278 · prototype

```
bool FBlueprintEditorUtils::PropertyStillExists(FProperty * Property)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129150)

Комментарий исходника

```
Looks at the most up to data class and returns whether the given property exists in it as well
```

<a id="sym-1139868"></a>

## FBlueprintEditorUtils::GetMostUpToDateProperty

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 281 · prototype

```
FProperty * FBlueprintEditorUtils::GetMostUpToDateProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129151)

Комментарий исходника

```
Returns the skeleton version of the property, skeleton classes are often more up to date than the authoritative GeneratedClass
```

<a id="sym-1139869"></a>

## FBlueprintEditorUtils::GetMostUpToDateProperty

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 282 · prototype

```
const FProperty * FBlueprintEditorUtils::GetMostUpToDateProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129152)

<a id="sym-1139870"></a>

## FBlueprintEditorUtils::GetMostUpToDateFunction

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 284 · prototype

```
UFunction * FBlueprintEditorUtils::GetMostUpToDateFunction(UFunction * Function)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129153)

<a id="sym-1139871"></a>

## FBlueprintEditorUtils::GetMostUpToDateFunction

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 285 · prototype

```
const UFunction * FBlueprintEditorUtils::GetMostUpToDateFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129154)

<a id="sym-1139872"></a>

## FBlueprintEditorUtils::UpdateDelegatesInBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 290 · prototype

```
void FBlueprintEditorUtils::UpdateDelegatesInBlueprint(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129135)

Комментарий исходника

```
Updates sources of delegates.
```

<a id="sym-1139873"></a>

## FBlueprintEditorUtils::ShouldRegenerateBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 296 · prototype

```
bool FBlueprintEditorUtils::ShouldRegenerateBlueprint(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129140)

Комментарий исходника

```
Whether or not the blueprint should regenerate its class on load or not.  This prevents macros and other BP types not marked for reconstruction from being recompiled all the time
```

<a id="sym-1139874"></a>

## FBlueprintEditorUtils::IsCompileOnLoadDisabled

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 299 · prototype

```
bool FBlueprintEditorUtils::IsCompileOnLoadDisabled(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129141)

Комментарий исходника

```
Returns true if compilation for the given blueprint has been disabled
```

<a id="sym-1139875"></a>

## FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 307 · prototype

```
void FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129136)

Комментарий исходника

```
Blueprint has structurally changed (added/removed functions, graphs, etc...). Performs the following actions:
 - Recompiles the skeleton class.
 - Notifies any observers.
 - Marks the package as dirty.
```

<a id="sym-1139876"></a>

## FBlueprintEditorUtils::MarkBlueprintAsModified

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 317 · prototype

```
void FBlueprintEditorUtils::MarkBlueprintAsModified(UBlueprint * Blueprint,FPropertyChangedEvent PropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

[Разбор связанной реализации](symbols-1130.md#sym-1129137)

Комментарий исходника

```
Blueprint has changed in some manner that invalidates the compiled data (link made/broken, default value changed, etc...)
 - Marks the blueprint as status unknown
 - Marks the package as dirty

@param	Blueprint				The Blueprint to mark as modified
@param	PropertyChangedEvent	Used when marking the blueprint as modified due to a changed property (optional)
```

<a id="sym-1139877"></a>

## FBlueprintEditorUtils::RecompileBeforeSaveIfNeeded

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 324 · prototype

```
void FBlueprintEditorUtils::RecompileBeforeSaveIfNeeded(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129138)

Комментарий исходника

```
Handles regenerating a blueprint class such that it is in a good state for saving, currently this is 
required to get UserDefinedStruct types up to date before saving. It's likely that there may be
other situations that require fixup in this way.
```

<a id="sym-1139878"></a>

## FBlueprintEditorUtils::IsGraphNameUnique

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 327 · prototype

```
bool FBlueprintEditorUtils::IsGraphNameUnique(UObject * InOuter,const FName & InName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129155)

Комментарий исходника

```
See whether or not the specified graph name / entry point name is unique
```

<a id="sym-1139879"></a>

## FBlueprintEditorUtils::CreateNewGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 338 · prototype

```
class:UEdGraph * FBlueprintEditorUtils::CreateNewGraph(UObject * ParentScope,const FName & GraphName,TSubclassOf<class UEdGraph> GraphClass,TSubclassOf<class UEdGraphSchema> SchemaClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129156)

Комментарий исходника

```
Creates a new empty graph.

@param	ParentScope		The outer of the new graph (typically a blueprint).
@param	GraphName		Name of the graph to add.
@param	SchemaClass		Schema to use for the new graph.

@return	null if it fails, else.
```

<a id="sym-1139880"></a>

## FBlueprintEditorUtils::CreateMatchingFunction

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 346 · prototype

```
void FBlueprintEditorUtils::CreateMatchingFunction(UK2Node_CallFunction * InNode,TSubclassOf<class UEdGraphSchema> InSchemaClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129157)

Комментарий исходника

```
Creates a new function graph with a signature that matches InNode

@param InNode        Node to copy signature from
@param InSchemaClass The schema for the new graph
```

<a id="sym-1139881"></a>

## FBlueprintEditorUtils::CreateFunctionGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 354 · function

```
void FBlueprintEditorUtils::CreateFunctionGraph(UBlueprint * Blueprint,class UEdGraph * Graph,bool bIsUserCreated,SignatureType * SignatureFromObject)
```

AST · строки 354–391

```
357 Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
358 Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(Graph->GetSchema());
360 Вызывает Schema->CreateDefaultNodesForGraph(*Graph)
362 Если ( K2Schema != NULL )
364   Вызывает K2Schema->CreateFunctionGraphTerminators(*Graph, SignatureFromObject)
366   Если ( bIsUserCreated )
369     Объявляет — int32 ExtraFunctionFlags = ( FUNC_BlueprintCallable | FUNC_BlueprintEvent | FUNC_Public );
370     Если ( BPTYPE_FunctionLibrary == Blueprint->BlueprintType )
372       Обновляет ExtraFunctionFlags операцией |= с FUNC_Static
374     Если ( BPTYPE_Const == Blueprint->BlueprintType )
376       Обновляет ExtraFunctionFlags операцией |= с FUNC_Const
380     Вызывает K2Schema->MarkFunctionEntryAsEditable(Graph, true)
381     Если ( IsEditorUtilityBlueprint( Blueprint ))
383       Если ( FKismetUserDeclaredFunctionMetadata* MetaData = GetGraphFunctionMetaData( Graph ))
385         Записывает в MetaData->bCallInEditor значение true
388     Вызывает K2Schema->AddExtraFunctionFlags(Graph, ExtraFunctionFlags)
```

<a id="sym-1139882"></a>

## FBlueprintEditorUtils::AddFunctionGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 399 · function

```
void FBlueprintEditorUtils::AddFunctionGraph(UBlueprint * Blueprint,class UEdGraph * Graph,bool bIsUserCreated,SignatureType * SignatureFromObject)
```

AST · строки 399–409

```
401 Вызывает CreateFunctionGraph(Blueprint, Graph, bIsUserCreated, SignatureFromObject)
403 Вызывает Blueprint->FunctionGraphs.Add(Graph)
406 Вызывает ValidateBlueprintChildVariables(Blueprint, Graph->GetFName())
408 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-1139883"></a>

## FBlueprintEditorUtils::IsFunctionConvertableToEvent

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 416 · prototype

```
bool FBlueprintEditorUtils::IsFunctionConvertableToEvent(UBlueprint * const BlueprintObj,UFunction * const Function)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129158)

Комментарий исходника

```
Check if the blueprint and function are valid options for conversion to an event (BP is not a function library)

@return	True if this function can be converted to a custom event
```

<a id="sym-1139884"></a>

## FBlueprintEditorUtils::GetOverrideFunctionClass

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 427 · prototype

```
UClass * const FBlueprintEditorUtils::GetOverrideFunctionClass(UBlueprint * Blueprint,const FName FuncName,UFunction ** OutFunction=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129163)

Комментарий исходника

```
Get the override class of a given function from its name

@param Blueprint		Blueprint to check the function on
@param FuncName		Name of the function
@param OutFunction	The function that has this name

@return The override class of a given function
```

<a id="sym-1139885"></a>

## FBlueprintEditorUtils::AddMacroGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 430 · prototype

```
void FBlueprintEditorUtils::AddMacroGraph(UBlueprint * Blueprint,class UEdGraph * Graph,bool bIsUserCreated,UClass * SignatureFromClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129164)

Комментарий исходника

```
Adds a macro graph to this blueprint.  If bIsUserCreated is true, the entry/exit nodes will be editable. SignatureFromClass is used to find signature for entry/exit nodes if using an existing signature.
```

<a id="sym-1139886"></a>

## FBlueprintEditorUtils::AddInterfaceGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 433 · prototype

```
void FBlueprintEditorUtils::AddInterfaceGraph(UBlueprint * Blueprint,class UEdGraph * Graph,UClass * InterfaceClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129165)

Комментарий исходника

```
Adds an interface graph to this blueprint
```

<a id="sym-1139887"></a>

## FBlueprintEditorUtils::AddUbergraphPage

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 436 · prototype

```
void FBlueprintEditorUtils::AddUbergraphPage(UBlueprint * Blueprint,class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129166)

Комментарий исходника

```
Adds an ubergraph page to this blueprint
```

<a id="sym-1139888"></a>

## FBlueprintEditorUtils::GetUbergraphFunctionName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 439 · prototype

```
FName FBlueprintEditorUtils::GetUbergraphFunctionName(const UBlueprint * ForBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129167)

Комментарий исходника

```
Returns the name of the Ubergraph Function that the provided blueprint uses
```

<a id="sym-1139889"></a>

## FBlueprintEditorUtils::AddDomainSpecificGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 442 · prototype

```
void FBlueprintEditorUtils::AddDomainSpecificGraph(UBlueprint * Blueprint,class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129168)

Комментарий исходника

```
Adds a domain-specific graph to this blueprint
```

<a id="sym-1139890"></a>

## FBlueprintEditorUtils::RemoveGraphs

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 449 · prototype

```
void FBlueprintEditorUtils::RemoveGraphs(UBlueprint * Blueprint,const TArray<class UEdGraph * > & GraphsToRemove)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129169)

Комментарий исходника

```
Remove the supplied set of graphs from the Blueprint.

@param	GraphsToRemove	The graphs to remove.
```

<a id="sym-1139891"></a>

## FBlueprintEditorUtils::RemoveGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 458 · prototype

```
void FBlueprintEditorUtils::RemoveGraph(UBlueprint * Blueprint,class UEdGraph * GraphToRemove,EGraphRemoveFlags::Type Flags=EGraphRemoveFlags::Default)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129171)

Комментарий исходника

```
Removes the supplied graph from the Blueprint.

@param Blueprint			The blueprint containing the graph
@param GraphToRemove		The graph to remove.
@param Flags				Options to control the removal process
```

<a id="sym-1139892"></a>

## FBlueprintEditorUtils::RenameGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 467 · prototype

```
void FBlueprintEditorUtils::RenameGraph(class UEdGraph * Graph,const FString & NewName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129172)

Комментарий исходника

```
Tries to rename the supplied graph.
Cleans up function entry node if one exists and marks objects for modification

@param Graph				The graph to rename.
@param NewName			The new name for the graph
```

<a id="sym-1139893"></a>

## FBlueprintEditorUtils::RenameGraphWithSuggestion

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 475 · prototype

```
void FBlueprintEditorUtils::RenameGraphWithSuggestion(class UEdGraph * Graph,TSharedPtr<class INameValidatorInterface> NameValidator,const FString & DesiredName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129175)

Комментарий исходника

```
Renames the graph of the supplied node with a valid name based off of the suggestion.

@param GraphNode			The node of the graph to rename.
@param DesiredName		The initial form of the name to try
```

<a id="sym-1139894"></a>

## FBlueprintEditorUtils::RemoveNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 483 · prototype

```
void FBlueprintEditorUtils::RemoveNode(UBlueprint * Blueprint,UEdGraphNode * Node,bool bDontRecompile=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129176)

Комментарий исходника

```
Removes the supplied node from the Blueprint.

@param Node				The node to remove.
@param bDontRecompile	If true, the blueprint will not be marked as modified, and will not be recompiled.  Useful for if you are removing several node at once, and don't want to recompile each time
```

<a id="sym-1139895"></a>

## FBlueprintEditorUtils::GetTopLevelGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 492 · prototype

```
UEdGraph * FBlueprintEditorUtils::GetTopLevelGraph(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129177)

Комментарий исходника

```
Returns the graph's top level graph (climbing up the hierarchy until there are no more graphs)

@param InGraph		The graph to find the parent of

@return				The top level graph
```

<a id="sym-1139896"></a>

## FBlueprintEditorUtils::IsGraphReadOnly

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 495 · prototype

```
bool FBlueprintEditorUtils::IsGraphReadOnly(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129178)

Комментарий исходника

```
Determines if the graph is ReadOnly, this differs from editable in that it is never expected to be edited and is in a read-only state
```

<a id="sym-1139897"></a>

## FBlueprintEditorUtils::FindOverrideForFunction

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 498 · prototype

```
UK2Node_Event * FBlueprintEditorUtils::FindOverrideForFunction(const UBlueprint * Blueprint,const UClass * SignatureClass,FName SignatureName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129179)

Комментарий исходника

```
Look to see if an event already exists to override a particular function
```

<a id="sym-1139898"></a>

## FBlueprintEditorUtils::FindCustomEventNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 501 · prototype

```
UK2Node_Event * FBlueprintEditorUtils::FindCustomEventNode(const UBlueprint * Blueprint,FName const CustomName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129180)

Комментарий исходника

```
Find the Custom Event if it already exists in the Blueprint
```

<a id="sym-1139899"></a>

## FBlueprintEditorUtils::GetAllNodesOfClass

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 505 · function

```
void FBlueprintEditorUtils::GetAllNodesOfClass(const UBlueprint * Blueprint,TArray<T * > & OutNodes)
```

AST · строки 505–516

```
507 Объявляет — TArray<UEdGraph*> AllGraphs;
508 Вызывает Blueprint->GetAllGraphs(AllGraphs)
509 Цикл — for(int32 i=0; i<AllGraphs.Num(); i++)
511   Вызывает check(AllGraphs[i] != NULL)
512   Объявляет — TArray<T*> GraphNodes;
513   Вызывает AllGraphs[i]->GetNodesOfClass<T>(GraphNodes)
514   Вызывает OutNodes.Append(GraphNodes)
```

<a id="sym-1139900"></a>

## FBlueprintEditorUtils::GetAllNodesOfClassEx

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 520 · function

```
void FBlueprintEditorUtils::GetAllNodesOfClassEx(const UBlueprint * Blueprint,TArray<ArrayClassType * > & OutNodes)
```

AST · строки 520–529

```
522 Объявляет — TArray<UEdGraph*> AllGraphs;
523 Вызывает Blueprint->GetAllGraphs(AllGraphs)
524 Перебор — for(UEdGraph* Graph : AllGraphs)
526   Вызывает check(Graph != nullptr)
527   Вызывает Graph->GetNodesOfClassEx<MinNodeType, ArrayClassType>(OutNodes)
```

<a id="sym-1139901"></a>

## FBlueprintEditorUtils::GetNodeByGUID

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 539 · function

```
UEdGraphNode * FBlueprintEditorUtils::GetNodeByGUID(const UBlueprint * InBlueprint,const FGuid & InNodeGuid)
```

AST · строки 539–552

```
541 Объявляет — TArray<UEdGraphNode*> GraphNodes;
542 Вызывает GetAllNodesOfClass(InBlueprint, GraphNodes)
544 Перебор — for(UEdGraphNode* GraphNode : GraphNodes)
546   Если (GraphNode->NodeGuid == InNodeGuid)
548     Возвращает GraphNode
551 Возвращает nullptr
```

<a id="sym-1139902"></a>

## FBlueprintEditorUtils::GatherDependencies

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 555 · prototype

```
void FBlueprintEditorUtils::GatherDependencies(const UBlueprint * Blueprint,TSet<TWeakObjectPtr<UBlueprint>> & OutDependencies,TSet<TWeakObjectPtr<UStruct>> & OutUDSDependencies)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129181)

Комментарий исходника

```
Gather all bps that Blueprint depends on
```

<a id="sym-1139903"></a>

## FBlueprintEditorUtils::GetDependentBlueprints

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 558 · prototype

```
void FBlueprintEditorUtils::GetDependentBlueprints(UBlueprint * Blueprint,TArray<UBlueprint * > & DependentBlueprints)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129185)

Комментарий исходника

```
Returns cached a list of loaded Blueprints that are dependent on the given Blueprint.
```

<a id="sym-1139904"></a>

## FBlueprintEditorUtils::FindDependentBlueprints

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 561 · prototype

```
void FBlueprintEditorUtils::FindDependentBlueprints(UBlueprint * Blueprint,TArray<UBlueprint * > & DependentBlueprints)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129186)

Комментарий исходника

```
Searches the reference graph to find blueprints that are dependent on this BP
```

<a id="sym-1139905"></a>

## FBlueprintEditorUtils::EnsureCachedDependenciesUpToDate

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 564 · prototype

```
void FBlueprintEditorUtils::EnsureCachedDependenciesUpToDate(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129184)

Комментарий исходника

```
Ensures, that CachedDependencies in BP are up to date
```

<a id="sym-1139906"></a>

## FBlueprintEditorUtils::IsGraphIntermediate

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 567 · prototype

```
bool FBlueprintEditorUtils::IsGraphIntermediate(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129191)

Комментарий исходника

```
returns if a graph is an intermediate build product
```

<a id="sym-1139907"></a>

## FBlueprintEditorUtils::IsDataOnlyBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 570 · prototype

```
bool FBlueprintEditorUtils::IsDataOnlyBlueprint(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129192)

Комментарий исходника

```
@return true if the blueprint does not contain any special logic or variables or other elements that require a full compile.
```

<a id="sym-1139908"></a>

## FBlueprintEditorUtils::IsBlueprintConst

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 573 · prototype

```
bool FBlueprintEditorUtils::IsBlueprintConst(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129193)

Комментарий исходника

```
Returns whether or not the blueprint is const during execution
```

<a id="sym-1139909"></a>

## FBlueprintEditorUtils::IsEditorUtilityBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 576 · prototype

```
bool FBlueprintEditorUtils::IsEditorUtilityBlueprint(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129194)

Комментарий исходника

```
Returns whether or not the blueprint is an editor utility blueprint or widget
```

<a id="sym-1139910"></a>

## FBlueprintEditorUtils::IsActorBased

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 583 · prototype

```
bool FBlueprintEditorUtils::IsActorBased(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129195)

Комментарий исходника

```
Whether or not this is an actor-based blueprint, and supports features like the uber-graph, components, etc

@return	Whether or not this is an actor based blueprint
```

<a id="sym-1139911"></a>

## FBlueprintEditorUtils::IsComponentBased

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 588 · prototype

```
bool FBlueprintEditorUtils::IsComponentBased(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129196)

Комментарий исходника

```
@return Whether or not this is a component-based blueprint
```

<a id="sym-1139912"></a>

## FBlueprintEditorUtils::IsInterfaceBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 595 · prototype

```
bool FBlueprintEditorUtils::IsInterfaceBlueprint(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129199)

Комментарий исходника

```
Whether or not this blueprint is an interface, used only for defining functions to implement

@return	Whether or not this is an interface blueprint
```

<a id="sym-1139913"></a>

## FBlueprintEditorUtils::IsInterfaceGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 602 · prototype

```
bool FBlueprintEditorUtils::IsInterfaceGraph(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129200)

Комментарий исходника

```
Whether or not this graph is an interface graph (i.e. is from an interface blueprint)

@return	Whether or not this is an interface graph
```

<a id="sym-1139914"></a>

## FBlueprintEditorUtils::IsLevelScriptBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 609 · prototype

```
bool FBlueprintEditorUtils::IsLevelScriptBlueprint(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129201)

Комментарий исходника

```
Whether or not this blueprint is an interface, used only for defining functions to implement

@return	Whether or not this is a level script blueprint
```

<a id="sym-1139915"></a>

## FBlueprintEditorUtils::IsParentClassABlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 612 · prototype

```
bool FBlueprintEditorUtils::IsParentClassABlueprint(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129202)

Комментарий исходника

```
Returns whether the parent class of the specified blueprint is also a blueprint
```

<a id="sym-1139916"></a>

## FBlueprintEditorUtils::IsParentClassAnEditableBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 615 · prototype

```
bool FBlueprintEditorUtils::IsParentClassAnEditableBlueprint(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129203)

Комментарий исходника

```
Returns whether the parent class of the specified blueprint is an editable blueprint
```

<a id="sym-1139917"></a>

## FBlueprintEditorUtils::IsAnonymousBlueprintClass

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 622 · prototype

```
bool FBlueprintEditorUtils::IsAnonymousBlueprintClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129204)

Комментарий исходника

```
Whether or not this class represents a class generated by an anonymous actor class stored in a level 

@return	Whether or not this is an anonymous blueprint
```

<a id="sym-1139918"></a>

## FBlueprintEditorUtils::CanClassGenerateEvents

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 628 · prototype

```
bool FBlueprintEditorUtils::CanClassGenerateEvents(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129207)

Комментарий исходника

```
Checks for events in the argument class
@param Class	The class to check for events.
```

<a id="sym-1139919"></a>

## FBlueprintEditorUtils::CanCreateChildBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 633 · prototype

```
bool FBlueprintEditorUtils::CanCreateChildBlueprint(const UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129208)

Комментарий исходника

```
Returns true if this blueprint can have a child class created based on it
```

<a id="sym-1139920"></a>

## FBlueprintEditorUtils::GetLevelFromBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 640 · prototype

```
class:ULevel * FBlueprintEditorUtils::GetLevelFromBlueprint(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129205)

Комментарий исходника

```
If a blueprint is directly tied to a level (level script and anonymous blueprints), this will return a pointer to that level

@return	The level, if any, tied to this blueprint
```

<a id="sym-1139921"></a>

## FBlueprintEditorUtils::SupportsConstructionScript

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 643 · prototype

```
bool FBlueprintEditorUtils::SupportsConstructionScript(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129206)

Комментарий исходника

```
Do we support construction scripts
```

<a id="sym-1139922"></a>

## FBlueprintEditorUtils::FindUserConstructionScript

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 646 · prototype

```
UEdGraph * FBlueprintEditorUtils::FindUserConstructionScript(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129209)

Комментарий исходника

```
Returns the user construction script, if any
```

<a id="sym-1139923"></a>

## FBlueprintEditorUtils::FindEventGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 649 · prototype

```
UEdGraph * FBlueprintEditorUtils::FindEventGraph(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129210)

Комментарий исходника

```
Returns the event graph, if any
```

<a id="sym-1139924"></a>

## FBlueprintEditorUtils::IsEventGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 652 · prototype

```
bool FBlueprintEditorUtils::IsEventGraph(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129211)

Комментарий исходника

```
Checks if given graph is an event graph
```

<a id="sym-1139925"></a>

## FBlueprintEditorUtils::IsTunnelInstanceNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 655 · prototype

```
bool FBlueprintEditorUtils::IsTunnelInstanceNode(const UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129212)

Комментарий исходника

```
Checks if given node is a tunnel instance node
```

<a id="sym-1139926"></a>

## FBlueprintEditorUtils::DoesBlueprintDeriveFrom

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 658 · prototype

```
bool FBlueprintEditorUtils::DoesBlueprintDeriveFrom(const UBlueprint * Blueprint,UClass * TestClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129213)

Комментарий исходника

```
See if a class is the one generated by this blueprint
```

<a id="sym-1139927"></a>

## FBlueprintEditorUtils::DoesBlueprintContainField

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 661 · prototype

```
bool FBlueprintEditorUtils::DoesBlueprintContainField(const UBlueprint * Blueprint,UField * TestField)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129214)

Комментарий исходника

```
See if a field (property, function etc) is part of the blueprint chain, or
```

<a id="sym-1139928"></a>

## FBlueprintEditorUtils::DoesSupportOverridingFunctions

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 664 · prototype

```
bool FBlueprintEditorUtils::DoesSupportOverridingFunctions(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129215)

Комментарий исходника

```
Returns whether or not the blueprint supports overriding functions
```

<a id="sym-1139929"></a>

## FBlueprintEditorUtils::DoesSupportTimelines

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 667 · prototype

```
bool FBlueprintEditorUtils::DoesSupportTimelines(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129216)

Комментарий исходника

```
Returns whether or not the blueprint supports timelines
```

<a id="sym-1139930"></a>

## FBlueprintEditorUtils::DoesSupportEventGraphs

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 670 · prototype

```
bool FBlueprintEditorUtils::DoesSupportEventGraphs(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129217)

Комментарий исходника

```
Returns whether or not the blueprint supports event graphs
```

<a id="sym-1139931"></a>

## FBlueprintEditorUtils::DoesSupportImplementingInterfaces

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 673 · prototype

```
bool FBlueprintEditorUtils::DoesSupportImplementingInterfaces(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129218)

Комментарий исходника

```
Returns whether or not the blueprint supports implementing interfaces
```

<a id="sym-1139932"></a>

## FBlueprintEditorUtils::DoesSupportComponents

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 676 · prototype

```
bool FBlueprintEditorUtils::DoesSupportComponents(UBlueprint const * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129219)

Комментарий исходника

```
Returns whether or not the blueprint supports components
```

<a id="sym-1139933"></a>

## FBlueprintEditorUtils::DoesSupportDefaults

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 679 · prototype

```
bool FBlueprintEditorUtils::DoesSupportDefaults(UBlueprint const * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129220)

Комментарий исходника

```
Returns whether or not the blueprint supports default values (IE has a CDO)
```

<a id="sym-1139934"></a>

## FBlueprintEditorUtils::DoesSupportLocalVariables

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 682 · prototype

```
bool FBlueprintEditorUtils::DoesSupportLocalVariables(UEdGraph const * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129221)

Комментарий исходника

```
Returns whether or not the blueprint graph supports local variables
```

<a id="sym-1139935"></a>

## FBlueprintEditorUtils::GetBlueprintTypeDescription

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 685 · prototype

```
FString FBlueprintEditorUtils::GetBlueprintTypeDescription(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129222)

Комментарий исходника

```
Returns a descriptive name of the type of blueprint passed in
```

<a id="sym-1139936"></a>

## FBlueprintEditorUtils::ConstructBlueprintParentClassPicker

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 688 · prototype

```
TSharedRef<SWidget> FBlueprintEditorUtils::ConstructBlueprintParentClassPicker(const TArray<UBlueprint * > & Blueprints,const FOnClassPicked & OnPicked)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129390)

Комментарий исходника

```
Constructs a class picker widget for reparenting the specified blueprint(s)
```

<a id="sym-1139937"></a>

## FBlueprintEditorUtils::OpenReparentBlueprintMenu

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 691 · prototype

```
void FBlueprintEditorUtils::OpenReparentBlueprintMenu(UBlueprint * Blueprint,const TSharedRef<SWidget> & ParentContent,const FOnClassPicked & OnPicked)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129386)

Комментарий исходника

```
Try to open reparent menu for specified blueprint
```

<a id="sym-1139938"></a>

## FBlueprintEditorUtils::OpenReparentBlueprintMenu

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 692 · prototype

```
void FBlueprintEditorUtils::OpenReparentBlueprintMenu(const TArray<UBlueprint * > & Blueprints,const TSharedRef<SWidget> & ParentContent,const FOnClassPicked & OnPicked)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129391)

<a id="sym-1139939"></a>

## FBlueprintEditorUtils::ConstructBlueprintInterfaceClassPicker

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 695 · prototype

```
TSharedRef<SWidget> FBlueprintEditorUtils::ConstructBlueprintInterfaceClassPicker(const TArray<UBlueprint * > & Blueprints,const FOnClassPicked & OnPicked)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129394)

Комментарий исходника

```
Constructs a class picker widget for adding interfaces for the specified blueprint(s)
```

<a id="sym-1139940"></a>

## FBlueprintEditorUtils::FindFirstNativeClass

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 698 · prototype

```
UClass * FBlueprintEditorUtils::FindFirstNativeClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129108)

Комментарий исходника

```
return find first native class in the hierarchy
```

<a id="sym-1139941"></a>

## FBlueprintEditorUtils::FindFirstNativeClass

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 699 · prototype

```
const UClass * FBlueprintEditorUtils::FindFirstNativeClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129109)

<a id="sym-1139942"></a>

## FBlueprintEditorUtils::IsNativeSignature

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 702 · prototype

```
bool FBlueprintEditorUtils::IsNativeSignature(const UFunction * Fn)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129110)

Комментарий исходника

```
returns true if this blueprints signature (inc. visibility) was determined by UHT, rather than the blueprint compiler
```

<a id="sym-1139943"></a>

## FBlueprintEditorUtils::GetAllGraphNames

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 709 · prototype

```
void FBlueprintEditorUtils::GetAllGraphNames(const UBlueprint * Blueprint,TSet<FName> & GraphNames)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129111)

Комментарий исходника

```
Gets the names of all graphs in the Blueprint

@param [in,out]	GraphNames	The graph names will be appended to this array.
```

<a id="sym-1139944"></a>

## FBlueprintEditorUtils::GetCompilerRelevantNodeLinks

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 717 · prototype

```
void FBlueprintEditorUtils::GetCompilerRelevantNodeLinks(UEdGraphPin * FromPin,FCompilerRelevantNodeLinkArray & OutNodeLinks)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129112)

Комментарий исходника

```
Gets the compiler-relevant (i.e. non-ignorable) node links from the given pin.

@param			FromPin			The pin to start searching from.
@param			OutNodeLinks	Will contain the given pin + owning node if compiler-relevant, or all nodes linked to the owning node at the matching "pass-through" pin that are compiler-relevant. Empty if no compiler-relevant node links can be found from the given pin.
```

<a id="sym-1139945"></a>

## FBlueprintEditorUtils::FindFirstCompilerRelevantNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 726 · prototype

```
UK2Node * FBlueprintEditorUtils::FindFirstCompilerRelevantNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129113)

Комментарий исходника

```
Finds the first compiler-relevant (i.e. non-ignorable) node from the given pin.

@param			FromPin			The pin to start searching from.

@return			The given pin's owning node if compiler-relevant, or the first node linked to the owning node at the matching "pass-through" pin that is compiler-relevant. May be NULL if no compiler-relevant nodes can be found from the given pin.
```

<a id="sym-1139946"></a>

## FBlueprintEditorUtils::FindFirstCompilerRelevantLinkedPin

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 735 · prototype

```
UEdGraphPin * FBlueprintEditorUtils::FindFirstCompilerRelevantLinkedPin(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129114)

Комментарий исходника

```
Finds the first compiler-relevant (i.e. non-ignorable) node from the given pin and returns the owned pin that's linked.

@param			FromPin			The pin to start searching from.

@return			The given pin if its owning node is compiler-relevant, or the first pin linked to the owning node at the matching "pass-through" pin that is owned by a compiler-relevant node. May be NULL if no compiler-relevant nodes can be found from the given pin.
```

<a id="sym-1139947"></a>

## FBlueprintEditorUtils::RemoveAllLocalBookmarks

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 742 · prototype

```
void FBlueprintEditorUtils::RemoveAllLocalBookmarks(const UBlueprint * ForBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129115)

Комментарий исходника

```
Removes all local bookmarks that reference the given Blueprint asset.

@param			ForBlueprint	The Blueprint asset for which to remove local Bookmarks.
```

<a id="sym-1139948"></a>

## FBlueprintEditorUtils::GetFunctionNameList

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 753 · prototype

```
void FBlueprintEditorUtils::GetFunctionNameList(const UBlueprint * Blueprint,TSet<FName> & FunctionNames)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129259)

Комментарий исходника

```
Gets a list of function names currently in use in the blueprint, based on the skeleton class

@param			Blueprint		The blueprint to check
@param [in,out]	FunctionNames	List of function names currently in use
```

<a id="sym-1139949"></a>

## FBlueprintEditorUtils::GetDelegateNameList

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 761 · prototype

```
void FBlueprintEditorUtils::GetDelegateNameList(const UBlueprint * Blueprint,TSet<FName> & DelegatesNames)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129260)

Комментарий исходника

```
Gets a list of delegates names in the blueprint, based on the skeleton class

@param			Blueprint		The blueprint to check
@param [in,out]	DelegatesNames	List of function names currently in use
```

<a id="sym-1139950"></a>

## FBlueprintEditorUtils::GetDelegateSignatureGraphByName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 770 · prototype

```
UEdGraph * FBlueprintEditorUtils::GetDelegateSignatureGraphByName(UBlueprint * Blueprint,FName DelegateName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129261)

Комментарий исходника

```
Get a graph for delegate signature with given name, from given blueprint.

@param			Blueprint		Blueprint owning the delegate signature graph
@param			DelegateName	Name of delegate.
@return			Graph of delegate-signature function.
```

<a id="sym-1139951"></a>

## FBlueprintEditorUtils::IsDelegateSignatureGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 773 · prototype

```
bool FBlueprintEditorUtils::IsDelegateSignatureGraph(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129197)

Комментарий исходника

```
Checks if given graph contains a delegate signature
```

<a id="sym-1139952"></a>

## FBlueprintEditorUtils::IsMathExpressionGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 776 · prototype

```
bool FBlueprintEditorUtils::IsMathExpressionGraph(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129198)

Комментарий исходника

```
Checks if given graph is owned by a Math Expression node
```

<a id="sym-1139953"></a>

## FBlueprintEditorUtils::GetHiddenPinsForFunction

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 786 · prototype

```
void FBlueprintEditorUtils::GetHiddenPinsForFunction(UEdGraph const * Graph,UFunction const * Function,TSet<FName> & HiddenPins,TSet<FName> * OutInternalPins=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129262)

Комментарий исходника

```
Gets a list of pins that should hidden for a given function in a given graph

@param			Graph			The graph that you're looking to call the function from (some functions hide different pins depending on the graph they're in)
@param			Function		The function to consider
@param [out]		HiddenPins		Set of pins that should be hidden
@param [out]		OutInternalPins	Subset of hidden pins that are marked for internal use only rather than marked as hidden (optional)
```

<a id="sym-1139954"></a>

## FBlueprintEditorUtils::ConformCallsToParentFunctions

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 789 · prototype

```
void FBlueprintEditorUtils::ConformCallsToParentFunctions(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129345)

Комментарий исходника

```
Makes sure that calls to parent functions are valid, and removes them if not
```

<a id="sym-1139955"></a>

## FBlueprintEditorUtils::ConformImplementedEvents

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 795 · prototype

```
void FBlueprintEditorUtils::ConformImplementedEvents(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129348)

Комментарий исходника

```
Makes sure that all events we handle exist, and replace with custom events if not
```

<a id="sym-1139956"></a>

## FBlueprintEditorUtils::IsPinTypeValid

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 807 · prototype

```
bool FBlueprintEditorUtils::IsPinTypeValid(const FEdGraphPinType & Type)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129263)

Комментарий исходника

```
Checks if pin type stores proper type for a variable or parameter. Especially if the UDStruct is valid.

@param		Type	Checked pin type.

@return				if type is valid
```

<a id="sym-1139957"></a>

## FBlueprintEditorUtils::ValidatePinConnections

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 815 · prototype

```
void FBlueprintEditorUtils::ValidatePinConnections(const UEdGraphNode * Node,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129264)

Комментарий исходника

```
Ensures the validity of each pin connection on the given node. Outputs compiler error if invalid

@param Node			The node to check all linked pins on
@param MessageLog		BP compiler results log to output any error messages to
```

<a id="sym-1139958"></a>

## FBlueprintEditorUtils::ValidateEditorOnlyNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 824 · prototype

```
void FBlueprintEditorUtils::ValidateEditorOnlyNodes(const UK2Node * Node,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129265)

Комментарий исходника

```
If the given node is from an editor only module but is placed in a runtime blueprint
then place a warning in the message log that it will not be included in a cooked build. 

@param Node			Node to check the outer package on
@param MessageLog		BP Compiler results log to output messages to
```

<a id="sym-1139959"></a>

## FBlueprintEditorUtils::GetClassVariableList

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 831 · prototype

```
void FBlueprintEditorUtils::GetClassVariableList(const UBlueprint * Blueprint,TSet<FName> & VisibleVariables,bool bIncludePrivateVars=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129266)

Комментарий исходника

```
Gets the visible class variable list.  This includes both variables introduced here and in all superclasses.

@param [in,out]	VisibleVariables	The visible variables will be appended to this array.
```

<a id="sym-1139960"></a>

## FBlueprintEditorUtils::GetNewVariablesOfType

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 839 · prototype

```
void FBlueprintEditorUtils::GetNewVariablesOfType(const UBlueprint * Blueprint,const FEdGraphPinType & Type,TArray<FName> & OutVars)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129267)

Комментарий исходника

```
Gets variables of specified type

@param 			FEdGraphPinType	 			Type of variables to look for
@param [in,out]	VisibleVariables			The visible variables will be appended to this array.
```

<a id="sym-1139961"></a>

## FBlueprintEditorUtils::GetLocalVariablesOfType

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 847 · prototype

```
void FBlueprintEditorUtils::GetLocalVariablesOfType(const UEdGraph * Graph,const FEdGraphPinType & Type,TArray<FName> & OutVars)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129268)

Комментарий исходника

```
Gets local variables of specified type

@param 			FEdGraphPinType	 			Type of variables to look for
@param [in,out]	VisibleVariables			The visible variables will be appended to this array.
```

<a id="sym-1139962"></a>

## FBlueprintEditorUtils::AddMemberVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 858 · prototype

```
bool FBlueprintEditorUtils::AddMemberVariable(UBlueprint * Blueprint,const FName & NewVarName,const FEdGraphPinType & NewVarType,const FString & DefaultValue=FString ())
```

[Разбор связанной реализации](symbols-1130.md#sym-1129269)

Комментарий исходника

```
Adds a member variable to the blueprint.  It cannot mask a variable in any superclass.

@param	NewVarName	Name of the new variable.
@param	NewVarType	Type of the new variable.
@param	DefaultValue	Default value stored as string

@return	true if it succeeds, false if it fails.
```

<a id="sym-1139963"></a>

## FBlueprintEditorUtils::DuplicateMemberVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 869 · prototype

```
FName FBlueprintEditorUtils::DuplicateMemberVariable(UBlueprint * InFromBlueprint,UBlueprint * InToBlueprint,FName InVariableToDuplicate)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129285)

Комментарий исходника

```
Duplicates a variable from one Blueprint to another blueprint

@param InFromBlueprint				The Blueprint the variable can be found in
@param InToBlueprint					The Blueprint the new variable should be added to (can be the same blueprint)
@param InVariableToDuplicate			Variable name to be found and duplicated

@return								Returns the name of the new variable or NAME_None if failed to duplicate
```

<a id="sym-1139964"></a>

## FBlueprintEditorUtils::DuplicateVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 880 · prototype

```
FName FBlueprintEditorUtils::DuplicateVariable(UBlueprint * InBlueprint,const UStruct * InScope,FName InVariableToDuplicate)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129286)

Комментарий исходника

```
Duplicates a variable given its name and Blueprint

@param InBlueprint					The Blueprint the variable can be found in
@paramInScope						Local variable's scope
@param InVariableToDuplicate			Variable name to be found and duplicated

@return								Returns the name of the new variable or NAME_None if failed to duplicate
```

<a id="sym-1139965"></a>

## FBlueprintEditorUtils::DuplicateVariableDescription

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 890 · prototype

```
FBPVariableDescription FBlueprintEditorUtils::DuplicateVariableDescription(UBlueprint * InBlueprint,FBPVariableDescription & InVariableDescription)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129287)

Комментарий исходника

```
Internal function that deep copies a variable description

@param InBlueprint					The blueprint to ensure a uniquely named variable in
@param InVariableToDuplicate			Variable description to duplicate

@return								Returns a copy of the passed in variable description.
```

<a id="sym-1139966"></a>

## FBlueprintEditorUtils::RemoveMemberVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 897 · prototype

```
void FBlueprintEditorUtils::RemoveMemberVariable(UBlueprint * Blueprint,const FName VarName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129270)

Комментарий исходника

```
Removes a member variable if it was declared in this blueprint and not in a base class.

@param	VarName	Name of the variable to be removed.
```

<a id="sym-1139967"></a>

## FBlueprintEditorUtils::BulkRemoveMemberVariables

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 904 · prototype

```
void FBlueprintEditorUtils::BulkRemoveMemberVariables(UBlueprint * Blueprint,const TArray<FName> & VarNames)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129272)

Комментарий исходника

```
Removes member variables if they were declared in this blueprint and not in a base class.

@param	VarNames	Names of the variable to be removed.
```

<a id="sym-1139968"></a>

## FBlueprintEditorUtils::RemoveFieldNotifyFromAllMetadata

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 911 · prototype

```
void FBlueprintEditorUtils::RemoveFieldNotifyFromAllMetadata(UBlueprint * Blueprint,const FName VarName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129271)

Комментарий исходника

```
Removes a field notify variable from the metadata of all other field notify variables and functions.

@param	VarName	Name of the variable to be removed.
```

<a id="sym-1139969"></a>

## FBlueprintEditorUtils::GetUsedAndUnusedVariables

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 919 · prototype

```
void FBlueprintEditorUtils::GetUsedAndUnusedVariables(UBlueprint * Blueprint,TArray<FProperty * > & OutUsedVariables,TArray<FProperty * > & OutUnusedVariables)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129273)

Комментарий исходника

```
Removes all unused member variables.

@param	OutUsedProperties	The list of used variables in the blueprint
@param	OutUnusedProperties	The list of unused variables in the blueprint
```

<a id="sym-1139970"></a>

## FBlueprintEditorUtils::FindMemberVariableGuidByName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 928 · prototype

```
FGuid FBlueprintEditorUtils::FindMemberVariableGuidByName(UBlueprint * InBlueprint,const FName InVariableName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129274)

Комментарий исходника

```
Finds a member variable Guid using the variable's name

@param InBlueprint		Blueprint to search for the local variable
@param InVariableGuid	Local variable's name to search for
@return					The Guid associated with the local variable
```

<a id="sym-1139971"></a>

## FBlueprintEditorUtils::FindMemberVariableNameByGuid

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 937 · prototype

```
FName FBlueprintEditorUtils::FindMemberVariableNameByGuid(UBlueprint * InBlueprint,const FGuid & InVariableGuid)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129275)

Комментарий исходника

```
Finds a member variable name using the variable's Guid

@param InBlueprint		Blueprint to search for the local variable
@param InVariableGuid	Guid to identify the local variable with
@return					Local variable's name
```

<a id="sym-1139972"></a>

## FBlueprintEditorUtils::RemoveVariableNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 948 · prototype

```
void FBlueprintEditorUtils::RemoveVariableNodes(UBlueprint * Blueprint,const FName VarName,bool const bForSelfOnly=true,UEdGraph * LocalGraphScope=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129276)

Комментарий исходника

```
Removes the variable nodes associated with the specified var name

@param	Blueprint			The blueprint you want variable nodes removed from.
@param	VarName				Name of the variable to be removed.
@param	bForSelfOnly		True if you only want to delete variable nodes that represent ones owned by this blueprint,
@param	LocalGraphScope		Local scope graph of variables
							false if you just want everything with the specified name removed (variables from other classes too).
```

<a id="sym-1139973"></a>

## FBlueprintEditorUtils::RenameMemberVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 951 · prototype

```
void FBlueprintEditorUtils::RenameMemberVariable(UBlueprint * Blueprint,const FName OldName,const FName NewName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129278)

Комментарий исходника

```
Rename a member variable
```

<a id="sym-1139974"></a>

## FBlueprintEditorUtils::RenameComponentMemberVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 954 · prototype

```
void FBlueprintEditorUtils::RenameComponentMemberVariable(UBlueprint * Blueprint,USCS_Node * Node,const FName NewName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129277)

Комментарий исходника

```
Rename a member variable created by a SCS entry
```

<a id="sym-1139975"></a>

## FBlueprintEditorUtils::ChangeMemberVariableType

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 957 · prototype

```
void FBlueprintEditorUtils::ChangeMemberVariableType(UBlueprint * Blueprint,const FName VariableName,const FEdGraphPinType & NewPinType)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129284)

Комментарий исходника

```
Changes the type of a member variable
```

<a id="sym-1139976"></a>

## FBlueprintEditorUtils::FindScopeGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 965 · prototype

```
UEdGraph * FBlueprintEditorUtils::FindScopeGraph(const UBlueprint * InBlueprint,const UStruct * InScope)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129292)

Комментарий исходника

```
Finds the scope's associated graph for local variables (or any passed UFunction)

@param	InBlueprint			The Blueprint the local variable can be found in
@param	InScope				Local variable's scope
```

<a id="sym-1139977"></a>

## FBlueprintEditorUtils::AddLocalVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 976 · prototype

```
bool FBlueprintEditorUtils::AddLocalVariable(UBlueprint * Blueprint,UEdGraph * InTargetGraph,const FName InNewVarName,const FEdGraphPinType & InNewVarType,const FString & DefaultValue=FString ())
```

[Разбор связанной реализации](symbols-1130.md#sym-1129288)

Комментарий исходника

```
Adds a local variable to the function graph.  It cannot mask a member variable or a variable in any superclass.

@param	NewVarName	Name of the new variable.
@param	NewVarType	Type of the new variable.
@param	DefaultValue	Default value stored as string

@return	true if it succeeds, false if it fails.
```

<a id="sym-1139978"></a>

## FBlueprintEditorUtils::RemoveLocalVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 985 · prototype

```
void FBlueprintEditorUtils::RemoveLocalVariable(UBlueprint * InBlueprint,const UStruct * InScope,const FName InVarName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129289)

Комментарий исходника

```
Removes a local variable if it was declared in this blueprint and not in a base class.

@param	InBlueprint			The Blueprint the local variable can be found in
@param	InScope				Local variable's scope
@param	InVarName			Name of the variable to be removed.
```

<a id="sym-1139979"></a>

## FBlueprintEditorUtils::FindLocalVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 996 · prototype

```
FBPVariableDescription * FBlueprintEditorUtils::FindLocalVariable(const UBlueprint * InBlueprint,const UEdGraph * InScopeGraph,const FName InVariableName,class UK2Node_FunctionEntry ** OutFunctionEntry=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129294)

Комментарий исходника

```
Returns a local variable

@param InBlueprint		Blueprint to search for the local variable
@param InScopeGraph		Local variable's graph
@param InVariableName	Name of the variable to search for
@param OutFunctionEntry	Optional output parameter. If not null, the found function entry is returned.
@return					The local variable description
```

<a id="sym-1139980"></a>

## FBlueprintEditorUtils::FindLocalVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1007 · prototype

```
FBPVariableDescription * FBlueprintEditorUtils::FindLocalVariable(const UBlueprint * InBlueprint,const UStruct * InScope,const FName InVariableName,class UK2Node_FunctionEntry ** OutFunctionEntry=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129295)

Комментарий исходника

```
Returns a local variable

@param InBlueprint		Blueprint to search for the local variable
@param InScope			Local variable's scope
@param InVariableName	Name of the variable to search for
@param OutFunctionEntry	Optional output parameter. If not null, the found function entry is returned.
@return					The local variable description
```

<a id="sym-1139981"></a>

## FBlueprintEditorUtils::FindLocalVariableNameByGuid

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1016 · prototype

```
FName FBlueprintEditorUtils::FindLocalVariableNameByGuid(const UBlueprint * InBlueprint,const FGuid & InVariableGuid)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129296)

Комментарий исходника

```
Finds a local variable name using the variable's Guid

@param InBlueprint		Blueprint to search for the local variable
@param InVariableGuid	Guid to identify the local variable with
@return					Local variable's name
```

<a id="sym-1139982"></a>

## FBlueprintEditorUtils::FindLocalVariableGuidByName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1026 · prototype

```
FGuid FBlueprintEditorUtils::FindLocalVariableGuidByName(const UBlueprint * InBlueprint,const UStruct * InScope,const FName InVariableName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129297)

Комментарий исходника

```
Finds a local variable Guid using the variable's name

@param InBlueprint		Blueprint to search for the local variable
@param InScope			Local variable's scope
@param InVariableGuid	Local variable's name to search for
@return					The Guid associated with the local variable
```

<a id="sym-1139983"></a>

## FBlueprintEditorUtils::FindLocalVariableGuidByName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1036 · prototype

```
FGuid FBlueprintEditorUtils::FindLocalVariableGuidByName(const UBlueprint * InBlueprint,const UEdGraph * InScopeGraph,const FName InVariableName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129298)

Комментарий исходника

```
Finds a local variable Guid using the variable's name

@param InBlueprint		Blueprint to search for the local variable
@param InScopeGraph		Local variable's graph
@param InVariableGuid	Local variable's name to search for
@return					The Guid associated with the local variable
```

<a id="sym-1139984"></a>

## FBlueprintEditorUtils::RenameLocalVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1046 · prototype

```
void FBlueprintEditorUtils::RenameLocalVariable(UBlueprint * InBlueprint,const UStruct * InScope,const FName InOldName,const FName InNewName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129293)

Комментарий исходника

```
Rename a local variable

@param InBlueprint		Blueprint to search for the local variable
@param InScope			Local variable's scope
@param InOldName			The name of the local variable to change
@param InNewName			The new name of the local variable
```

<a id="sym-1139985"></a>

## FBlueprintEditorUtils::ChangeLocalVariableType

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1056 · prototype

```
void FBlueprintEditorUtils::ChangeLocalVariableType(UBlueprint * InBlueprint,const UStruct * InScope,const FName InVariableName,const FEdGraphPinType & InNewPinType)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129299)

Комментарий исходника

```
Changes the type of a local variable

@param InBlueprint		Blueprint to search for the local variable
@param InScope			Local variable's scope
@param InVariableName	Name of the local variable to change the type of
@param InNewPinType		The pin type to change the local variable type to
```

<a id="sym-1139986"></a>

## FBlueprintEditorUtils::ReplaceVariableReferences

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1059 · prototype

```
void FBlueprintEditorUtils::ReplaceVariableReferences(UBlueprint * Blueprint,const FName OldName,const FName NewName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129300)

Комментарий исходника

```
Replaces all variable references in the specified blueprint
```

<a id="sym-1139987"></a>

## FBlueprintEditorUtils::ReplaceVariableReferences

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1062 · prototype

```
void FBlueprintEditorUtils::ReplaceVariableReferences(UBlueprint * Blueprint,const FProperty * OldVariable,const FProperty * NewVariable)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129301)

Комментарий исходника

```
Replaces all variable references in the specified blueprint
```

<a id="sym-1139988"></a>

## FBlueprintEditorUtils::ReplaceFunctionReferences

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1065 · prototype

```
void FBlueprintEditorUtils::ReplaceFunctionReferences(UBlueprint * Blueprint,const FName OldName,const FName NewName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129302)

Комментарий исходника

```
Replaces all function references in the specified blueprint
```

<a id="sym-1139989"></a>

## FBlueprintEditorUtils::FixupVariableDescription

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1068 · prototype

```
void FBlueprintEditorUtils::FixupVariableDescription(UBlueprint * Blueprint,FBPVariableDescription & VarDesc)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129319)

Комментарий исходника

```
Check blueprint variable metadata keys/values for validity and make adjustments if needed
```

<a id="sym-1139990"></a>

## FBlueprintEditorUtils::ValidateBlueprintChildVariables

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1077 · prototype

```
void FBlueprintEditorUtils::ValidateBlueprintChildVariables(UBlueprint * InBlueprint,const FName InVariableName,TFunction<void (UBlueprint * InChildBP,const FName InVariableName,bool bValidatedVariable)> PostValidationCallback=TFunction<void (UBlueprint *,FName,bool)> ())
```

[Разбор связанной реализации](symbols-1130.md#sym-1129320)

Комментарий исходника

```
Validate child blueprint component member variables, member variables, and timelines, and function graphs against the given variable name

@param	InBlueprint					Target blueprint.
@param	InVariableName				Variable or function name to validate child blueprints against.
@param	CustomValidationCallback	Optional callback that allows for doing any post-validation tasks.
```

<a id="sym-1139991"></a>

## FBlueprintEditorUtils::GetChildrenOfBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1088 · prototype

```
int32 FBlueprintEditorUtils::GetChildrenOfBlueprint(UBlueprint * InBlueprint,TArray<FAssetData> & OutChildren,bool bInRecursive=true)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129321)

Комментарий исходника

```
Gets AssetData for all child classes of a given blueprint

@param InBlueprint    Taget Blueprint
@param OutChildren    AssetData representing the child blueprints
@param bInRecursive   if true, will return classes derived from child classes as well
@return Number of child blueprints found
```

<a id="sym-1139992"></a>

## FBlueprintEditorUtils::MarkBlueprintChildrenAsModified

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1091 · prototype

```
void FBlueprintEditorUtils::MarkBlueprintChildrenAsModified(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129322)

Комментарий исходника

```
Marks all children of a blueprint as modified
```

<a id="sym-1139993"></a>

## FBlueprintEditorUtils::RenameTimeline

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1094 · prototype

```
bool FBlueprintEditorUtils::RenameTimeline(UBlueprint * Blueprint,const FName OldVarName,const FName NewVarName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129374)

Комментарий исходника

```
Rename a Timeline. If bRenameNodes is true, will also rename any timeline nodes associated with this timeline
```

<a id="sym-1139994"></a>

## FBlueprintEditorUtils::SetBlueprintOnlyEditableFlag

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1102 · prototype

```
void FBlueprintEditorUtils::SetBlueprintOnlyEditableFlag(UBlueprint * Blueprint,const FName & VarName,const bool bNewBlueprintOnly)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129236)

Комментарий исходника

```
Sets the Blueprint edit-only flag on the variable with the specified name

@param	VarName				Name of the var to set the flag on
@param	bNewBlueprintOnly	The new value to set the bitflag to
```

<a id="sym-1139995"></a>

## FBlueprintEditorUtils::SetBlueprintPropertyReadOnlyFlag

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1110 · prototype

```
void FBlueprintEditorUtils::SetBlueprintPropertyReadOnlyFlag(UBlueprint * Blueprint,const FName & VarName,const bool bVariableReadOnly)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129237)

Комментарий исходника

```
Sets the Blueprint read-only flag on the variable with the specified name

@param	VarName				Name of the var to set the flag on
@param	bVariableReadOnly	The new value to set the bitflag to
```

<a id="sym-1139996"></a>

## FBlueprintEditorUtils::SetInterpFlag

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1118 · prototype

```
void FBlueprintEditorUtils::SetInterpFlag(UBlueprint * Blueprint,const FName & VarName,const bool bInterp)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129238)

Комментарий исходника

```
Sets the Interp flag on the variable with the specified name to make available to sequencer

@param	VarName				Name of the var to set the flag on
@param	bInterp	true to make variable available to sequencer, false otherwise
```

<a id="sym-1139997"></a>

## FBlueprintEditorUtils::SetVariableTransientFlag

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1126 · prototype

```
void FBlueprintEditorUtils::SetVariableTransientFlag(UBlueprint * InBlueprint,const FName & InVarName,const bool bInIsTransient)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129239)

Комментарий исходника

```
Sets the Transient flag on the variable with the specified name

@param	InVarName				Name of the var to set the flag on
@param	bInIsTransient			The new value to set the bitflag to
```

<a id="sym-1139998"></a>

## FBlueprintEditorUtils::SetVariableSaveGameFlag

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1134 · prototype

```
void FBlueprintEditorUtils::SetVariableSaveGameFlag(UBlueprint * InBlueprint,const FName & InVarName,const bool bInIsSaveGame)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129240)

Комментарий исходника

```
Sets the Save Game flag on the variable with the specified name

@param	InVarName				Name of the var to set the flag on
@param	bInIsSaveGame			The new value to set the bitflag to
```

<a id="sym-1139999"></a>

## FBlueprintEditorUtils::SetVariableAdvancedDisplayFlag

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1142 · prototype

```
void FBlueprintEditorUtils::SetVariableAdvancedDisplayFlag(UBlueprint * InBlueprint,const FName & InVarName,const bool bInIsAdvancedDisplay)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129241)

Комментарий исходника

```
Sets the Advanced Display flag on the variable with the specified name

@param	InVarName				Name of the var to set the flag on
@param	bInIsAdvancedDisplay	The new value to set the bitflag to
```

<a id="sym-1140000"></a>

## FBlueprintEditorUtils::SetVariableDeprecatedFlag

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1150 · prototype

```
void FBlueprintEditorUtils::SetVariableDeprecatedFlag(UBlueprint * InBlueprint,const FName & InVarName,const bool bInIsDeprecated)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129242)

Комментарий исходника

```
Sets the Deprecated flag on the variable with the specified name

@param	InVarName				Name of the var to set the flag on
@param	bInIsDeprecated			The new value to set the bitflag to
```

