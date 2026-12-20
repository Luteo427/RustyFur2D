# Записи 80001–81000

[По модулям](README.md) · [Предыдущий том](symbols-0080.md) · [Следующий том](symbols-0082.md)

<a id="sym-80001"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 87 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorActor::SetPlaySpeed(float PlaySpeed)
```

[Разбор связанной реализации](symbols-0079.md#sym-78993)

<a id="sym-80002"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 88 · prototype

```
UE_API float UE::MLDeformer::FMLDeformerEditorActor::GetPlaySpeed()
```

[Разбор связанной реализации](symbols-0079.md#sym-78994)

<a id="sym-80003"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetBoundingBox

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 90 · prototype

```
UE_API FBox UE::MLDeformer::FMLDeformerEditorActor::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78997)

<a id="sym-80004"></a>

## UE::MLDeformer::FMLDeformerEditorActor::Pause

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 91 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorActor::Pause(bool bPaused)
```

[Разбор связанной реализации](symbols-0079.md#sym-78995)

<a id="sym-80005"></a>

## UE::MLDeformer::FMLDeformerEditorActor::IsPlaying

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 92 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorActor::IsPlaying() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78996)

<a id="sym-80006"></a>

## UE::MLDeformer::FMLDeformerEditorActor::IsGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 93 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorActor::IsGroundTruthActor() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78998)

<a id="sym-80007"></a>

## UE::MLDeformer::FMLDeformerEditorActor::HasVisualMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 94 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorActor::HasVisualMesh() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78989)

<a id="sym-80008"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 96 · function

```
AActor * UE::MLDeformer::FMLDeformerEditorActor::GetActor() const
```

AST · строки 96–96

```
96 Возвращает Actor
```

<a id="sym-80009"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetTypeID

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 97 · function

```
int32 UE::MLDeformer::FMLDeformerEditorActor::GetTypeID() const
```

AST · строки 97–97

```
97 Возвращает TypeID
```

<a id="sym-80010"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetActorTypeInstanceIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 98 · function

```
int32 UE::MLDeformer::FMLDeformerEditorActor::GetActorTypeInstanceIndex() const
```

AST · строки 98–98

```
98 Возвращает ActorTypeInstanceIndex
```

<a id="sym-80011"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 99 · function

```
UDebugSkelMeshComponent * UE::MLDeformer::FMLDeformerEditorActor::GetSkeletalMeshComponent() const
```

Возвращает результат SkeletalMeshComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает SkeletalMeshComponent.Get()
```

<a id="sym-80012"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetLabelComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 100 · function

```
UTextRenderComponent * UE::MLDeformer::FMLDeformerEditorActor::GetLabelComponent() const
```

Возвращает результат LabelComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает LabelComponent.Get()
```

<a id="sym-80013"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetMLDeformerComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 101 · function

```
UMLDeformerComponent * UE::MLDeformer::FMLDeformerEditorActor::GetMLDeformerComponent() const
```

Возвращает результат MLDeformerComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает MLDeformerComponent.Get()
```

<a id="sym-80014"></a>

## UE::MLDeformer::FMLDeformerEditorActor::IsTrainingActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 102 · function

```
bool UE::MLDeformer::FMLDeformerEditorActor::IsTrainingActor() const
```

AST · строки 102–102

```
102 Возвращает bIsTrainingActor
```

<a id="sym-80015"></a>

## UE::MLDeformer::FMLDeformerEditorActor::IsTestActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 103 · function

```
bool UE::MLDeformer::FMLDeformerEditorActor::IsTestActor() const
```

Возвращает результат применения оператора ! к bIsTrainingActor.

AST · строки 103–103

```
103 Возвращает !bIsTrainingActor
```

<a id="sym-80016"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetMeshOffsetFactor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 104 · function

```
float UE::MLDeformer::FMLDeformerEditorActor::GetMeshOffsetFactor() const
```

AST · строки 104–104

```
104 Возвращает MeshOffsetFactor
```

<a id="sym-80017"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 106 · function

```
void UE::MLDeformer::FMLDeformerEditorActor::SetSkeletalMeshComponent(UDebugSkelMeshComponent * SkelMeshComponent)
```

Выполняет присваивание SkeletalMeshComponent из SkelMeshComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в SkeletalMeshComponent значение SkelMeshComponent
```

<a id="sym-80018"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetMLDeformerComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 107 · function

```
void UE::MLDeformer::FMLDeformerEditorActor::SetMLDeformerComponent(UMLDeformerComponent * Component)
```

Выполняет присваивание MLDeformerComponent из Component. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в MLDeformerComponent значение Component
```

<a id="sym-80019"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetMeshOffsetFactor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 108 · function

```
void UE::MLDeformer::FMLDeformerEditorActor::SetMeshOffsetFactor(float OffsetFactor)
```

Выполняет присваивание MeshOffsetFactor из OffsetFactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в MeshOffsetFactor значение OffsetFactor
```

<a id="sym-80020"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetActorTypeInstanceIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 109 · function

```
void UE::MLDeformer::FMLDeformerEditorActor::SetActorTypeInstanceIndex(int32 Index)
```

Выполняет присваивание ActorTypeInstanceIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в ActorTypeInstanceIndex значение Index
```

<a id="sym-80021"></a>

## UE::MLDeformer::FMLDeformerEditorActor::CreateLabelComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorActor.h, строка 112 · prototype

```
UE_API UTextRenderComponent * UE::MLDeformer::FMLDeformerEditorActor::CreateLabelComponent(AActor * InActor,FLinearColor Color,const FText & Text) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78990)

<a id="sym-80022"></a>

## UE::MLDeformer::FMLDeformerEditorMode::SetEditorToolkit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 28 · function

```
void UE::MLDeformer::FMLDeformerEditorMode::SetEditorToolkit(FMLDeformerEditorToolkit * InToolkit)
```

Выполняет присваивание DeformerEditorToolkit из InToolkit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в DeformerEditorToolkit значение InToolkit
```

<a id="sym-80023"></a>

## UE::MLDeformer::FMLDeformerEditorMode::GetCameraTarget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 31 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorMode::GetCameraTarget(FSphere & OutTarget) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78999)

Комментарий исходника

```
IPersonaEditMode overrides.
```

<a id="sym-80024"></a>

## UE::MLDeformer::FMLDeformerEditorMode::GetAnimPreviewScene

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 32 · prototype

```
UE_API class IPersonaPreviewScene & UE::MLDeformer::FMLDeformerEditorMode::GetAnimPreviewScene() const
```

[Разбор связанной реализации](symbols-0079.md#sym-79000)

<a id="sym-80025"></a>

## UE::MLDeformer::FMLDeformerEditorMode::GetOnScreenDebugInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 33 · function

```
void UE::MLDeformer::FMLDeformerEditorMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-80026"></a>

## UE::MLDeformer::FMLDeformerEditorMode::Tick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 37 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0080.md#sym-79002)

Комментарий исходника

```
FEdMode overrides.
```

<a id="sym-80027"></a>

## UE::MLDeformer::FMLDeformerEditorMode::Render

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 38 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0080.md#sym-79001)

<a id="sym-80028"></a>

## UE::MLDeformer::FMLDeformerEditorMode::DrawHUD

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 39 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0080.md#sym-79003)

<a id="sym-80029"></a>

## UE::MLDeformer::FMLDeformerEditorMode::IsCompatibleWith

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 40 · function

```
bool UE::MLDeformer::FMLDeformerEditorMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-80030"></a>

## UE::MLDeformer::FMLDeformerEditorMode::AllowWidgetMove

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 41 · function

```
bool UE::MLDeformer::FMLDeformerEditorMode::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-80031"></a>

## UE::MLDeformer::FMLDeformerEditorMode::ShouldDrawWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 42 · function

```
bool UE::MLDeformer::FMLDeformerEditorMode::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-80032"></a>

## UE::MLDeformer::FMLDeformerEditorMode::UsesTransformWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 43 · function

```
bool UE::MLDeformer::FMLDeformerEditorMode::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-80033"></a>

## UE::MLDeformer::FMLDeformerEditorMode::UsesTransformWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 44 · function

```
bool UE::MLDeformer::FMLDeformerEditorMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-80034"></a>

## UE::MLDeformer::FMLDeformerEditorMode::RequiresLegacyViewportInteractions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorMode.h, строка 45 · function

```
bool UE::MLDeformer::FMLDeformerEditorMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-80035"></a>

## UE::MLDeformer::FMLDeformerEditorModel::~FMLDeformerEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 95 · prototype

```
UE_API UE::MLDeformer::FMLDeformerEditorModel::~FMLDeformerEditorModel()
```

[Разбор связанной реализации](symbols-0080.md#sym-79004)

Комментарий исходника

```
The destructor, which unregisters the instance of this editor model from the model registry.
It also deletes the editor actors and unregisters from the OnPostEditChangeProperty delegate.
```

<a id="sym-80036"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddReferencedObjects

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 98 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0080.md#sym-79010)

Комментарий исходника

```
FGCObject overrides.
```

<a id="sym-80037"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetReferencerName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 99 · function

```
FString UE::MLDeformer::FMLDeformerEditorModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMLDeformerEditorModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает TEXT("FMLDeformerEditorModel")
```

<a id="sym-80038"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CopyBaseSettingsFromModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 107 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CopyBaseSettingsFromModel(const FMLDeformerEditorModel * SourceEditorModel)
```

[Разбор связанной реализации](symbols-0080.md#sym-79011)

Комментарий исходника

```
Copy the common property values from a source model into this model.		 
This includes the skeletal mesh, input animations, and shared visualization settings.
@param SourceEditorModel The source model to copy the shared settings from.
```

<a id="sym-80039"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ChangeSkeletalMeshOnComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 120 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::ChangeSkeletalMeshOnComponent(USkeletalMeshComponent * SkelMeshComponent,USkeletalMesh * Mesh)
```

[Разбор связанной реализации](symbols-0080.md#sym-79036)

Комментарий исходника

```
Change the skeletal mesh on a specific skeletal mesh component.
This internally will not only call SkelMeshComponent->SetSkeletalMesh(Mesh), but also will reassign the materials.
The reason for this is that if there are material instances set already, the skeletal mesh component will not override them to preserve changes done by the user.
This helper function will force these to be updated as well. This was needed in case of Metahumans.
Metahumans use a PostProcessAnimBP with a ControlRig node in it, which drives material curves.
In order to drive this, material instances are needed instead of regular materials. But as mentioned before, when switching the mesh the 
code internally will not override the material instances. So we simply have to force this manually, hence this function.
@param SkelMeshComponent The skeletal mesh component to change the mesh for.
@param Mesh The new mesh to use.
```

<a id="sym-80040"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumTrainingFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 128 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumTrainingFrames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79128)

Комментарий исходника

```
Get the number of training frames.
This must not be clamped yet to the maximum training frame limit. It must return the full amount of frames available in your training data.
For example this could return the number of frames inside your geometry cache.
@return The number of frames in the training data.
```

<a id="sym-80041"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateNumTrainingFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 136 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateNumTrainingFrames()
```

[Разбор связанной реализации](symbols-0080.md#sym-79129)

Комментарий исходника

```
Updates the number of available training frames as returned by GetNumTrainingFrames().
This should update the NumTrainingFrames class member with the total number of frames that can be included during training.
So this must be the sum of all frames of all enabled training input animations.
This should not take into account the maximum number of frames we want to train with.
```

<a id="sym-80042"></a>

## UE::MLDeformer::FMLDeformerEditorModel::Train

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 169 · prototype

```
UE_API ETrainingResult UE::MLDeformer::FMLDeformerEditorModel::Train()
```

[Разбор связанной реализации](symbols-0080.md#sym-79127)

Комментарий исходника

```
Launch the training. This gets executed when the Train button is pressed.
Training can succeed, or be aborted, and there can be training errors. The result is returned by this method.
You generally want to implement a class inherited from MLDeformerTrainingModel, and put a Train function inside of that, which you then execute through
the TrainModel function.

A code example:

@code{.cpp}
ETrainingResult FYourEditorModel::Train()
{
    return TrainModel<UYourTrainingModel>(this);
}
@endcode

That will internally call the Train function of your python class.
Now inside your Python class you do something like:

@code{.py}
@unreal.uclass()
class YourModelPythonTrainingModel(unreal.YourTrainingModel):
    @unreal.ufunction(override=True)
    def train(self):
        # ...do training here...
        return 0   # A value of 0 is success, 1 means aborted, see ETrainingResult.
@endcode

Calling the TrainModel function inside will then trigger the Python train method to be called.

@return The training result.
```

<a id="sym-80043"></a>

## UE::MLDeformer::FMLDeformerEditorModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 177 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::Init(const InitSettings & Settings)
```

[Разбор связанной реализации](symbols-0080.md#sym-79005)

Комментарий исходника

```
Initialize the model.
This will mainly create the delta sampler, editor input info and some other things.
@param Settings The initialization settings.
```

<a id="sym-80044"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 187 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CreateActors(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

[Разбор связанной реализации](symbols-0080.md#sym-79018)

Комментарий исходника

```
Create the editor actors. These are the actors that will appear in the viewport of the asset editor.
Every actor has some specific ID. The base implementation of certain methods will assume there are specific actors, such as
a linear skinned actor, ML Deformed actor, and a ground truth one. You can find the ID values of those inside the FMLDeformerEditorActor.h file.
The ID values are things like: ActorID_Train_Base, ActorID_Train_GroundTruth, ActorID_Test_Base, ActorID_Test_MLDeformed and ActorID_Test_GroundTruth.
Nothing prevents you from adding more or less actors though.
@param InPersonaPreviewScene The persona scene.
```

<a id="sym-80045"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClearWorld

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 192 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::ClearWorld()
```

[Разбор связанной реализации](symbols-0080.md#sym-79024)

Комментарий исходника

```
Clears the world, which basically means it removes all the editor actors and engine actors from the editor world.
```

<a id="sym-80046"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClearPersonaPreviewScene

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 197 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::ClearPersonaPreviewScene()
```

[Разбор связанной реализации](symbols-0080.md#sym-79026)

Комментарий исходника

```
Clears the Persona preview scene. Resetting the preview mesh, preview mesh component etc.
```

<a id="sym-80047"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClearWorldAndPersonaPreviewScene

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 203 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::ClearWorldAndPersonaPreviewScene()
```

[Разбор связанной реализации](symbols-0080.md#sym-79027)

Комментарий исходника

```
Clear both the world and preview scene.
This calls ClearWorld and ClearPersonaPreviewScene.
```

<a id="sym-80048"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 213 · prototype

```
UE_API FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerEditorModel::CreateEditorActor(const FMLDeformerEditorActor::FConstructSettings & Settings) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79028)

Комментарий исходника

```
Create an actor in the editor viewport.
Each actor will have a specific ID and a label that is displayed above it, with a specific color.
The ID values are things like: ActorID_Train_Base, ActorID_Train_GroundTruth, ActorID_Test_Base, ActorID_Test_MLDeformed and ActorID_Test_GroundTruth.
You can find the ID values of those inside the FMLDeformerEditorActor.h file.
@param Settings The creation settings for the editor actor you are creating.
@return A pointer to the editor actor object that was created.
```

<a id="sym-80049"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateSamplerObject

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 221 · prototype

```
UE_API TSharedPtr<FMLDeformerSampler> UE::MLDeformer::FMLDeformerEditorModel::CreateSamplerObject() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79136)

Комментарий исходника

```
Create the vertex delta sampler object.
You can create your own sampler in case you use anything else than say a Geometry Cache as ground truth target data.
A geometry cache based editor model would create a new FMLDeformerGeomCacheSampler for example.
@return A pointer to the newly created sampler.
```

<a id="sym-80050"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 229 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumTrainingInputAnims() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79137)

Комментарий исходника

```
Get the number of training input animations.
Each training input anim is a pair of a source animation and a target mesh deformation with the same poses.
This data is fed into the training process.
@return The number of training input anims.
```

<a id="sym-80051"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTrainingInputAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 238 · prototype

```
UE_API FMLDeformerTrainingInputAnim * UE::MLDeformer::FMLDeformerEditorModel::GetTrainingInputAnim(int32 Index) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79138)

Комментарий исходника

```
Get a given training input animation.
Each training input anim is a pair of a source animation and a target mesh deformation with the same poses.
This data is fed into the training process.
@param Index The training input animation to get.
@see GetNumTrainingInputAnims
```

<a id="sym-80052"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateTimelineTrainingAnimList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 245 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateTimelineTrainingAnimList()
```

[Разбор связанной реализации](symbols-0080.md#sym-79139)

Комментарий исходника

```
Update the timeline's training input animation list.
This is the list of animations that show inside the timeline when in training mode.
Each training input animation pair needs some name that is shown inside the timeline.
```

<a id="sym-80053"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTrainingTimeAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 252 · prototype

```
UE_API double UE::MLDeformer::FMLDeformerEditorModel::GetTrainingTimeAtFrame(int32 FrameNumber) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79042)

Комментарий исходника

```
Get the time in seconds, for a given frame in the training data.
@param FrameNumber The frame number to get the time in seconds for.
@return The time offset of this frame, in seconds.
```

<a id="sym-80054"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTrainingFrameAtTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 259 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetTrainingFrameAtTime(double TimeInSeconds) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79043)

Комментарий исходника

```
Get the training data frame number for a specific time offset in seconds.
@param TimeInSeconds The time offset, in seconds, to get the frame number for.
@return The frame number for this time offset.
```

<a id="sym-80055"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTestTimeAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 266 · prototype

```
UE_API double UE::MLDeformer::FMLDeformerEditorModel::GetTestTimeAtFrame(int32 FrameNumber) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79044)

Комментарий исходника

```
Get the time in seconds, for a given frame in the test data.
@param FrameNumber The frame number to get the time in seconds for.
@return The time offset of this frame, in seconds.
```

<a id="sym-80056"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTestFrameAtTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 273 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetTestFrameAtTime(double TimeInSeconds) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79045)

Комментарий исходника

```
Get the test data frame number for a specific time offset in seconds.
@param TimeInSeconds The time offset, in seconds, to get the frame number for.
@return The frame number for this time offset.
```

<a id="sym-80057"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumTestFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 279 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumTestFrames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79060)

Комментарий исходника

```
Get the total number of frames in the test anim sequence.
@return The number of frames.
```

<a id="sym-80058"></a>

## UE::MLDeformer::FMLDeformerEditorModel::Tick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 286 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0080.md#sym-79032)

Комментарий исходника

```
Tick the editor viewport.
@param ViewportClient The editor viewport client object.
@param DeltaTime The delta time of this tick, in seconds.
```

<a id="sym-80059"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTrainingLinearSkinnedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 295 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CreateTrainingLinearSkinnedActor(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

[Разбор связанной реализации](symbols-0080.md#sym-79014)

Комментарий исходника

```
Create the linear skinned actor that is used as training base.
This is the actor you see marked as "Training Base" in the training mode.
An editor actor needs to be created by this method.
The default implementation will directly set the persona actor and preview mesh and component to this actor.
@param InPersonaPreviewScene The personal preview scene.
```

<a id="sym-80060"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTestLinearSkinnedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 303 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CreateTestLinearSkinnedActor(UWorld * World)
```

[Разбор связанной реализации](symbols-0080.md#sym-79015)

Комментарий исходника

```
Create the linear skinned test actor.
This is the "Linear Skinned" actor you see in testing mode.
An editor actor needs to be created by this method.
@param World The world to create the actor in.
```

<a id="sym-80061"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTestMLDeformedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 312 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CreateTestMLDeformedActor(UWorld * World)
```

[Разбор связанной реализации](symbols-0080.md#sym-79016)

Комментарий исходника

```
Create the test ML Deformed actor.
This is the actor you see in test mode marked as "ML Deformed".
So this actor will have the ML Deformer component added to it as well.
An editor actor needs to be created by this method.
@param World The world to create the actor in.
```

<a id="sym-80062"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTestCompareActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 318 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CreateTestCompareActors(UWorld * World)
```

[Разбор связанной реализации](symbols-0080.md#sym-79017)

Комментарий исходника

```
Create the compare actors for the testing mode.
@param World The world to create the actors in.
```

<a id="sym-80063"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsCompatibleDeformer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 327 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorModel::IsCompatibleDeformer(UMLDeformerAsset * Deformer) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79025)

Комментарий исходника

```
Check if this model is compatible with a specific deformer asset.
For example, it will check whether the other deformer asset's skeletal mesh is the same as the one used
by this model.
@param Deformer The deformer asset to check against.
@return Returns true if the specified asset is compatible with this one, otherwise false is returned.
```

<a id="sym-80064"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateMeshOffsetFactors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 333 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateMeshOffsetFactors()
```

[Разбор связанной реализации](symbols-0080.md#sym-79023)

Комментарий исходника

```
Update the mesh offset factors, which is basically controlling where to place the actors in the scene.
The spacing between the characters is the mesh offset factor multiplied by the mesh spacing.
```

<a id="sym-80065"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTrainingGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 341 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateTrainingGroundTruthActor(UWorld * World)
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-80066"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateTestGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 351 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::CreateTestGroundTruthActor(UWorld * World)
```

AST · строки 351–351

```
351 Пустое тело функции.
```

<a id="sym-80067"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnTrainingDataFrameChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 358 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnTrainingDataFrameChanged()
```

[Разбор связанной реализации](symbols-0080.md#sym-79081)

Комментарий исходника

```
This is triggered when the training frame is changed by the user.
For example when they click the timeline in the editor, or enter a specific frame number.
This happens only in training mode.
```

<a id="sym-80068"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateActorTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 364 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateActorTransforms()
```

[Разбор связанной реализации](symbols-0080.md#sym-79034)

Комментарий исходника

```
Update the transforms of all the editor actors.
This should apply the mesh offsets to space the actors in the world/viewport.
```

<a id="sym-80069"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateActorVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 370 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateActorVisibility()
```

[Разбор связанной реализации](symbols-0080.md#sym-79035)

Комментарий исходника

```
Update the visibility status of the editor actors.
This should hide test actors when the editor is in training mode for example, and the other way around.
```

<a id="sym-80070"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateLabels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 376 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateLabels()
```

[Разбор связанной реализации](symbols-0080.md#sym-79033)

Комментарий исходника

```
Update the visibility of the labels, as well as their positions.
For example labels of invisible actors should be made invisible as well.
```

<a id="sym-80071"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnInputAssetsChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 383 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnInputAssetsChanged()
```

[Разбор связанной реализации](symbols-0080.md#sym-79037)

Комментарий исходника

```
This is called when training data inputs change.
This includes changing things such as the Skeletal Mesh, training anim sequence and target mesh.
It will re-initialize the components. For example a skeletal mesh change will update the skeletal mesh component to the new mesh.
```

<a id="sym-80072"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPostInputAssetChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 389 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnPostInputAssetChanged()
```

[Разбор связанной реализации](symbols-0080.md#sym-79038)

Комментарий исходника

```
This is executed after the input assets have changed.
On default this will refresh the deformer graphs, update the timeline ranges, select the right frames, modify the training button ready state, etc.
```

<a id="sym-80073"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 397 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79048)

Комментарий исходника

```
This is called whenever a property value changes in the UI.
The default implementation handles all the shared property changes already.
You can overload this and call the base class method inside it, and then handle your own model specific property changes.
@param PropertyChangedEvent The event information object that contains info about the property change.
```

<a id="sym-80074"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPreEditUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 402 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnPreEditUndo()
```

AST · строки 402–402

```
402 Пустое тело функции.
```

<a id="sym-80075"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPostEditUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 407 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnPostEditUndo()
```

AST · строки 407–407

```
407 Пустое тело функции.
```

<a id="sym-80076"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPostTransacted

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 413 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnPostTransacted(const FTransactionObjectEvent & Event)
```

[Разбор связанной реализации](symbols-0080.md#sym-79049)

Комментарий исходника

```
This is called whenever a transaction happened on the model.
@param Event Information about the event.
```

<a id="sym-80077"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPlayPressed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 419 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnPlayPressed()
```

[Разбор связанной реализации](symbols-0080.md#sym-79051)

Комментарий исходника

```
Executed when the user presses the play button in the timeline.
On default this will start playing the anim sequence related to whether we are in training or testing mode.
```

<a id="sym-80078"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPreTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 426 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnPreTraining()
```

AST · строки 426–426

```
426 Пустое тело функции.
```

<a id="sym-80079"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPostTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 434 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnPostTraining(ETrainingResult TrainingResult,bool bUsePartiallyTrainedWhenAborted)
```

[Разбор связанной реализации](symbols-0080.md#sym-79092)

Комментарий исходника

```
This method is executed after training.
@param TrainingResult The result of the training process, such as whether it was a success or the user aborted, etc.
@param bUsePartiallyTrainedWhenAborted When the user aborts training, they can get offered to use the partially trained neural network. This boolean 
                                       specifies whether they picked "Yes" (true) or "No" (false) to that question.
```

<a id="sym-80080"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnTrainingAborted

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 442 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnTrainingAborted(bool bUsePartiallyTrainedData)
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-80081"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsPlayingAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 452 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorModel::IsPlayingAnim() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79053)

Комментарий исходника

```
Check whether we are playing an animation or not.
This looks at whether we are in training or testing mode. It will look at the correct anim sequence based on this mode.
So if you are in training mode and the testing animation is playing, while the training sequence isn't playing, then it returns false.
It would in that case only return true when the training anim sequence is playing.
The same goes in testing mode, if we are in testing mode it will only return true when the test anim sequence is playing.
@return Returns true whether the mode specific animation sequence is playing.
```

<a id="sym-80082"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsPlayingForward

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 459 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorModel::IsPlayingForward() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79054)

Комментарий исходника

```
Check whether our anim sequence is playing forward or backward.
Just like the IsPlayingAnim method, it is specific to the mode we are in.
@return Returns true when we are playing the animation forwards, and not backward.
```

<a id="sym-80083"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CalcTrainingTimelinePosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 467 · prototype

```
UE_API double UE::MLDeformer::FMLDeformerEditorModel::CalcTrainingTimelinePosition() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79055)

Комментарий исходника

```
Get the current playback position of our training mode.
This will use the target mesh if there is any, and uses the anim sequence play offset in case no target mesh has been set yet.
So if you have a geometry cache or so specified as target mesh, it would extract the current time value from that.
@return The time offset, in seconds, of our training data.
```

<a id="sym-80084"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CalcTestTimelinePosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 475 · prototype

```
UE_API double UE::MLDeformer::FMLDeformerEditorModel::CalcTestTimelinePosition() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79056)

Комментарий исходника

```
Calculate the test mode timeline position.
This will use the ground truth test data if there is any, and uses the test anim sequence play offset in case no test ground truth has been set yet.
So if you have a geometry cache or so specified as test ground truth, it would extract the current time value from that.
@return The time offset, in seconds, of our test data.
```

<a id="sym-80085"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnTimeSliderScrubPositionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 483 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnTimeSliderScrubPositionChanged(double NewScrubTime,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0080.md#sym-79039)

Комментарий исходника

```
This is executed when the timeline has been scrubbed.
Sometimes this is also executed without user interaction, but to update the same data when there was scrubbed.
@param NewScrubTime This is the new time value, in seconds.
@param bIsScrubbing Specifies whether the user is scrubbing or just clicked.
```

<a id="sym-80086"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateTestAnimPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 491 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateTestAnimPlaySpeed()
```

[Разбор связанной реализации](symbols-0080.md#sym-79057)

Комментарий исходника

```
Update the playback speed of the test data.
This will iterate over all the editor actors, check whether they are test mode actors, and if so
it will update the play speed. For example a linear skinned mesh will update its skeletal mesh component's play speed, while
a geometry cache ground truth actor would update the play speed set on the geometry cache component.
```

<a id="sym-80087"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClampCurrentTrainingFrameIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 499 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::ClampCurrentTrainingFrameIndex()
```

[Разбор связанной реализации](symbols-0080.md#sym-79058)

Комментарий исходника

```
Clamp the current training frame index to be in a valid range.
A valid range would be between 0 and the number of frames in the training data.
So if the training data contains 100 frames, so index 0..99, and we set the TrainingFrameNumber member to 500, this method
will turn that into 99.
```

<a id="sym-80088"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ClampCurrentTestFrameIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 507 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::ClampCurrentTestFrameIndex()
```

[Разбор связанной реализации](symbols-0080.md#sym-79059)

Комментарий исходника

```
Clamp the current test frame index to be in a valid range.
A valid range would be between 0 and the number of frames in the test data (anim sequence / ground truth).
So if the test data contains 100 frames, so index 0..99, and we set the TestingFrameNumber member to 500, this method
will turn that into 99.
```

<a id="sym-80089"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumFramesForTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 515 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumFramesForTraining() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79061)

Комментарий исходника

```
Get the total number of frames used for training, but limited by the maximum number of training frames we have setup.
So if the training data contains 10000 frames, but we set to train on a maximum of 2000 frames, then this will return 2000.
If the number of training frames is 10000 but we set the max number of training frames to 1 million, then it will still return only 10000.
@return The number of frames we should be training on.
```

<a id="sym-80090"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetTrainingFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 523 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetTrainingFrame(int32 FrameNumber,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0080.md#sym-79046)

Комментарий исходника

```
Go to a given frame in the training data.
Internally this will also call OnTimeSliderScrubPositionChanged, to go to the specific frame.
@param FrameNumber The training frame to go to. This will automatically be clamped to a valid range in case it goes out of bounds.
@param bIsScrubbing This is set to true when we are scrubbing the timeline. It is set to false when the mouse button is released.
```

<a id="sym-80091"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetTestFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 531 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetTestFrame(int32 FrameNumber,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0080.md#sym-79047)

Комментарий исходника

```
Go to a given frame in the test data.
Internally this will also call OnTimeSliderScrubPositionChanged, to go to the specific frame.
@param FrameNumber The test frame to go to. This will automatically be clamped to a valid range in case it goes out of bounds.
@param bIsScrubbing This is set to true when we are scrubbing the timeline. It is set to false when the mouse button is released.
```

<a id="sym-80092"></a>

## UE::MLDeformer::FMLDeformerEditorModel::Render

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 540 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0080.md#sym-79077)

Комментарий исходника

```
Render additional (debug) things in the viewport.
This will draw the vertex deltas when we are in training mode and aren't playing the training data.
@param View The scene view object.
@param Viewport The viewport object.
@param PDI The draw primitive interface used for drawing things.
```

<a id="sym-80093"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateIsReadyForTrainingState

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 547 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateIsReadyForTrainingState()
```

Выполняет присваивание bIsReadyForTraining из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 547–547

```
547 Записывает в bIsReadyForTraining значение false
```

<a id="sym-80094"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetOverlayText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 553 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorModel::GetOverlayText() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79090)

Комментарий исходника

```
Get the text that we should display as overlay on top of the asset editor viewport.
@return The text, or an empty text object if there is nothing to show.
```

<a id="sym-80095"></a>

## UE::MLDeformer::FMLDeformerEditorModel::InitInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 563 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::InitInputInfo(UMLDeformerInputInfo * InputInfo)
```

[Разбор связанной реализации](symbols-0080.md#sym-79072)

Комментарий исходника

```
Initialize the input information, which basically describes what the inputs to the neural network are going to be.
This contains things such as bone and curve names. The input info is used during both training and inference time.
It is used to see what bone transforms and curve values to feed into the network inputs.
Next to bones and curve reference it also stores the vertex counts of the base and target meshes, so we can later do some
compatibility checks when applying this ML Deformer onto some character.
@param InputInfo The input info object to initialize.
```

<a id="sym-80096"></a>

## UE::MLDeformer::FMLDeformerEditorModel::RefreshMLDeformerComponents

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 569 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::RefreshMLDeformerComponents()
```

[Разбор связанной реализации](symbols-0080.md#sym-79082)

Комментарий исходника

```
Call the SetupComponent on every ML Deformer component on our editor actors and update the compatibility status of the deformer components.
This gets triggered when some input assets change.
```

<a id="sym-80097"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapMaterial

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 575 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapMaterial()
```

[Разбор связанной реализации](symbols-0080.md#sym-79083)

Комментарий исходника

```
Create the heat map material for this model.
This updates the HeatMapMaterial member.
```

<a id="sym-80098"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 581 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapDeformerGraph()
```

[Разбор связанной реализации](symbols-0080.md#sym-79084)

Комментарий исходника

```
Create the heat map deformer graph for this model.
This updates the HeatMapDeformerGraph member.
```

<a id="sym-80099"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapAssets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 587 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CreateHeatMapAssets()
```

[Разбор связанной реализации](symbols-0080.md#sym-79085)

Комментарий исходника

```
Create the heat map assets for this model.
This calls CreateHeatMapMaterial and CreateHeatMapDeformerGraph on default.
```

<a id="sym-80100"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetActiveHeatMapDeformer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 596 · prototype

```
UE_API UMeshDeformer * UE::MLDeformer::FMLDeformerEditorModel::GetActiveHeatMapDeformer() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79086)

Комментарий исходника

```
Get the heat map deformer that should currently be used (when heatmaps are enabled).
On default this will return the HeatMapDeformerGraph.
However, if your deformer supports let's say linear blend skinning and dual quaternion skinning, you could
make it return the appropriate deformer graph for skinning method that is currently used.
@return Returns a pointer to the mesh deformer to use when heatmaps are enabled.
```

<a id="sym-80101"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetHeatMapMaterialEnabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 603 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetHeatMapMaterialEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0080.md#sym-79087)

Комментарий исходника

```
Specify whether the heat map material should be enabled or not.
This will activate the heat map visualization, or deactivate it.
@param bEnabled Set to true to enable heat map mode.
```

<a id="sym-80102"></a>

## UE::MLDeformer::FMLDeformerEditorModel::LoadDefaultDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 609 · prototype

```
UE_API UMeshDeformer * UE::MLDeformer::FMLDeformerEditorModel::LoadDefaultDeformerGraph() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79088)

Комментарий исходника

```
Load the default Optimus deformer graph to use on the skeletal mesh when using this model.
@return The mesh deformer graph.
```

<a id="sym-80103"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetDefaultDeformerGraphIfNeeded

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 615 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetDefaultDeformerGraphIfNeeded()
```

[Разбор связанной реализации](symbols-0080.md#sym-79089)

Комментарий исходника

```
This makes sure that the deformer graph selected in the visualization settings is not a nullptr.
If the current graph hasn't been set, it will assign the default deformer graph to it.
```

<a id="sym-80104"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 622 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateDeformerGraph()
```

[Разбор связанной реализации](symbols-0080.md#sym-79091)

Комментарий исходника

```
This applies the right mesh deformer to the editor actors that have an ML Deformer component on them.
Basically this just ensures that the heat map deformer graph is active when this is enabled. Otherwise the default
mesh deformer is used.
```

<a id="sym-80105"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnMaxNumLODsChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 628 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::OnMaxNumLODsChanged()
```

AST · строки 628–628

```
628 Пустое тело функции.
```

<a id="sym-80106"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SampleDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 636 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SampleDeltas()
```

[Разбор связанной реализации](symbols-0080.md#sym-79079)

Комментарий исходника

```
Sample the vertex deltas between the training base model and target model.
This will initialize the sampler if needed and set the sampler space to post-skinning deltas, and then samples them using the sampler.
So this will update the internal state of the Sampler member. It will use the current training frame number to sample from.
If this number is somehow out of range it will automatically clamp it to be inside a valid range.
```

<a id="sym-80107"></a>

## UE::MLDeformer::FMLDeformerEditorModel::LoadTrainedNetwork

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 642 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::LoadTrainedNetwork() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 642–642

```
642 Возвращает false
```

<a id="sym-80108"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTrainedNetworkOnnxFile

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 651 · prototype

```
UE_API FString UE::MLDeformer::FMLDeformerEditorModel::GetTrainedNetworkOnnxFile() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79126)

Комментарий исходника

```
Get the onnx file name of the trained network.
This is the filename that your python script will save the onnx file to.
On default this will return the following filename: "<intermediatedir>/YourModel/YourModel.onnx".
Where "intermediatedir" is your project's Intermediate folder. And "YourModel" is the name of your runtime model class.
So if you have a model class named UFancyModel, on default this method will return "<intermediatedir>/FancyModel/FancyModel.onnx"
```

<a id="sym-80109"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsTrained

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 658 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::IsTrained() const
```

Возвращает результат Model->IsTrained без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–658

```
658 Возвращает Model->IsTrained()
```

<a id="sym-80110"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTimelineEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 665 · prototype

```
UE_API FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerEditorModel::GetTimelineEditorActor() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79093)

Комментарий исходника

```
Get the editor actor that defines the timeline play position.
In training mode this is the training target actor, while in test mode it is the test ground truth actor.
@return A pointer to the ground truth actor depending on whether we're in test or training mode.
```

<a id="sym-80111"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapMaterialPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 671 · prototype

```
UE_API FString UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapMaterialPath() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79099)

Комментарий исходника

```
Get the path to the heat map material asset.
@return The path to the heat map asset.
```

<a id="sym-80112"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapDeformerGraphPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 677 · prototype

```
UE_API FString UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapDeformerGraphPath() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79100)

Комментарий исходника

```
Get the path to the heat map deformer graph asset, when using linear skinning.
@return The path to the heat map deformer graph asset.
```

<a id="sym-80113"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapDeformerGraphDualQuatPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 683 · prototype

```
UE_API FString UE::MLDeformer::FMLDeformerEditorModel::GetHeatMapDeformerGraphDualQuatPath() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79101)

Комментарий исходника

```
Get the path to the heat map deformer graph asset, when using dual quaternion skinning.
@return The path to the heat map deformer graph asset.
```

<a id="sym-80114"></a>

## UE::MLDeformer::FMLDeformerEditorModel::RefreshInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 689 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::RefreshInputWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79102)

Комментарий исходника

```
Refresh the contents of the input widget.
This includes the bone and curve list contents.
```

<a id="sym-80115"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 698 · prototype

```
UE_API TSharedPtr<SMLDeformerInputWidget> UE::MLDeformer::FMLDeformerEditorModel::CreateInputWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79103)

Комментарий исходника

```
Create the input widget.
The default widget that is created contains the bone and curve list.
You can inherit from the SMLDeformerInputWidget base class and override this method to return your custom widget.
This can be useful when you want to add new types of inputs to your model.
@return A shared pointer to the input widget that will appear in the UI.
```

<a id="sym-80116"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdatePreviewScene

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 701 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdatePreviewScene()
```

[Разбор связанной реализации](symbols-0080.md#sym-79108)

Комментарий исходника

```
Update the persona preview scene's actor, skeletal mesh component, mesh and anim asset. These are based on the current visualization mode.
```

<a id="sym-80117"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnDebugActorChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 709 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnDebugActorChanged(TObjectPtr<AActor> DebugActor)
```

[Разбор связанной реализации](symbols-0080.md#sym-79143)

Комментарий исходника

```
Called whenever the actor to debug has been changed.
This can be changed throughout the UI, in testing mode.
When debugging gets disabled, this will contain a nullptr.
@param DebugActor The new actor we want to debug.
```

<a id="sym-80118"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ApplyDebugActorTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 715 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::ApplyDebugActorTransforms(const TArray<FTransform> & DebugActorComponentSpaceTransforms)
```

[Разбор связанной реализации](symbols-0080.md#sym-79144)

Комментарий исходника

```
Apply the transforms of the actor we debug to the editor actors in our world.
@param DebugActorComponentSpaceTransforms The component space transforms from the actor we are debugging.
```

<a id="sym-80119"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdatePaintModePose

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 726 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdatePaintModePose(bool bFullUpdate=true)
```

[Разбор связанной реализации](symbols-0080.md#sym-79040)

Комментарий исходника

```
Update the character's pose in paint mode.
This will check whether we are in training or testing mode and choose the editor actor based on that.
The paint mode will then use this specific editor actor's skeletal mesh component to calculate skinned vertex positions at its current pose.
After that it will update the dynamic mesh in the paint mode in order to paint in this same pose.
This method is called when you start painting, or scrub the timeline.
@param bFullUpdate When set to true, this can internally update the acceleration structures, which is slow. When set to false it can quickly update the visual mesh
                   It is still important to once call it with bFullUpdate set to true though, before you start painting.
```

<a id="sym-80120"></a>

## UE::MLDeformer::FMLDeformerEditorModel::DrawPIEDebugActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 734 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::DrawPIEDebugActors()
```

[Разбор связанной реализации](symbols-0080.md#sym-79078)

Комментарий исходника

```
Debug draw helpers inside the PIE viewport that highlight debuggable actors.
On default this will draw a bounding box around the actors that can be debugged by this model.
Also it will render the actor names.
NOTE: This renders inside the PIE viewport, not our own MLD asset editor viewport.
```

<a id="sym-80121"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetSupportsPerTrainingInputAnimVertexMask

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 741 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::GetSupportsPerTrainingInputAnimVertexMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 741–741

```
741 Возвращает false
```

<a id="sym-80122"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateActorLODs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 747 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateActorLODs()
```

[Разбор связанной реализации](symbols-0080.md#sym-79141)

Комментарий исходника

```
Update LOD levels of the actors in editor world.
This can be used to for example sync the LOD levels of the compare actors with the main actor.
```

<a id="sym-80123"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateTrainingDeviceList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 781 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::UpdateTrainingDeviceList()
```

AST · строки 781–781

```
781 Пустое тело функции.
```

<a id="sym-80124"></a>

## UE::MLDeformer::FMLDeformerEditorModel::ApplyDebugActorTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 784 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::ApplyDebugActorTransforms()
```

[Разбор связанной реализации](symbols-0080.md#sym-79142)

Комментарий исходника

```
Apply the transforms of the debug actor to the actors in the asset editor world. This will internally call ApplyDebugActorTransforms(DebugActorComponentSpaceTransforms).
```

<a id="sym-80125"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateMemoryUsage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 787 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateMemoryUsage()
```

[Разбор связанной реализации](symbols-0080.md#sym-79095)

Комментарий исходника

```
Invalidate the memory usage, so it gets updated in the UI again.
```

<a id="sym-80126"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetActiveTrainingInputAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 790 · prototype

```
UE_API UAnimSequence * UE::MLDeformer::FMLDeformerEditorModel::GetActiveTrainingInputAnimSequence() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79096)

Комментарий исходника

```
Get the currently active training input animation sequence, which is the one that the viewport is showing the timeline for in training mode.
```

<a id="sym-80127"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetViewRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 793 · prototype

```
UE_API TRange<double> UE::MLDeformer::FMLDeformerEditorModel::GetViewRange() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79109)

Комментарий исходника

```
Get the current view range.
```

<a id="sym-80128"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetViewRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 796 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetViewRange(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-0080.md#sym-79110)

Комментарий исходника

```
Set the current view range.
```

<a id="sym-80129"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetWorkingRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 799 · prototype

```
UE_API TRange<double> UE::MLDeformer::FMLDeformerEditorModel::GetWorkingRange() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79111)

Комментарий исходника

```
Get the working range of the model's data.
```

<a id="sym-80130"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetPlaybackRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 802 · prototype

```
UE_API TRange<FFrameNumber> UE::MLDeformer::FMLDeformerEditorModel::GetPlaybackRange() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79112)

Комментарий исходника

```
Get the playback range of the model's data.
```

<a id="sym-80131"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTickResScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 805 · prototype

```
UE_API FFrameNumber UE::MLDeformer::FMLDeformerEditorModel::GetTickResScrubPosition() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79114)

Комментарий исходника

```
Get the current scrub position.
```

<a id="sym-80132"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTicksPerFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 808 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetTicksPerFrame() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79113)

Комментарий исходника

```
Get how many ticks there are per frame.
```

<a id="sym-80133"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetScrubTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 811 · prototype

```
UE_API float UE::MLDeformer::FMLDeformerEditorModel::GetScrubTime() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79115)

Комментарий исходника

```
Get the current scrub time.
```

<a id="sym-80134"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 814 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetScrubPosition(FFrameTime NewScrubPosition,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0080.md#sym-79116)

Комментарий исходника

```
Set the current scrub position.
```

<a id="sym-80135"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetScrubPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 817 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetScrubPosition(FFrameNumber NewScrubPosition,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0080.md#sym-79117)

Комментарий исходника

```
Set the current scrub position.
```

<a id="sym-80136"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetDisplayFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 820 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetDisplayFrames(bool bDisplayFrames)
```

[Разбор связанной реализации](symbols-0080.md#sym-79118)

Комментарий исходника

```
Set if frames are displayed.
```

<a id="sym-80137"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsDisplayingFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 823 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorModel::IsDisplayingFrames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79119)

Комментарий исходника

```
Is the timeline displaying frames rather than seconds?
```

<a id="sym-80138"></a>

## UE::MLDeformer::FMLDeformerEditorModel::HandleModelChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 826 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::HandleModelChanged()
```

[Разбор связанной реализации](symbols-0080.md#sym-79106)

Комментарий исходника

```
Handle the timeline changes when our model changes.
```

<a id="sym-80139"></a>

## UE::MLDeformer::FMLDeformerEditorModel::HandleVizModeChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 829 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::HandleVizModeChanged(EMLDeformerVizMode Mode)
```

[Разбор связанной реализации](symbols-0080.md#sym-79107)

Комментарий исходника

```
Handle the timeline changes required when changing the visualization mode, so when we switch between training and testing mode.
```

<a id="sym-80140"></a>

## UE::MLDeformer::FMLDeformerEditorModel::HandleViewRangeChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 832 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::HandleViewRangeChanged(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-0080.md#sym-79120)

Комментарий исходника

```
Handle the view range being changed.
```

<a id="sym-80141"></a>

## UE::MLDeformer::FMLDeformerEditorModel::HandleWorkingRangeChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 835 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::HandleWorkingRangeChanged(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-0080.md#sym-79121)

Комментарий исходника

```
Handle the working range being changed.
```

<a id="sym-80142"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetFrameRate

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 838 · prototype

```
UE_API double UE::MLDeformer::FMLDeformerEditorModel::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79123)

Комментарий исходника

```
Get the framerate specified by the anim sequence.
```

<a id="sym-80143"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTickResolution

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 841 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetTickResolution() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79124)

Комментарий исходника

```
Get the tick resolution we are displaying at.
```

<a id="sym-80144"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 844 · function

```
FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerEditorModel::GetEditor() const
```

AST · строки 844–844

```
844 Возвращает Editor
```

<a id="sym-80145"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 847 · function

```
UMLDeformerModel * UE::MLDeformer::FMLDeformerEditorModel::GetModel() const
```

Возвращает результат Model.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–847

```
847 Возвращает Model.Get()
```

<a id="sym-80146"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetWorld

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 850 · prototype

```
UE_API UWorld * UE::MLDeformer::FMLDeformerEditorModel::GetWorld() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79013)

Комментарий исходника

```
Get a pointer to the world that our editor is displaying. Cannot be nullptr.
```

<a id="sym-80147"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetEditorActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 853 · function

```
const TArray<FMLDeformerEditorActor * > & UE::MLDeformer::FMLDeformerEditorModel::GetEditorActors() const
```

Границы Ctags · строки 853–853

```
853 Возвращает EditorActors
```

<a id="sym-80148"></a>

## UE::MLDeformer::FMLDeformerEditorModel::FindEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 856 · prototype

```
UE_API FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerEditorModel::FindEditorActor(int32 ActorTypeID) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79031)

Комментарий исходника

```
Find an editor actor with a specific ID, or return nullptr when not found.
```

<a id="sym-80149"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsReadyForTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 859 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::IsReadyForTraining() const
```

AST · строки 859–859

```
859 Возвращает bIsReadyForTraining
```

<a id="sym-80150"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetSamplerForTrainingAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 866 · function

```
FMLDeformerSampler * UE::MLDeformer::FMLDeformerEditorModel::GetSamplerForTrainingAnim(int32 AnimIndex) const
```

AST · строки 866–866

```
866 Возвращает Samplers.IsValidIndex(AnimIndex) ? Samplers[AnimIndex].Get() : nullptr
```

<a id="sym-80151"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetResamplingInputOutputsNeeded

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 873 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetResamplingInputOutputsNeeded(bool bNeeded)
```

Выполняет присваивание bNeedToResampleInputOutputs из bNeeded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 873–873

```
873 Записывает в bNeedToResampleInputOutputs значение bNeeded
```

<a id="sym-80152"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetResamplingInputOutputsNeeded

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 880 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::GetResamplingInputOutputsNeeded() const
```

AST · строки 880–880

```
880 Возвращает bNeedToResampleInputOutputs
```

<a id="sym-80153"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetBaseAssetChangedErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 886 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorModel::GetBaseAssetChangedErrorText() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79062)

Комментарий исходника

```
Check whether the vertex counts of the skeletal mesh have changed compared to the one we have trained on.
@return An error string if there is an error, otherwise an empty text object is returned.
```

<a id="sym-80154"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetVertexMapChangedErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 893 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorModel::GetVertexMapChangedErrorText() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79063)

Комментарий исходника

```
Check whether the vertex map has changed or not.
This basically checks whether the vertex order has changed.
@return An error string if there is an error, otherwise an empty text object is returned.
```

<a id="sym-80155"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetInputsErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 900 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorModel::GetInputsErrorText() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79065)

Комментарий исходника

```
Check for errors in the inputs. This basically checks if there are bones or curves to train on.
If there aren't any it will give some error.
@return An error string if there is an error, otherwise an empty text object is returned.
```

<a id="sym-80156"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetIncompatibleSkeletonErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 906 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorModel::GetIncompatibleSkeletonErrorText(const USkeletalMesh * InSkelMesh,const UAnimSequence * InAnimSeq) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79066)

Комментарий исходника

```
Check for incompatible skeletons between the skeletal mesh and anim sequence skeleton.
@return An error string if there is an error, otherwise an empty text object is returned.
```

<a id="sym-80157"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetSkeletalMeshNeedsReimportErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 914 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorModel::GetSkeletalMeshNeedsReimportErrorText() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79064)

Комментарий исходника

```
Check to see if the skeletal mesh has to be reimported because it misses some newly added data.
We have added imported mesh information to the Fbx importer. Older assets won't have this info, while this is required
to make the ML Deformer work properly.
@return An error string if there is an error, otherwise an empty text object is returned.
```

<a id="sym-80158"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetTargetAssetChangedErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 921 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorModel::GetTargetAssetChangedErrorText() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79067)

Комментарий исходника

```
Check whether the vertex count in the target mesh has changed or not.
If this is the case you would need to re-train the model.
@return An error string if there is an error, otherwise an empty text object is returned.
```

<a id="sym-80159"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetEditorInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 929 · function

```
UMLDeformerInputInfo * UE::MLDeformer::FMLDeformerEditorModel::GetEditorInputInfo() const
```

Возвращает результат EditorInputInfo.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–929

```
929 Возвращает EditorInputInfo.Get()
```

<a id="sym-80160"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateEditorInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 934 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateEditorInputInfo()
```

[Разбор связанной реализации](symbols-0080.md#sym-79012)

Комментарий исходника

```
Update the editor's input info based on the current UI settings.
```

<a id="sym-80161"></a>

## UE::MLDeformer::FMLDeformerEditorModel::TriggerInputAssetChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 941 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::TriggerInputAssetChanged(bool bRefreshVizSettings=false)
```

[Разбор связанной реализации](symbols-0080.md#sym-79097)

Комментарий исходника

```
This will call OnInputAssetsChanged first, followed by OnPostInputAssetChanged.
It then will update the editor only flags for the assets, and then forces a refresh of the model details panel and optionally also the visualization settings panel.
@param bRefreshVizSettings Set to true if you want the visualization settings details panel to also refresh.
```

<a id="sym-80162"></a>

## UE::MLDeformer::FMLDeformerEditorModel::InitBoneIncludeListToAnimatedBonesOnly

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 948 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::InitBoneIncludeListToAnimatedBonesOnly()
```

[Разбор связанной реализации](symbols-0080.md#sym-79073)

Комментарий исходника

```
Initialize the bone include list of the runtime model to the set of bones that are animated.
A bone is seen as animated if its animation data has keyframes that have a different value than the first keyframe.
So if the bone's animation data has 1000 keyframes, and they are all the same value, it won't see it as animated.
```

<a id="sym-80163"></a>

## UE::MLDeformer::FMLDeformerEditorModel::InitCurveIncludeListToAnimatedCurvesOnly

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 955 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::InitCurveIncludeListToAnimatedCurvesOnly()
```

[Разбор связанной реализации](symbols-0080.md#sym-79074)

Комментарий исходника

```
Initialize the curve include list of the runtime model to the set of curves that are animated.
A curve is seen as animated if its animation data has keyframes that have a different value than the first keyframe.
So if the curve's animation data has 1000 keyframes, and they are all the same value, it won't see it as animated.
```

<a id="sym-80164"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedBonesToBonesIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 960 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedBonesToBonesIncludeList()
```

[Разбор связанной реализации](symbols-0080.md#sym-79069)

Комментарий исходника

```
Add all animated bones to the bone include list.
```

<a id="sym-80165"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedCurvesToCurvesIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 965 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedCurvesToCurvesIncludeList()
```

[Разбор связанной реализации](symbols-0080.md#sym-79071)

Комментарий исходника

```
Add all animated curves to the curve include list.
```

<a id="sym-80166"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetNumCurvesOnSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 972 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetNumCurvesOnSkeletalMesh(USkeletalMesh * SkelMesh) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79098)

Комментарий исходника

```
Get the number of curves on a specific skeletal mesh.
@param SkelMesh The skeletal mesh to get the curves count from.
@return The number of curves found on the skeletal mesh.
```

<a id="sym-80167"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetCurrentTrainingFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 979 · function

```
int32 UE::MLDeformer::FMLDeformerEditorModel::GetCurrentTrainingFrame() const
```

AST · строки 979–979

```
979 Возвращает CurrentTrainingFrame
```

<a id="sym-80168"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CheckTrainingDataFrameChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 985 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CheckTrainingDataFrameChanged()
```

[Разбор связанной реализации](symbols-0080.md#sym-79080)

Комментарий исходника

```
Check whether our training data frame number changed.
We have a TrainingFrameNumber and a CurrentTrainingFrame. If they don't match it will call OnTrainingDataFrameChanged.
```

<a id="sym-80169"></a>

## UE::MLDeformer::FMLDeformerEditorModel::FindMLDeformerComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 992 · prototype

```
UE_API UMLDeformerComponent * UE::MLDeformer::FMLDeformerEditorModel::FindMLDeformerComponent(int32 ActorID=ActorID_Test_MLDeformed) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79130)

Комментарий исходника

```
Find the ML Deformer component of a given editor actor.
@param ActorID The actor ID to get the component for.
@return A pointer to the ML Deformer component, if it exists on the actor, otherwise nullptr is returned.
```

<a id="sym-80170"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CorrectedFrameTime

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1001 · prototype

```
UE_API float UE::MLDeformer::FMLDeformerEditorModel::CorrectedFrameTime(int32 FrameNumber,float FrameTimeForFrameNumber,FFrameRate FrameRate)
```

[Разбор связанной реализации](symbols-0080.md#sym-79041)

Комментарий исходника

```
Correct floating point errors that can cause issues when sampling animation using step timing.
@param FrameNumber The desired frame number.
@param FrameTimeForFrameNumber The frame time computed for the frame number, which may have conversion errors.
@param FrameRate The frame rate for conversion.
@return A corrected frame time, which is equal to FrameTimeForFrameNumber unless a floating point error means the floor is not equal to the FrameNumber.
```

<a id="sym-80171"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1003 · function

```
TSharedPtr<SMLDeformerInputWidget> UE::MLDeformer::FMLDeformerEditorModel::GetInputWidget() const
```

AST · строки 1003–1003

```
1003 Возвращает InputWidget
```

<a id="sym-80172"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1004 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::SetInputWidget(const TSharedPtr<SMLDeformerInputWidget> & Widget)
```

Выполняет присваивание InputWidget из Widget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1004–1004

```
1004 Записывает в InputWidget значение Widget
```

<a id="sym-80173"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetSamplerForActiveAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1006 · prototype

```
UE_API FMLDeformerSampler * UE::MLDeformer::FMLDeformerEditorModel::GetSamplerForActiveAnim() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79075)

<a id="sym-80174"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetActiveTrainingInputAnimIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1008 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetActiveTrainingInputAnimIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0080.md#sym-79076)

<a id="sym-80175"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetActiveTrainingInputAnimIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1009 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::GetActiveTrainingInputAnimIndex() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79135)

<a id="sym-80176"></a>

## UE::MLDeformer::FMLDeformerEditorModel::InvalidateDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1012 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::InvalidateDeltas()
```

[Разбор связанной реализации](symbols-0080.md#sym-79140)

Комментарий исходника

```
Mark the deltas to be updated on next Tick.
```

<a id="sym-80177"></a>

## UE::MLDeformer::FMLDeformerEditorModel::FindVertexAttributes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1018 · prototype

```
UE_API TVertexAttributesConstRef<float> UE::MLDeformer::FMLDeformerEditorModel::FindVertexAttributes(FName AttributeName) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79146)

Комментарий исходника

```
Find the float based vertex attributes on the skeletal map that have a given name.
You can check whether the attribute data has been found using ReturnedValue.IsValid().
```

<a id="sym-80178"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsScrubbingTimeline

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1021 · function

```
bool UE::MLDeformer::FMLDeformerEditorModel::IsScrubbingTimeline() const
```

AST · строки 1021–1021

```
1021 Возвращает bIsScrubbingTimeline
```

<a id="sym-80179"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetVertexAttributeNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1024 · function

```
const TArray<TSharedPtr<FName>> & UE::MLDeformer::FMLDeformerEditorModel::GetVertexAttributeNames() const
```

Границы Ctags · строки 1024–1024

```
1024 Возвращает VertexAttributeNames
```

<a id="sym-80180"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateVertexAttributeNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1027 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateVertexAttributeNames()
```

[Разбор связанной реализации](symbols-0080.md#sym-79007)

Комментарий исходника

```
Update the vertex attribute names array as returned by GetVertexAttributeNames(). This is some array that can be used for UI elements like combo boxes.
```

<a id="sym-80181"></a>

## UE::MLDeformer::FMLDeformerEditorModel::RequestTriggerInputAssetsChangedNextTick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1033 · function

```
void UE::MLDeformer::FMLDeformerEditorModel::RequestTriggerInputAssetsChangedNextTick()
```

Выполняет присваивание bNeedsAssetReinit из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1033–1033

```
1033 Записывает в bNeedsAssetReinit значение true
```

<a id="sym-80182"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CreateSamplers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1036 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::CreateSamplers()
```

[Разбор связанной реализации](symbols-0080.md#sym-79008)

<a id="sym-80183"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedBonesToBonesIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1038 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedBonesToBonesIncludeList(const UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0080.md#sym-79068)

<a id="sym-80184"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedCurvesToCurvesIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1039 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::AddAnimatedCurvesToCurvesIncludeList(const UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0080.md#sym-79070)

<a id="sym-80185"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnPostEditChangeProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1045 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnPostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79125)

Комментарий исходника

```
Executed when a property changes by a change in the UI.
This internally calls OnPropertyChanged.
```

<a id="sym-80186"></a>

## UE::MLDeformer::FMLDeformerEditorModel::BroadcastPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1051 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::BroadcastPropertyChanged(const FName PropertyName)
```

[Разбор связанной реализации](symbols-0080.md#sym-79147)

Комментарий исходника

```
Trigger a PostEditChangeProperty using a ValueSet event type, on the model, which will also trigger the OnPostEditChangeProperty.
@param PropertyName The name of the property to trigger it for.
```

<a id="sym-80187"></a>

## UE::MLDeformer::FMLDeformerEditorModel::OnObjectModified

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1060 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0080.md#sym-79009)

Комментарий исходника

```
Called whenever an engine object is being modified.
Use this to set the reinitialize assets flag. For example when a skeletal mesh or anim sequence change (being modified or reimported), we should 
set the bNeedsAssetReinit member to true, to trigger the actor components and UI etc to be reinitialized.
The default implementation of this method will check for changes in the skeletal mesh and training and test anim sequence.
If you want to check more things (your target mesh), you need to check for that.
```

<a id="sym-80188"></a>

## UE::MLDeformer::FMLDeformerEditorModel::DeleteEditorActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1067 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::DeleteEditorActors()
```

[Разбор связанной реализации](symbols-0080.md#sym-79029)

Комментарий исходника

```
Delete all editor actors.
This does not actually delete the actors in the world.
You can call ClearWorld to include that.
```

<a id="sym-80189"></a>

## UE::MLDeformer::FMLDeformerEditorModel::SetTimelineAnimNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1072 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::SetTimelineAnimNames(const TArray<TSharedPtr<FMLDeformerTrainingInputAnimName>> & AnimNames)
```

[Разбор связанной реализации](symbols-0080.md#sym-79030)

Комментарий исходника

```
Set the names of the anim sequences in the timeline.
```

<a id="sym-80190"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsEditorReadyForTrainingBasicChecks

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1080 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorModel::IsEditorReadyForTrainingBasicChecks()
```

[Разбор связанной реализации](symbols-0080.md#sym-79094)

Комментарий исходника

```
Perform some basic checks to see if the editor can be ready to train the model.
This checks whether there is an anim sequence, target mesh, and skeletal mesh.
It can be called inside the UpdateIsReadyForTrainingState method, which can then do additional checks afterwards.
@return Returns true when at least the basic required inputs have been selected, false if not.
```

<a id="sym-80191"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetVisualizationModeBaseActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1087 · prototype

```
UE_API FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerEditorModel::GetVisualizationModeBaseActor() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79050)

Комментарий исходника

```
Get the base actor depending on the currently active mode (train or test mode).
The base actor is the linear-skinned one.
@return A pointer to the linear skinned actor in either test or training mode.
```

<a id="sym-80192"></a>

## UE::MLDeformer::FMLDeformerEditorModel::GetAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1094 · prototype

```
UE_API const UAnimSequence * UE::MLDeformer::FMLDeformerEditorModel::GetAnimSequence() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79104)

Комментарий исходника

```
Get the animation sequence, either the test or training one, depending on in which mode we are in.
This can return a nullptr if no anim sequence has been set up yet.
@return A pointer to the test sequence when we are in test mode, or the training anim sequence if we are in training mode.
```

<a id="sym-80193"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CalcTimelinePosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1101 · prototype

```
UE_API double UE::MLDeformer::FMLDeformerEditorModel::CalcTimelinePosition() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79122)

Комментарий исходника

```
Calculate the current timeline position offset, of the currently selected frame.
This depends on whether we are in test or training mode.
@return The timeline offset, in seconds.
```

<a id="sym-80194"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateRanges

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1106 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateRanges()
```

[Разбор связанной реализации](symbols-0080.md#sym-79105)

Комментарий исходника

```
Update the timeline related ranges, based on the length of the training or testing data.
```

<a id="sym-80195"></a>

## UE::MLDeformer::FMLDeformerEditorModel::AddCompareActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1108 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::AddCompareActor(int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0080.md#sym-79131)

<a id="sym-80196"></a>

## UE::MLDeformer::FMLDeformerEditorModel::RemoveCompareActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1109 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::RemoveCompareActor(int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0080.md#sym-79132)

<a id="sym-80197"></a>

## UE::MLDeformer::FMLDeformerEditorModel::RemoveAllCompareActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1110 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::RemoveAllCompareActors()
```

[Разбор связанной реализации](symbols-0080.md#sym-79133)

<a id="sym-80198"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateCompareActorLabels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1111 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateCompareActorLabels()
```

[Разбор связанной реализации](symbols-0080.md#sym-79134)

<a id="sym-80199"></a>

## UE::MLDeformer::FMLDeformerEditorModel::CalcNumValidCompareActorsPriorTo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1113 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModel::CalcNumValidCompareActorsPriorTo(int32 CompareActorIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79019)

<a id="sym-80200"></a>

## UE::MLDeformer::FMLDeformerEditorModel::IsAnimIndexValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1114 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorModel::IsAnimIndexValid(int32 AnimIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79020)

<a id="sym-80201"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateLODMappings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1116 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateLODMappings()
```

[Разбор связанной реализации](symbols-0080.md#sym-79021)

<a id="sym-80202"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateStepInterpolationMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1123 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateStepInterpolationMode()
```

[Разбор связанной реализации](symbols-0080.md#sym-79145)

Комментарий исходника

```
Update whether we force to use step interpolation on the ML Deformed model or not.
Step interpolation is needed when we are enabled heatmaps and have a ground truth mesh and are in ground truth heatmap mode.
This will modify the AnimInstance's ForceStepInterpolation state on just the ML Deformed model. It can also disable it when needed.
```

<a id="sym-80203"></a>

## UE::MLDeformer::FMLDeformerEditorModel::UpdateHeatMapMaterialBasedOnMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1131 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModel::UpdateHeatMapMaterialBasedOnMode()
```

[Разбор связанной реализации](symbols-0080.md#sym-79052)

Комментарий исходника

```
Because of some technical reasons we cannot display a correct ground truth heat map at the moment while playing an animation.
Scrubbing works fine though, because we can align on the right keyframes then.
This method will look whether we are having heatmaps enabled or not, and if we are playing or not and if we're in ground truth mode.
It then disables or enables the heatmap material based on the current state.
```

<a id="sym-80204"></a>

## UE::MLDeformer::TrainModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModel.h, строка 1249 · function

```
ETrainingResult UE::MLDeformer::TrainModel(FMLDeformerEditorModel * EditorModel)
```

AST · строки 1249–1267

```
1252 Объявляет — TArray<UClass*> TrainingModels;
1253 Вызывает GetDerivedClasses(TrainingModelClass::StaticClass(), TrainingModels, false)
1254 Если (TrainingModels.IsEmpty())
1257   Возвращает ETrainingResult::FailPythonError
1262 Вызывает EditorModel->TriggerInputAssetChanged(false)
1263 Объявляет — TrainingModelClass* TrainingModel = Cast<TrainingModelClass>(TrainingModels.Last()->GetDefaultObject());
1264 Вызывает TrainingModel->Init(EditorModel)
1265 Объявляет — const int32 ReturnCode = TrainingModel->Train();
1266 Возвращает static_cast<ETrainingResult>(ReturnCode)
```

<a id="sym-80205"></a>

## UE::MLDeformer::FMLDeformerEditorModule::StartupModule

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModule.h, строка 28 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0080.md#sym-79148)

Комментарий исходника

```
IModuleInterface overrides.
```

<a id="sym-80206"></a>

## UE::MLDeformer::FMLDeformerEditorModule::ShutdownModule

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModule.h, строка 29 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0080.md#sym-79149)

<a id="sym-80207"></a>

## UE::MLDeformer::FMLDeformerEditorModule::GetModelRegistry

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModule.h, строка 37 · function

```
FMLDeformerEditorModelRegistry & UE::MLDeformer::FMLDeformerEditorModule::GetModelRegistry()
```

Границы Ctags · строки 37–37

```
37 Возвращает ModelRegistry
```

<a id="sym-80208"></a>

## UE::MLDeformer::FMLDeformerEditorModule::GetModelRegistry

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModule.h, строка 38 · function

```
const FMLDeformerEditorModelRegistry & UE::MLDeformer::FMLDeformerEditorModule::GetModelRegistry() const
```

Границы Ctags · строки 38–38

```
38 Возвращает ModelRegistry
```

<a id="sym-80209"></a>

## UE::MLDeformer::FMLDeformerEditorModule::SetModelRegistry

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorModule.h, строка 45 · function

```
void UE::MLDeformer::FMLDeformerEditorModule::SetModelRegistry(const FMLDeformerEditorModelRegistry & Registry)
```

Выполняет присваивание ModelRegistry из Registry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в ModelRegistry значение Registry
```

<a id="sym-80210"></a>

## UE::MLDeformer::FMLDeformerEditorStyle::FMLDeformerEditorStyle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorStyle.h, строка 18 · prototype

```
UE_API UE::MLDeformer::FMLDeformerEditorStyle::FMLDeformerEditorStyle()
```

[Разбор связанной реализации](symbols-0080.md#sym-79150)

<a id="sym-80211"></a>

## UE::MLDeformer::FMLDeformerEditorStyle::~FMLDeformerEditorStyle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorStyle.h, строка 19 · prototype

```
UE_API UE::MLDeformer::FMLDeformerEditorStyle::~FMLDeformerEditorStyle()
```

[Разбор связанной реализации](symbols-0080.md#sym-79151)

<a id="sym-80212"></a>

## UE::MLDeformer::FMLDeformerEditorStyle::Get

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorStyle.h, строка 21 · prototype

```
UE_API FMLDeformerEditorStyle & UE::MLDeformer::FMLDeformerEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0080.md#sym-79152)

<a id="sym-80213"></a>

## UE::MLDeformer::FToolsMenuExtender::~FToolsMenuExtender

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 41 · prototype

```
UE::MLDeformer::FToolsMenuExtender::~FToolsMenuExtender()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-80214"></a>

## UE::MLDeformer::FToolsMenuExtender::GetMenuEntry

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 42 · prototype

```
FMenuEntryParams UE::MLDeformer::FToolsMenuExtender::GetMenuEntry(FMLDeformerEditorToolkit & Toolkit) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-80215"></a>

## UE::MLDeformer::FToolsMenuExtender::GetTabSummoner

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 43 · function

```
TSharedPtr<FWorkflowTabFactory> UE::MLDeformer::FToolsMenuExtender::GetTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & Toolkit) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 43–43

```
43 Возвращает nullptr
```

<a id="sym-80216"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::~FMLDeformerEditorToolkit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 61 · prototype

```
UE_API UE::MLDeformer::FMLDeformerEditorToolkit::~FMLDeformerEditorToolkit()
```

[Разбор связанной реализации](symbols-0080.md#sym-79153)

<a id="sym-80217"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::InitAssetEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 64 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMLDeformerAsset * InDeformerAsset)
```

[Разбор связанной реализации](symbols-0080.md#sym-79154)

Комментарий исходника

```
Initialize the asset editor. This will register the application mode, init the preview scene, etc.
```

<a id="sym-80218"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::RegisterTabSpawners

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 70 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0080.md#sym-79157)

Комментарий исходника

```
FAssetEditorToolkit overrides.
```

<a id="sym-80219"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::UnregisterTabSpawners

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 71 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0080.md#sym-79158)

<a id="sym-80220"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetToolkitFName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 72 · prototype

```
UE_API FName UE::MLDeformer::FMLDeformerEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79191)

<a id="sym-80221"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetBaseToolkitName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 73 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79192)

<a id="sym-80222"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetToolkitName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 74 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79194)

<a id="sym-80223"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetWorldCentricTabColorScale

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 75 · prototype

```
UE_API FLinearColor UE::MLDeformer::FMLDeformerEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79195)

<a id="sym-80224"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetWorldCentricTabPrefix

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 76 · prototype

```
UE_API FString UE::MLDeformer::FMLDeformerEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79196)

<a id="sym-80225"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::AddViewportOverlayWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 77 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0080.md#sym-79224)

<a id="sym-80226"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::RemoveViewportOverlayWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 78 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

[Разбор связанной реализации](symbols-0080.md#sym-79225)

<a id="sym-80227"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetReferencerName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 82 · function

```
FString UE::MLDeformer::FMLDeformerEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMLDeformerEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает TEXT("FMLDeformerEditorToolkit")
```

<a id="sym-80228"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::AddReferencedObjects

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 83 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0080.md#sym-79197)

<a id="sym-80229"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::Tick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 87 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0080.md#sym-79226)

Комментарий исходника

```
FTickableEditorObject overrides.
```

<a id="sym-80230"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetTickableTickType

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 88 · function

```
ETickableTickType UE::MLDeformer::FMLDeformerEditorToolkit::GetTickableTickType() const
```

AST · строки 88–88

```
88 Возвращает ETickableTickType::Always
```

<a id="sym-80231"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetStatId

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 89 · prototype

```
UE_API TStatId UE::MLDeformer::FMLDeformerEditorToolkit::GetStatId() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79198)

<a id="sym-80232"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::PostUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 93 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0080.md#sym-79199)

Комментарий исходника

```
FEditorUndoClient overrides.
```

<a id="sym-80233"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::PostRedo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 94 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0080.md#sym-79200)

<a id="sym-80234"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetPersonaToolkit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 98 · prototype

```
UE_API TSharedRef<IPersonaToolkit> UE::MLDeformer::FMLDeformerEditorToolkit::GetPersonaToolkit() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79156)

Комментарий исходника

```
IHasPersonaToolkit overrides.
```

<a id="sym-80235"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetPersonaToolkitPointer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 99 · function

```
IPersonaToolkit * UE::MLDeformer::FMLDeformerEditorToolkit::GetPersonaToolkitPointer() const
```

Возвращает результат PersonaToolkit.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает PersonaToolkit.Get()
```

<a id="sym-80236"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SetVizSettingsDetailsView

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 102 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::SetVizSettingsDetailsView(TSharedPtr<IDetailsView> InDetailsView)
```

Выполняет присваивание VizSettingsDetailsView из InDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в VizSettingsDetailsView значение InDetailsView
```

<a id="sym-80237"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetVizSettingsDetailsView

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 103 · prototype

```
UE_API IDetailsView * UE::MLDeformer::FMLDeformerEditorToolkit::GetVizSettingsDetailsView() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79210)

<a id="sym-80238"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetModelDetailsView

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 105 · prototype

```
UE_API IDetailsView * UE::MLDeformer::FMLDeformerEditorToolkit::GetModelDetailsView() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79209)

<a id="sym-80239"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SetTimeSlider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 107 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::SetTimeSlider(TSharedPtr<SMLDeformerTimeline> InTimeSlider)
```

[Разбор связанной реализации](symbols-0080.md#sym-79211)

<a id="sym-80240"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetTimeSlider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 108 · prototype

```
UE_API SMLDeformerTimeline * UE::MLDeformer::FMLDeformerEditorToolkit::GetTimeSlider() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79212)

<a id="sym-80241"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetDeformerAsset

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 110 · function

```
UMLDeformerAsset * UE::MLDeformer::FMLDeformerEditorToolkit::GetDeformerAsset() const
```

Возвращает результат DeformerAsset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает DeformerAsset.Get()
```

<a id="sym-80242"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 111 · function

```
FMLDeformerEditorModel * UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModel()
```

Возвращает результат ActiveModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает ActiveModel.Get()
```

<a id="sym-80243"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModelPointer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 112 · function

```
TWeakPtr<FMLDeformerEditorModel> UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModelPointer()
```

AST · строки 112–112

```
112 Возвращает TWeakPtr<FMLDeformerEditorModel>(ActiveModel)
```

<a id="sym-80244"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 113 · function

```
const FMLDeformerEditorModel * UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModel() const
```

Возвращает результат ActiveModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает ActiveModel.Get()
```

<a id="sym-80245"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetApplicationMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 114 · function

```
FMLDeformerApplicationMode * UE::MLDeformer::FMLDeformerEditorToolkit::GetApplicationMode() const
```

AST · строки 114–114

```
114 Возвращает ApplicationMode
```

<a id="sym-80246"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetViewport

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 115 · function

```
TSharedPtr<IPersonaViewport> UE::MLDeformer::FMLDeformerEditorToolkit::GetViewport() const
```

AST · строки 115–115

```
115 Возвращает PersonaViewport
```

<a id="sym-80247"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SetNeedsPaintModeDisable

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 117 · function

```
void UE::MLDeformer::FMLDeformerEditorToolkit::SetNeedsPaintModeDisable(bool bNeedsDisable)
```

Выполняет присваивание bNeedsPaintModeDisable из bNeedsDisable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в bNeedsPaintModeDisable значение bNeedsDisable
```

<a id="sym-80248"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::CalcTimelinePosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 119 · prototype

```
UE_API double UE::MLDeformer::FMLDeformerEditorToolkit::CalcTimelinePosition() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79213)

<a id="sym-80249"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::OnTimeSliderScrubPositionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 120 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::OnTimeSliderScrubPositionChanged(double NewScrubTime,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0080.md#sym-79214)

<a id="sym-80250"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::UpdateTimeSliderRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 121 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::UpdateTimeSliderRange()
```

[Разбор связанной реализации](symbols-0080.md#sym-79215)

<a id="sym-80251"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SetTimeSliderRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 122 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::SetTimeSliderRange(double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0080.md#sym-79216)

<a id="sym-80252"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::EnablePaintMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 124 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::EnablePaintMode()
```

[Разбор связанной реализации](symbols-0080.md#sym-79220)

<a id="sym-80253"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::DisablePaintMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 125 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::DisablePaintMode()
```

[Разбор связанной реализации](symbols-0080.md#sym-79221)

<a id="sym-80254"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::IsDefaultModeActive

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 126 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorToolkit::IsDefaultModeActive() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79222)

<a id="sym-80255"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::IsPaintModeActive

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 127 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorToolkit::IsPaintModeActive() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79223)

<a id="sym-80256"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::IsInitialized

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 129 · function

```
bool UE::MLDeformer::FMLDeformerEditorToolkit::IsInitialized() const
```

AST · строки 129–129

```
129 Возвращает bIsInitialized
```

<a id="sym-80257"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SwitchModelType

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 137 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorToolkit::SwitchModelType(UClass * ModelType,bool bForceChange)
```

[Разбор связанной реализации](symbols-0080.md#sym-79217)

Комментарий исходника

```
Switch the editor to a given model type.
@param ModelType The model type you want to switch to, for example something like: UNeuralMorphModel::StaticClass().
@param bForceChange Force changing to this model? This will suppress any UI popups.
@return Returns true in case we successfully switched model types, or otherwise false is returned.
```

<a id="sym-80258"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::SwitchVizMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 144 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::SwitchVizMode(EMLDeformerVizMode Mode)
```

[Разбор связанной реализации](symbols-0080.md#sym-79164)

Комментарий исходника

```
Switch the editor's visualization mode.
This essentially allows you to switch the UI between testing and training modes.
@param Mode The mode to switch to.
```

<a id="sym-80259"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::Train

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 146 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorToolkit::Train(bool bSuppressDialogs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79171)

<a id="sym-80260"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::IsTrainButtonEnabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 147 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorToolkit::IsTrainButtonEnabled() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79172)

<a id="sym-80261"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::IsTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 148 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorToolkit::IsTraining() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79169)

<a id="sym-80262"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 151 · prototype

```
UE_API AActor * UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugActor() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79170)

Комментарий исходника

```
Get the actor we want to debug, if any. Returns a nullptr when we don't want to debug anything.
```

<a id="sym-80263"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugActorComponentSpaceTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 154 · prototype

```
UE_API TArray<FTransform> UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugActorComponentSpaceTransforms() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79205)

Комментарий исходника

```
Get the component space transforms of the actor we want to debug. Returns an empty array if GetDebugActor returns a nullptr.
```

<a id="sym-80264"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::ZoomOnActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 156 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::ZoomOnActors()
```

[Разбор связанной реализации](symbols-0080.md#sym-79206)

<a id="sym-80265"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 158 · function

```
TSharedPtr<SMLDeformerDebugSelectionWidget> UE::MLDeformer::FMLDeformerEditorToolkit::GetDebugWidget() const
```

AST · строки 158–158

```
158 Возвращает DebugWidget
```

<a id="sym-80266"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::AddToolsMenuExtender

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 160 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::AddToolsMenuExtender(TUniquePtr<FToolsMenuExtender> Extender)
```

[Разбор связанной реализации](symbols-0080.md#sym-79218)

<a id="sym-80267"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetToolsMenuExtenders

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 161 · prototype

```
UE_API TConstArrayView<TUniquePtr<FToolsMenuExtender>> UE::MLDeformer::FMLDeformerEditorToolkit::GetToolsMenuExtenders()
```

[Разбор связанной реализации](symbols-0080.md#sym-79219)

<a id="sym-80268"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::OnModelChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 164 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::OnModelChanged(int Index,bool bForceChange)
```

[Разбор связанной реализации](symbols-0080.md#sym-79165)

<a id="sym-80269"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::ExtendToolbar

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 167 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0080.md#sym-79159)

Комментарий исходника

```
Toolbar related.
```

<a id="sym-80270"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 168 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0080.md#sym-79174)

<a id="sym-80271"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::HandlePreviewSceneCreated

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 171 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

[Разбор связанной реализации](symbols-0080.md#sym-79201)

Комментарий исходника

```
Preview scene setup.
```

<a id="sym-80272"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::HandleViewportCreated

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 172 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InPersonaViewport)
```

[Разбор связанной реализации](symbols-0080.md#sym-79207)

<a id="sym-80273"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::HandleDetailsCreated

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 173 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

[Разбор связанной реализации](symbols-0080.md#sym-79202)

<a id="sym-80274"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::OnFinishedChangingDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 174 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::OnFinishedChangingDetails(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79203)

<a id="sym-80275"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::ShowNotification

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 177 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::ShowNotification(const FText & Message,SNotificationItem::ECompletionState State,bool PlaySound) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79193)

Комментарий исходника

```
Helpers.
```

<a id="sym-80276"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetOverlayText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 178 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorToolkit::GetOverlayText() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79208)

<a id="sym-80277"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::OnSwitchedVisualizationMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 179 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::OnSwitchedVisualizationMode()
```

[Разбор связанной реализации](symbols-0080.md#sym-79204)

<a id="sym-80278"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::HandleTrainingResult

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 180 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerEditorToolkit::HandleTrainingResult(ETrainingResult TrainingResult,double TrainingDuration,bool & bOutUsePartiallyTrained,bool bSuppressDialogs,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0080.md#sym-79190)

<a id="sym-80279"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModelName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 181 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorToolkit::GetActiveModelName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79168)

<a id="sym-80280"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetCurrentVizModeName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 182 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorToolkit::GetCurrentVizModeName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79167)

<a id="sym-80281"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetVizModeName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 183 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerEditorToolkit::GetVizModeName(EMLDeformerVizMode Mode) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79166)

<a id="sym-80282"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::ShowNoModelsWarningIfNeeded

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 184 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorToolkit::ShowNoModelsWarningIfNeeded()
```

[Разбор связанной реализации](symbols-0080.md#sym-79155)

<a id="sym-80283"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetDebuggingVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 185 · prototype

```
UE_API EVisibility UE::MLDeformer::FMLDeformerEditorToolkit::GetDebuggingVisibility() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79189)

<a id="sym-80284"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GetTrainingStatusIcon

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 186 · prototype

```
UE_API FSlateIcon UE::MLDeformer::FMLDeformerEditorToolkit::GetTrainingStatusIcon() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79173)

<a id="sym-80285"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GenerateModelButtonContents

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 188 · prototype

```
UE_API TSharedRef<SWidget> UE::MLDeformer::FMLDeformerEditorToolkit::GenerateModelButtonContents(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0080.md#sym-79161)

<a id="sym-80286"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GenerateVizModeButtonContents

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 189 · prototype

```
UE_API TSharedRef<SWidget> UE::MLDeformer::FMLDeformerEditorToolkit::GenerateVizModeButtonContents(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0080.md#sym-79160)

<a id="sym-80287"></a>

## UE::MLDeformer::FMLDeformerEditorToolkit::GenerateToolsMenuContents

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerEditorToolkit.h, строка 190 · prototype

```
UE_API TSharedRef<SWidget> UE::MLDeformer::FMLDeformerEditorToolkit::GenerateToolsMenuContents(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0080.md#sym-79162)

<a id="sym-80288"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::FMLDeformerGeomCacheActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 22 · prototype

```
UE_API UE::MLDeformer::FMLDeformerGeomCacheActor::FMLDeformerGeomCacheActor(const FConstructSettings & Settings)
```

[Разбор связанной реализации](symbols-0080.md#sym-79227)

<a id="sym-80289"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::SetGeometryCacheComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 24 · function

```
void UE::MLDeformer::FMLDeformerGeomCacheActor::SetGeometryCacheComponent(UGeometryCacheComponent * Component)
```

Выполняет присваивание GeomCacheComponent из Component. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в GeomCacheComponent значение Component
```

<a id="sym-80290"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::GetGeometryCacheComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 25 · function

```
UGeometryCacheComponent * UE::MLDeformer::FMLDeformerGeomCacheActor::GetGeometryCacheComponent() const
```

AST · строки 25–25

```
25 Возвращает GeomCacheComponent
```

<a id="sym-80291"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::SetVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 28 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheActor::SetVisibility(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0080.md#sym-79228)

Комментарий исходника

```
FMLDeformerEditorActor overrides.
```

<a id="sym-80292"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::IsVisible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 29 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerGeomCacheActor::IsVisible() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79229)

<a id="sym-80293"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::HasVisualMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 30 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerGeomCacheActor::HasVisualMesh() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79230)

<a id="sym-80294"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::SetPlayPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 31 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheActor::SetPlayPosition(float TimeInSeconds,bool bAutoPause=true)
```

[Разбор связанной реализации](symbols-0080.md#sym-79231)

<a id="sym-80295"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::GetPlayPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 32 · prototype

```
UE_API float UE::MLDeformer::FMLDeformerGeomCacheActor::GetPlayPosition() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79232)

<a id="sym-80296"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::SetPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 33 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheActor::SetPlaySpeed(float PlaySpeed)
```

[Разбор связанной реализации](symbols-0080.md#sym-79233)

<a id="sym-80297"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::Pause

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 34 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheActor::Pause(bool bPaused)
```

[Разбор связанной реализации](symbols-0080.md#sym-79234)

<a id="sym-80298"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::IsPlaying

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 35 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerGeomCacheActor::IsPlaying() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79235)

<a id="sym-80299"></a>

## UE::MLDeformer::FMLDeformerGeomCacheActor::GetBoundingBox

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheActor.h, строка 36 · prototype

```
UE_API FBox UE::MLDeformer::FMLDeformerGeomCacheActor::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79236)

<a id="sym-80300"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetReferencerName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 28 · function

```
FString UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMLDeformerGeomCacheEditorModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("FMLDeformerGeomCacheEditorModel")
```

<a id="sym-80301"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 32 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::Init(const InitSettings & Settings)
```

[Разбор связанной реализации](symbols-0080.md#sym-79237)

Комментарий исходника

```
FMLDeformerEditorModel overrides.
```

<a id="sym-80302"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CopyBaseSettingsFromModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 33 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CopyBaseSettingsFromModel(const FMLDeformerEditorModel * SourceEditorModel)
```

[Разбор связанной реализации](symbols-0080.md#sym-79238)

<a id="sym-80303"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 34 · prototype

```
UE_API FMLDeformerEditorActor * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateEditorActor(const FMLDeformerEditorActor::FConstructSettings & Settings) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79240)

<a id="sym-80304"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateSamplerObject

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 35 · prototype

```
UE_API TSharedPtr<FMLDeformerSampler> UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateSamplerObject() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79239)

<a id="sym-80305"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateTrainingGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 36 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateTrainingGroundTruthActor(UWorld * World)
```

[Разбор связанной реализации](symbols-0080.md#sym-79247)

<a id="sym-80306"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateTestGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 37 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateTestGroundTruthActor(UWorld * World)
```

[Разбор связанной реализации](symbols-0080.md#sym-79248)

<a id="sym-80307"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetNumTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 38 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetNumTrainingInputAnims() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79254)

<a id="sym-80308"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetTrainingInputAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 39 · prototype

```
UE_API FMLDeformerTrainingInputAnim * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetTrainingInputAnim(int32 Index) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79255)

<a id="sym-80309"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::UpdateNumTrainingFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 40 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::UpdateNumTrainingFrames()
```

[Разбор связанной реализации](symbols-0080.md#sym-79245)

<a id="sym-80310"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::UpdateIsReadyForTrainingState

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 41 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::UpdateIsReadyForTrainingState()
```

[Разбор связанной реализации](symbols-0080.md#sym-79246)

<a id="sym-80311"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 42 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79251)

<a id="sym-80312"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnInputAssetsChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 43 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnInputAssetsChanged()
```

[Разбор связанной реализации](symbols-0080.md#sym-79252)

<a id="sym-80313"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnObjectModified

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 44 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0080.md#sym-79253)

<a id="sym-80314"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::Train

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 45 · prototype

```
UE_API ETrainingResult UE::MLDeformer::FMLDeformerGeomCacheEditorModel::Train()
```

[Разбор связанной реализации](symbols-0080.md#sym-79250)

<a id="sym-80315"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetGeomCacheModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 49 · prototype

```
UE_API UMLDeformerGeomCacheModel * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetGeomCacheModel() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79242)

Комментарий исходника

```
Helpers.
```

<a id="sym-80316"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetGeomCacheVizSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 50 · prototype

```
UE_API UMLDeformerGeomCacheVizSettings * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetGeomCacheVizSettings() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79241)

<a id="sym-80317"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::FindGeomCacheEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 51 · prototype

```
UE_API FMLDeformerGeomCacheActor * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::FindGeomCacheEditorActor(int32 ID) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79243)

<a id="sym-80318"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetActiveGeometryCache

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 52 · prototype

```
UE_API UGeometryCache * UE::MLDeformer::FMLDeformerGeomCacheEditorModel::GetActiveGeometryCache() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79244)

<a id="sym-80319"></a>

## UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateGeomCacheActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheEditorModel.h, строка 68 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheEditorModel::CreateGeomCacheActor(UWorld * World,int32 ActorID,const FName & Name,UGeometryCache * GeomCache,FLinearColor LabelColor,FLinearColor WireframeColor,const FText & LabelText,bool bIsTrainingActor)
```

[Разбор связанной реализации](symbols-0080.md#sym-79249)

Комментарий исходника

```
Creates a geometry cache editor actor (FMLDeformerGeomCacheActor) of a specific ID with a specific geometry cache and label.
This will add a new editor actor to the list of editor actors.
@param World The world to create the actor in.
@param ActorID The ID that the actor will have after creation, for example UE::MLDeformer::ActorID_Train_GroundTruth.
@param Name The name of the actor in the scene.
@param GeomCache The geometry cache to use on this actor.
@param LabelColor The color of the label that is rendered with the editor actor inside the editor viewport.
@param WireframeColor The color of this actor when wireframe rendering is enabled.
@param LabelText The text of the label.
@param bIsTrainingActor Set this to true when the actor is an actor to be used in training mode, or set to false when it is to be used in testing mode.
```

<a id="sym-80320"></a>

## UE::MLDeformer::FMLDeformerGeomCacheModelDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheModelDetails.h, строка 32 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerGeomCacheModelDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-0080.md#sym-79256)

Комментарий исходника

```
FMLDeformerModelDetails overrides.
```

<a id="sym-80321"></a>

## UE::MLDeformer::FMLDeformerGeomCacheModelDetails::AddTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheModelDetails.h, строка 33 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheModelDetails::AddTrainingInputAnims()
```

[Разбор связанной реализации](symbols-0080.md#sym-79257)

<a id="sym-80322"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheSampler.h, строка 28 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheSampler::Init(FMLDeformerEditorModel * InModel,int32 InAnimIndex)
```

[Разбор связанной реализации](symbols-0080.md#sym-79258)

Комментарий исходника

```
FVertexDeltaSampler overrides.
```

<a id="sym-80323"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::Sample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheSampler.h, строка 29 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheSampler::Sample(int32 AnimFrameIndex)
```

[Разбор связанной реализации](symbols-0080.md#sym-79259)

<a id="sym-80324"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::GetTimeAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheSampler.h, строка 30 · prototype

```
UE_API float UE::MLDeformer::FMLDeformerGeomCacheSampler::GetTimeAtFrame(int32 InAnimFrameIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79261)

<a id="sym-80325"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::GetFailedImportedMeshNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheSampler.h, строка 40 · function

```
const TArray<FString> & UE::MLDeformer::FMLDeformerGeomCacheSampler::GetFailedImportedMeshNames() const
```

Границы Ctags · строки 40–40

```
40 Возвращает FailedImportedMeshNames
```

<a id="sym-80326"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::GetGeometryCacheComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheSampler.h, строка 42 · function

```
UGeometryCacheComponent * UE::MLDeformer::FMLDeformerGeomCacheSampler::GetGeometryCacheComponent()
```

AST · строки 42–42

```
42 Возвращает GeometryCacheComponent
```

<a id="sym-80327"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::GetGeometryCacheComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheSampler.h, строка 43 · function

```
UGeometryCacheComponent * UE::MLDeformer::FMLDeformerGeomCacheSampler::GetGeometryCacheComponent() const
```

AST · строки 43–43

```
43 Возвращает GeometryCacheComponent
```

<a id="sym-80328"></a>

## UE::MLDeformer::FMLDeformerGeomCacheSampler::GetMeshMappings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheSampler.h, строка 45 · function

```
const TArray<FMLDeformerGeomCacheMeshMapping> & UE::MLDeformer::FMLDeformerGeomCacheSampler::GetMeshMappings() const
```

Границы Ctags · строки 45–45

```
45 Возвращает MeshMappings
```

<a id="sym-80329"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheTrainingInputAnimCustomize.h, строка 28 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0080.md#sym-79262)

<a id="sym-80330"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheTrainingInputAnimCustomize.h, строка 31 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0080.md#sym-79263)

Комментарий исходника

```
IPropertyTypeCustomization overrides.
```

<a id="sym-80331"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheTrainingInputAnimCustomize.h, строка 32 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0080.md#sym-79264)

<a id="sym-80332"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::FilterAnimSequences

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheTrainingInputAnimCustomize.h, строка 36 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::FilterAnimSequences(const FAssetData & AssetData,USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0080.md#sym-79270)

<a id="sym-80333"></a>

## UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::FindMLDeformerModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheTrainingInputAnimCustomize.h, строка 37 · prototype

```
UE_API UMLDeformerGeomCacheModel * UE::MLDeformer::FMLDeformerGeomCacheTrainingInputAnimCustomization::FindMLDeformerModel(TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79271)

<a id="sym-80334"></a>

## UMLDeformerGeomCacheTrainingModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheTrainingModel.h, строка 24 · prototype

```
UE_API void UMLDeformerGeomCacheTrainingModel::Init(UE::MLDeformer::FMLDeformerEditorModel * InEditorModel)
```

[Разбор связанной реализации](symbols-0080.md#sym-79272)

Комментарий исходника

```
UMLDeformerTrainingModel overrides.
```

<a id="sym-80335"></a>

## UMLDeformerGeomCacheTrainingModel::SampleNextFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheTrainingModel.h, строка 25 · prototype

```
UE_API bool UMLDeformerGeomCacheTrainingModel::SampleNextFrame()
```

[Разбор связанной реализации](symbols-0080.md#sym-79274)

<a id="sym-80336"></a>

## UMLDeformerGeomCacheTrainingModel::GenerateBasicInputsAndOutputBuffers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheTrainingModel.h, строка 32 · prototype

```
UE_API bool UMLDeformerGeomCacheTrainingModel::GenerateBasicInputsAndOutputBuffers(const FString & InputsFilePath,const FString & OutputsFilePath)
```

[Разбор связанной реализации](symbols-0080.md#sym-79276)

Комментарий исходника

```
Sample all input frames.
```

<a id="sym-80337"></a>

## UMLDeformerGeomCacheTrainingModel::FindNextAnimToSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheTrainingModel.h, строка 42 · prototype

```
UE_API bool UMLDeformerGeomCacheTrainingModel::FindNextAnimToSample(int32 & OutNextAnimIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79273)

Комментарий исходника

```
Find the next input animation to sample from.
This is an index inside the training input animations list.
This assumes the SampleAnimIndex member as starting point. The method does not modify this member directly, unless passed in as parameter.
@param OutNextAnimIndex The next animation index to sample from when we take our next sample.
@return Returns true when we found our next animation to sample. Returns false when we already sampled everything.
```

<a id="sym-80338"></a>

## UE::MLDeformer::FMLDeformerGeomCacheVizSettingsDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheVizSettingsDetails.h, строка 25 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerGeomCacheVizSettingsDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-0080.md#sym-79277)

Комментарий исходника

```
FMLDeformerVizSettingsDetails overrides.
```

<a id="sym-80339"></a>

## UE::MLDeformer::FMLDeformerGeomCacheVizSettingsDetails::AddGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerGeomCacheVizSettingsDetails.h, строка 26 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGeomCacheVizSettingsDetails::AddGroundTruth()
```

[Разбор связанной реализации](symbols-0080.md#sym-79278)

<a id="sym-80340"></a>

## UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 35 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0080.md#sym-79281)

Комментарий исходника

```
ILayoutDetails overrides.
```

<a id="sym-80341"></a>

## UE::MLDeformer::FMLDeformerModelDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 42 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerModelDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-0080.md#sym-79279)

Комментарий исходника

```
Update the class member pointers, which includes the pointer to the model, and its editor model.
@param Objects The array of objects that the detail customization is showing.
```

<a id="sym-80342"></a>

## UE::MLDeformer::FMLDeformerModelDetails::CreateCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 46 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerModelDetails::CreateCategories()
```

[Разбор связанной реализации](symbols-0080.md#sym-79280)

Комментарий исходника

```
Create the categories that we can add properties to. This will update the category member pointers.
```

<a id="sym-80343"></a>

## UE::MLDeformer::FMLDeformerModelDetails::AddBaseMeshErrors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 49 · function

```
void UE::MLDeformer::FMLDeformerModelDetails::AddBaseMeshErrors()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-80344"></a>

## UE::MLDeformer::FMLDeformerModelDetails::AddBoneInputErrors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 52 · function

```
void UE::MLDeformer::FMLDeformerModelDetails::AddBoneInputErrors()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-80345"></a>

## UE::MLDeformer::FMLDeformerModelDetails::AddCurveInputErrors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 55 · function

```
void UE::MLDeformer::FMLDeformerModelDetails::AddCurveInputErrors()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-80346"></a>

## UE::MLDeformer::FMLDeformerModelDetails::AddTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 58 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerModelDetails::AddTrainingInputAnims()
```

[Разбор связанной реализации](symbols-0080.md#sym-79286)

Комментарий исходника

```
Add the property that shows the input animations.
```

<a id="sym-80347"></a>

## UE::MLDeformer::FMLDeformerModelDetails::AddTrainingInputFlags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 61 · function

```
void UE::MLDeformer::FMLDeformerModelDetails::AddTrainingInputFlags()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-80348"></a>

## UE::MLDeformer::FMLDeformerModelDetails::AddTrainingInputErrors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 64 · function

```
void UE::MLDeformer::FMLDeformerModelDetails::AddTrainingInputErrors()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-80349"></a>

## UE::MLDeformer::FMLDeformerModelDetails::AddTrainingSettingsErrors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 67 · function

```
void UE::MLDeformer::FMLDeformerModelDetails::AddTrainingSettingsErrors()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-80350"></a>

## UE::MLDeformer::FMLDeformerModelDetails::FilterAnimSequences

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelDetails.h, строка 71 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerModelDetails::FilterAnimSequences(const FAssetData & AssetData,USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0080.md#sym-79285)

Комментарий исходника

```
The filter that only shows anim sequences that are compatible with the given skeleton.
```

<a id="sym-80351"></a>

## UE::MLDeformer::DECLARE_DELEGATE_RetVal

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 18 · prototype

```
UE::MLDeformer::DECLARE_DELEGATE_RetVal(FMLDeformerEditorModel *,FOnGetEditorModelInstance)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FMLDeformerEditorModel *,FOnGetEditorModelInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-80352"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::~FMLDeformerEditorModelRegistry

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 32 · prototype

```
UE_API UE::MLDeformer::FMLDeformerEditorModelRegistry::~FMLDeformerEditorModelRegistry()
```

[Разбор связанной реализации](symbols-0080.md#sym-79287)

<a id="sym-80353"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::RegisterEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 43 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModelRegistry::RegisterEditorModel(UClass * ModelType,FOnGetEditorModelInstance Delegate,int32 ModelPriority=0)
```

[Разбор связанной реализации](symbols-0080.md#sym-79288)

Комментарий исходника

```
Register a new model. This is needed to make the model appear inside the UI of the editor as selectable model.
Call this method in your editor module's StartupModule call.
@param ModelType The type of the runtime model, for example UNeuralMorphModel::StaticClass().
@param Delegate The function that creates the editor model that's related to this editor model, 
       for example FOnGetEditorModelInstance::CreateStatic(&FNeuralMorphEditorModel::MakeInstance). This MakeInstance function must return the new editor model associated with this model.
@param ModelPriority The priority level of this model. The model with the highest priority is created by default when creating a new ML Deformer Asset.
       If there is a model with the same priority level already, and it happens to be the highest priority model, then this new model will take over as priority model.
```

<a id="sym-80354"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::UnregisterEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 50 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModelRegistry::UnregisterEditorModel(const UClass * ModelType)
```

[Разбор связанной реализации](symbols-0080.md#sym-79289)

Комментарий исходника

```
Unregister the editor model.
Call this method in your editor module's ShutdownModule call.
@param ModelType The model type to unregister, for example UNeuralMorphModel::StaticClass().
```

<a id="sym-80355"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 57 · prototype

```
UE_API FMLDeformerEditorModel * UE::MLDeformer::FMLDeformerEditorModelRegistry::GetEditorModel(UMLDeformerModel * Model)
```

[Разбор связанной реализации](symbols-0080.md#sym-79299)

Комментарий исходника

```
Get the editor model related to a given runtime model. 
@param Model The runtime model to get the editor model object for.
@return A pointer to the editor model object for this specific runtime model instance, or nullptr when not found.
```

<a id="sym-80356"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetNumRegisteredModels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 63 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModelRegistry::GetNumRegisteredModels() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79293)

Комментарий исходника

```
Get the number of registered models.
@return The number of models that have been registered through RegisterEditorModel.
```

<a id="sym-80357"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetNumInstancedModels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 69 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModelRegistry::GetNumInstancedModels() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79294)

Комментарий исходника

```
Get the number of instanced models.
@return The number of instanced models.
```

<a id="sym-80358"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetHighestPriorityModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 76 · prototype

```
UE_API UClass * UE::MLDeformer::FMLDeformerEditorModelRegistry::GetHighestPriorityModel() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79295)

Комментарий исходника

```
Get the highest priority runtime model class.
The model with the highest priority is created by default when creating a new ML Deformer Asset.
@return Returns the model class of the highest priority model, or nullptr when there are none.
```

<a id="sym-80359"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetPriorityForModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 83 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModelRegistry::GetPriorityForModel(UClass * ModelType) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79291)

Комментарий исходника

```
Get the priority level for a given runtime model type.
@param ModelType The runtime model type, for example UNeuralMorphModel::StaticClass().
@return The model priority level, or if it cannot be found it will return MIN_int32.
```

<a id="sym-80360"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetRegisteredModels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 89 · prototype

```
UE_API const TMap<UClass *,FOnGetEditorModelInstance> & UE::MLDeformer::FMLDeformerEditorModelRegistry::GetRegisteredModels() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79296)

Комментарий исходника

```
Get the read-only map of registered models.
@return The map of registered models that have been registered through RegisterEditorModel.
```

<a id="sym-80361"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetModelInstances

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 95 · prototype

```
UE_API const TMap<UMLDeformerModel *,FMLDeformerEditorModel * > & UE::MLDeformer::FMLDeformerEditorModelRegistry::GetModelInstances() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79297)

Комментарий исходника

```
Get the read-only map that maps instanced models with their editor models.
@return The map that provides the editor model for a specific runtime model.
```

<a id="sym-80362"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::GetHighestPriorityModelIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 102 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerEditorModelRegistry::GetHighestPriorityModelIndex() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79292)

Комментарий исходника

```
Get the highest priority model index into the map.
It is the 'index'-th item in the array that you can iterate by doing something like: for (auto& Item : Map).
@return The highest priority model index.
```

<a id="sym-80363"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::UpdateHighestPriorityModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 109 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModelRegistry::UpdateHighestPriorityModel()
```

[Разбор связанной реализации](symbols-0080.md#sym-79290)

Комментарий исходника

```
Update the highest priority model by looking at the priority map.
This updates the value returned by GetHighestPriorityModel().
```

<a id="sym-80364"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::RemoveEditorModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 115 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerEditorModelRegistry::RemoveEditorModelInstance(FMLDeformerEditorModel * EditorModel)
```

[Разбор связанной реализации](symbols-0080.md#sym-79300)

Комментарий исходника

```
Remove a given editor model instance.
@param EditorModel A pointer to the editor model to remove.
```

<a id="sym-80365"></a>

## UE::MLDeformer::FMLDeformerEditorModelRegistry::CreateEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerModelRegistry.h, строка 122 · prototype

```
UE_API FMLDeformerEditorModel * UE::MLDeformer::FMLDeformerEditorModelRegistry::CreateEditorModel(UMLDeformerModel * Model)
```

[Разбор связанной реализации](symbols-0080.md#sym-79298)

Комментарий исходника

```
Create a new editor model for a given runtime model.
@param Model The runtime model object to create an editor model for.
@return A pointer to the newly created editor model.
```

<a id="sym-80366"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelDetails.h, строка 27 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0080.md#sym-79304)

Комментарий исходника

```
ILayoutDetails overrides.
```

<a id="sym-80367"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::CreateCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelDetails.h, строка 31 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelDetails::CreateCategories()
```

[Разбор связанной реализации](symbols-0080.md#sym-79302)

Комментарий исходника

```
FMLDeformerModelDetails overrides.
```

<a id="sym-80368"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelDetails.h, строка 32 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerMorphModelDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-0080.md#sym-79301)

<a id="sym-80369"></a>

## UE::MLDeformer::FMLDeformerMorphModelDetails::ShouldShowShadingError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelDetails.h, строка 48 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerMorphModelDetails::ShouldShowShadingError() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79303)

Комментарий исходника

```
Check whether we should show an error in the UI about possible shading artifacts.
The ML Deformer cannot run properly if all of the following things are true:
- Skin cache is disabled
- Material settings have "Use with morph targets" disabled.
- No deformer graph is being used.

This method checks those points.
If not, we can show a warning in the UI.

@return Returns true if an error should be displayed in the UI about this issue.
```

<a id="sym-80370"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 27 · prototype

```
UE_API FMLDeformerEditorModel * UE::MLDeformer::FMLDeformerMorphModelEditorModel::MakeInstance()
```

[Разбор связанной реализации](symbols-0080.md#sym-79308)

Комментарий исходника

```
We need to implement this static MakeInstance method.
```

<a id="sym-80371"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetReferencerName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 30 · function

```
FString UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMLDeformerMorphModelEditorModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FMLDeformerMorphModelEditorModel")
```

<a id="sym-80372"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CopyBaseSettingsFromModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 34 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CopyBaseSettingsFromModel(const FMLDeformerEditorModel * SourceEditorModel)
```

[Разбор связанной реализации](symbols-0080.md#sym-79309)

Комментарий исходника

```
FMLDeformerEditorModel overrides.
```

<a id="sym-80373"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::Render

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 35 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0080.md#sym-79336)

<a id="sym-80374"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 36 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79312)

<a id="sym-80375"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetHeatMapDeformerGraphPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 37 · prototype

```
UE_API FString UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetHeatMapDeformerGraphPath() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79316)

<a id="sym-80376"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetHeatMapDeformerGraphDualQuatPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 38 · prototype

```
UE_API FString UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetHeatMapDeformerGraphDualQuatPath() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79317)

<a id="sym-80377"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPreTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 39 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPreTraining()
```

[Разбор связанной реализации](symbols-0080.md#sym-79318)

<a id="sym-80378"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPostTraining

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 40 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnPostTraining(ETrainingResult TrainingResult,bool bUsePartiallyTrainedWhenAborted)
```

[Разбор связанной реализации](symbols-0080.md#sym-79319)

<a id="sym-80379"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnMaxNumLODsChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 41 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnMaxNumLODsChanged()
```

[Разбор связанной реализации](symbols-0080.md#sym-79311)

<a id="sym-80380"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnObjectModified

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 42 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0080.md#sym-79344)

<a id="sym-80381"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::IsMorphWeightClampingSupported

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 52 · function

```
bool UE::MLDeformer::FMLDeformerMorphModelEditorModel::IsMorphWeightClampingSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-80382"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMaskForMorphTarget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 58 · prototype

```
UE_API const TArrayView<const float> UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMaskForMorphTarget(int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79323)

Комментарий исходника

```
Get the mask buffer for a given morph target.
@param MorphTargetIndex The morph target index, excluding the first 'means' morph target that we always have, so 0 would mean the actual first real morph target.
```

<a id="sym-80383"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::IsInputMaskingSupported

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 66 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerMorphModelEditorModel::IsInputMaskingSupported() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79310)

Комментарий исходника

```
Check if input masking is supported in this model.
This allows bones and curves to specify a given mask. These masks can be used during training.
On default this is disabled.
@return Returns true if supported, or false otherwise.
```

<a id="sym-80384"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::FillMaskValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 75 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::FillMaskValues(TArrayView<float> ItemMaskBuffer,float Value) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79337)

Комментарий исходника

```
Fill the mask buffer for a given item with a specific value.
An item can be a bone, curve, bone group or curve group.
The number of values written is always Model->GetNumBaseMeshVerts().
@param MaskBuffer The mask buffer to write to. The mask buffer view has Model->GetBaseNumVerts() elements.
@param Value The value to write for all vertices.
```

<a id="sym-80385"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyBoneToMask

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 83 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyBoneToMask(int32 SkeletonBoneIndex,TArrayView<float> MaskBuffer)
```

[Разбор связанной реализации](symbols-0080.md#sym-79340)

Комментарий исходника

```
Add bone influences to the mask.
Every vertex that is linked to the specified bone will write its skinning weight to the mask buffer.
@param SkeletonBoneIndex The bone index inside our reference skeleton.
@param MaskBuffer The mask buffer to write to.
```

<a id="sym-80386"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::RecursiveAddBoneToMaskUpwards

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 94 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::RecursiveAddBoneToMaskUpwards(const FReferenceSkeleton & RefSkel,int32 SkeletonBoneIndex,int32 MaxHierarchyDepth,TArray<int32> & OutBonesAdded,int32 CurHierarchyDepth=0)
```

[Разбор связанной реализации](symbols-0080.md#sym-79342)

Комментарий исходника

```
Recursively add bone masks for this bone and its parents.
The number of parents is controlled by the MaxHierarchyDepth.
@param RefSkel The reference skeleton.
@param SkeletonBoneIndex The bone index of our current bone to add to the mask.
@param MaxHierarchyDepth The maximum hierarchy depth. If this is 1, it means that we visit only up to the parent of the specified bone. If it is 2, we also visit the parent of the parent, etc.
@param OutBoneAdded The list of bones that we already added to the mask. Bones that are in this list will not be added to the mask again.
@param CurHierarchyDepth The current recursive hierarchy depth. This is used to track how deep we are when moving up the hierarchy. A value of 1 means we are currently adding the parent of the initial bone.
```

<a id="sym-80387"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::RecursiveAddBoneToMaskDownwards

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 105 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::RecursiveAddBoneToMaskDownwards(const FReferenceSkeleton & RefSkel,int32 SkeletonBoneIndex,int32 MaxHierarchyDepth,TArray<int32> & OutBonesAdded,int32 CurHierarchyDepth=0)
```

[Разбор связанной реализации](symbols-0080.md#sym-79343)

Комментарий исходника

```
Recursively add bone masks for this bone and its children.
The number of child steps down the hierarchy is controlled by the MaxHierarchyDepth.
@param RefSkel The reference skeleton.
@param SkeletonBoneIndex The bone index of our current bone to add to the mask.
@param MaxHierarchyDepth The maximum hierarchy depth. If this is 1, it means that we visit only down to the children of the specified bone. If it is 2, we also visit the children of the children, etc.
@param OutBoneAdded The list of bones that we already added to the mask. Bones that are in this list will not be added to the mask again.
@param CurHierarchyDepth The current recursive hierarchy depth. This is used to track how deep we are when moving down the hierarchy. A value of 1 means we are currently adding a child node of the initial bone.
```

<a id="sym-80388"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyMaskInfoToBuffer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 113 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyMaskInfoToBuffer(const USkeletalMesh * SkeletalMesh,const FMLDeformerMaskInfo & MaskInfo,TArrayView<float> ItemMaskBuffer)
```

[Разбор связанной реализации](symbols-0080.md#sym-79338)

Комментарий исходника

```
Apply the mask info to the mask buffer of floats.
@param SkeletalMesh The skeletal mesh that the mask relates to.
@param MaskInfo The mask info object to apply to the float mask buffer.
@param ItemMaskBuffer The mask buffer for this item. This should be an array view of size NumBaseMeshVerts.
```

<a id="sym-80389"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyGeneratedMaskToVertexAttributes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 124 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ApplyGeneratedMaskToVertexAttributes(USkeletalMesh * SkeletalMesh,FMLDeformerMaskInfo & MaskInfo,TVertexAttributesRef<float> AttributeRef)
```

[Разбор связанной реализации](symbols-0080.md#sym-79339)

Комментарий исходника

```
Apply a generated mask to a specific vertex attribute.
This copy the generated values one to one to the vertex attribute, but it applies some scaling to the attributes to give better results.
If we don't do this scaling then the values often look too small and the vertex attribute visually looks very light, rather than clearly defining the area.
This will also ensure the mask gets generated, even if the MaskInfo masking mode is set to something non-generated.
@param SkeletalMesh The skeletal mesh that the vertex attribute is on.
@param MaskInfo The mask info object that we generate the mask from.
@param AttributeRef The output vertex attributes to write to.
```

<a id="sym-80390"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMorphModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 127 · prototype

```
UE_API UMLDeformerMorphModel * UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMorphModel() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79314)

Комментарий исходника

```
Helpers.
```

<a id="sym-80391"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMorphModelVizSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 128 · prototype

```
UE_API UMLDeformerMorphModelVizSettings * UE::MLDeformer::FMLDeformerMorphModelEditorModel::GetMorphModelVizSettings() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79315)

<a id="sym-80392"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::TransferMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 131 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::TransferMorphTargets(TArray<UMorphTarget * > MorphTargetsLODZero)
```

[Разбор связанной реализации](symbols-0080.md#sym-79335)

<a id="sym-80393"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::InitEngineMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 140 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::InitEngineMorphTargets(const TArray<FVector3f> & Deltas)
```

[Разбор связанной реализации](symbols-0080.md#sym-79334)

Комментарий исходника

```
Initialize a set of engine morph targets and compress them to GPU friendly buffers.
These morph targets are initialized from a set of deltas. Each morph target needs to have Model->GetNumBaseVerts() number of deltas.
All deltas are concatenated in one big array. So all deltas of all vertices for the second morph target are appended to the deltas for
the first morph target, etc. In other words, the layout is: [morph0_deltas][morph1_deltas][morph2_deltas][...].
@param Deltas The deltas for all morph targets concatenated. So the number of items in this array is a multiple of Model->GetNumBaseVerts().
```

<a id="sym-80394"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ClampMorphTargetNumber

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 146 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ClampMorphTargetNumber()
```

[Разбор связанной реализации](symbols-0080.md#sym-79313)

Комментарий исходника

```
Clamp the current morph target number inside the visualization settings to a valid range.
This won't let the number of the morph target that we are visualizing go above the total number of morph targets.
```

<a id="sym-80395"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::UpdateMorphErrorValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 153 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::UpdateMorphErrorValues(TArrayView<UMorphTarget * > MorphTargets)
```

[Разбор связанной реализации](symbols-0080.md#sym-79321)

Комментарий исходника

```
Update the morph target error values. This assigns an error value for each morph target.
Internally this calls SetMorphTargetsErrorOrder to set the actual order and errors.
@param MorphTargets The morph targets to calculate the errors and order for.
```

<a id="sym-80396"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcMorphTargetNormals

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 170 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcMorphTargetNormals(int32 LOD,const USkeletalMesh * SkelMesh,int32 MorphTargetIndex,const TArrayView<const FVector3f> Deltas,const TArrayView<const FVector3f> BaseVertexPositions,const TArrayView<const FVector3f> BaseNormals,const TArrayView<const int32> ImportedVertexToRenderVertexMapping,const FColorVertexBuffer & ColorBuffer,EMLDeformerMaskChannel MaskChannel,bool bInvertGlobalMaskChannel,const TArray<float> & GlobalMaskWeights,TArray<FVector3f> & OutDeltaNormals)
```

[Разбор связанной реализации](symbols-0080.md#sym-79326)

Комментарий исходника

```
Calculate the delta normals for a given morph target.
@param LOD The LOD level.
@param SkelMesh The skeletal mesh to get the mesh data from.
@param MorphTargetIndex The morph target to calculate the normals for.
@param Deltas The per vertex deltas. The number of elements in this array is NumMorphTargets * NumImportedVertices.
@param BaseVertexPositions The positions of the base/neutral mesh, basically the unskinned vertices.
@param BaseNormals The normals of the neutral base mesh.
@param ImportedVertexToRenderVertexMapping The array of size 'NumImportedVerts' (NumBaseMeshVerts) that maps to a render vertex.
@param ColorBuffer The color buffer to use when calculating the global mask.
@param MaskChannel The global mask channel, for example which color channel to use from the color buffer.
@param bInvertGlobalMask Set to true when you want the global mask to be inverted.
@param GlobalMaskWeights The array of weights, one for each render vertex.
@param OutDeltaNormals The array that we will write the generated normals to. This will automatically be resized by this method.
```

<a id="sym-80397"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::DebugDrawMorphTarget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 194 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::DebugDrawMorphTarget(FPrimitiveDrawInterface * PDI,const TArray<FVector3f> & MorphDeltas,float DeltaThreshold,int32 MorphTargetIndex,const FVector & DrawOffset)
```

[Разбор связанной реализации](symbols-0080.md#sym-79333)

Комментарий исходника

```
Debug draw specific morph targets using lines and points.
This can show the user what deltas are included in which morph target.
@param PDI A pointer to the draw interface.
@param MorphDeltas A buffer of deltas for ALL morph targets. The size of the buffer must be a multiple of Model->GetBaseNumVerts().
       So the layout of this buffer is [Morph0_Deltas][Morph1_Deltas][Morph2_Deltas] etc.
@param DeltaThreshold Deltas with a length  larger or equal to the given threshold value will be colored differently than the ones smaller than this threshold.
@param MorphTargetIndex The morph target number to visualize.
@param DrawOffset An offset to perform the debug draw at.
```

<a id="sym-80398"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ZeroDeltasByLengthThreshold

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 197 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::ZeroDeltasByLengthThreshold(TArray<FVector3f> & Deltas,float Threshold)
```

[Разбор связанной реализации](symbols-0080.md#sym-79324)

Комментарий исходника

```
Zero all deltas with a length equal to, or smaller than the threshold value.
```

<a id="sym-80399"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CreateMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 213 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CreateMorphTargets(TArray<UMorphTarget * > & OutMorphTargets,const TArray<FVector3f> & Deltas,const FString & NamePrefix=TEXT ("MorphTarget_"),int32 LOD=0,float DeltaThreshold=0.01f,bool bIncludeNormals=false,const EMLDeformerMaskChannel MaskChannel=EMLDeformerMaskChannel::Disabled,bool bInvertMaskChannel=false)
```

[Разбор связанной реализации](symbols-0080.md#sym-79329)

Комментарий исходника

```
Generate engine morph targets from a set of deltas.
@param OutMorphTargets The output array with generated morph targets. This array will be reset, and then filled with generated morph targets.
@param Deltas The per vertex deltas for all morph targets, as one big buffer. Each morph target has 'GetNumBaseMeshVerts()' number of deltas.
@param NamePrefix The morph target name prefix. If set to "MorphTarget_" the names will be "MorphTarget_000", "MorphTarget_001", "MorphTarget_002", etc.
@param LOD The LOD index to generate the morphs for.
@param DeltaThreshold Only include deltas with a length larger than this threshold in the morph targets.
@param bIncludeNormals Include normals inside the morph targets? This can be an alternative to recalculating normals at the end, although setting this to true and not 
       recomputing normals can lead to lower quality results, in trade for faster performance.
@param MaskChannel The weight mask mode, which specifies what channel to get the weight data from. Such channel allows the user to define what areas the deformer should for example not be active in.
@param bInvertMaskChannel Specifies whether the weight mask should be inverted or not.
@param MaskBuffer An optional mask buffer that contains 'Model->GetNumBaseMeshVerts() * (MorphModel->GetNumMorphTargets() - 1)' number of floats. Deltas will be multiplied by this value. 
       When the mask buffer is an empty array, it will be ignored.
```

<a id="sym-80400"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CompressMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 230 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CompressMorphTargets(FMorphTargetVertexInfoBuffers & OutMorphBuffers,const TArray<UMorphTarget * > & MorphTargets,int32 LOD=0,float MorphErrorTolerance=0.01f)
```

[Разбор связанной реализации](symbols-0080.md#sym-79332)

Комментарий исходника

```
Compress morph targets into GPU based morph buffers.
@param OutMorphBuffers The output compressed GPU based morph buffers. If this buffer is already initialized it will be released first.
@param MorphTargets The morph targets to compress into GPU friendly buffers.
@param LOD The LOD index to generate the morphs for.
@param MorphErrorTolerance The error tolerance for the delta compression, in cm. Higher values compress better but can result in artifacts.
```

<a id="sym-80401"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcVertexNormals

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 240 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcVertexNormals(TArrayView<const FVector3f> VertexPositions,TArrayView<const uint32> IndexArray,TArrayView<const int32> VertexMap,TArray<FVector3f> & OutNormals) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79325)

Комментарий исходника

```
Calculate the normals for each vertex, given the triangle data and positions.
It computes this by summing up the face normals for each vertex using that face, and normalizing them at the end.
@param VertexPositions The buffer with vertex positions. This is the size of the number of imported vertices.
@param IndexArray The index buffer, which contains NumTriangles * 3 number of integers.
@param VertexMap For each render vertex, an imported vertex number. For example, for a cube these indices go from 0..7.
@param OutNormals The array that will contain the normals. This will automatically be resized internally by this method.
```

<a id="sym-80402"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::ProcessVertexDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 254 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerMorphModelEditorModel::ProcessVertexDelta(FVector3f & OutScaledDelta,FVector3f & OutScaledDeltaNormal,const FVector3f RawDelta,const FVector3f RawDeltaNormal,float DeltaThreshold,float MorphMaskWeight,float GlobalMaskWeight) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79327)

Комментарий исходника

```
Process and filter a vertex delta position and normal and apply scaling to it.
The scaling of these deltas is based on a given morph mask weight, a global mask weight, and a delta zero threshold, which filters out small deltas entirely.
@param OutScaledDelta The scaled version of the delta position.
@param OutScaledDeltaNormal The scaled version of the delta normal.
@param RawDelta The unscaled raw delta position.
@param RawDeltaNormal The unscaled raw delta normal.
@param DeltaThreshold Any scaled vertex delta position vector with a length smaller or equal to this value, will cause this method to return false. This basically can be used to filter out small deltas.
@param MorphMaskWeight The weight value of the morph target mask for this vertex. This can be values larger than 1 as well, but always larger or equal to 0.
@param GlobalMaskWeight The global weight value for this vertex. This global mask / weight is used to disable the deformer in specific regions on the mesh, for example where the head or neck connects with the body.
@return Returns true if this vertex should be included in the morph target, or false if it has been filtered out based on the provided delta threshold.
```

<a id="sym-80403"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcGlobalMaskWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 264 · prototype

```
UE_API TArray<float> UE::MLDeformer::FMLDeformerMorphModelEditorModel::CalcGlobalMaskWeights(const TArray<int32> & VertexMap,const FColorVertexBuffer & ColorBuffer,EMLDeformerMaskChannel MaskChannel,bool bInvertMaskChannel) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79328)

Комментарий исходника

```
Calculate the global mask weight for a specific render vertex, using a color buffer and specified mask channel settings.
@param VertexMap The render vertex to import vertex map.
@param ColorBuffer The color buffer which we can grab color values from, which are used to calculate the mask weight.
@param MaskChannel The channel to grab the weight value from. This specifieds whether the mask is enabled and if so, from what channel (r, g, b, a) we grab the weight value.
@param bInvertMaskChannel Set to true when we should invert the weight value.
@return An array with a weight per render vertex. A value of 1.0 is returned when the mask channel is set to disable the mask. The return value is always between 0 and 1.
```

<a id="sym-80404"></a>

## UE::MLDeformer::FMLDeformerMorphModelEditorModel::SetNeedsRebuildMaskBuffer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelEditorModel.h, строка 269 · function

```
void UE::MLDeformer::FMLDeformerMorphModelEditorModel::SetNeedsRebuildMaskBuffer()
```

Выполняет присваивание bNeedsRebuildMaskInfo из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 269–269

```
269 Записывает в bNeedsRebuildMaskInfo значение true
```

<a id="sym-80405"></a>

## UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelVizSettingsDetails.h, строка 23 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-0080.md#sym-79345)

Комментарий исходника

```
FMLDeformerVizSettingsDetails overrides.
```

<a id="sym-80406"></a>

## UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::AddAdditionalSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelVizSettingsDetails.h, строка 24 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::AddAdditionalSettings()
```

[Разбор связанной реализации](symbols-0080.md#sym-79348)

<a id="sym-80407"></a>

## UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::IsMorphTargetsEnabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerMorphModelVizSettingsDetails.h, строка 29 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerMorphModelVizSettingsDetails::IsMorphTargetsEnabled() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79346)

Комментарий исходника

```
Is the morph target visualization option/checkbox enabled?
```

<a id="sym-80408"></a>

## UMLDeformerPaintMode::UMLDeformerPaintMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintMode.h, строка 27 · prototype

```
UE_API UMLDeformerPaintMode::UMLDeformerPaintMode()
```

[Разбор связанной реализации](symbols-0080.md#sym-79362)

<a id="sym-80409"></a>

## UMLDeformerPaintMode::Enter

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintMode.h, строка 30 · prototype

```
UE_API void UMLDeformerPaintMode::Enter()
```

[Разбор связанной реализации](symbols-0080.md#sym-79363)

Комментарий исходника

```
UEdMode overrides
```

<a id="sym-80410"></a>

## UMLDeformerPaintMode::CreateToolkit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintMode.h, строка 31 · prototype

```
UE_API void UMLDeformerPaintMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0080.md#sym-79364)

<a id="sym-80411"></a>

## UMLDeformerPaintMode::UsesTransformWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintMode.h, строка 32 · function

```
bool UMLDeformerPaintMode::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-80412"></a>

## UMLDeformerPaintMode::UsesPropertyWidgets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintMode.h, строка 33 · function

```
bool UMLDeformerPaintMode::UsesPropertyWidgets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-80413"></a>

## UMLDeformerPaintMode::UsesToolkits

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintMode.h, строка 34 · function

```
bool UMLDeformerPaintMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-80414"></a>

## UMLDeformerPaintMode::RequiresLegacyViewportInteractions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintMode.h, строка 35 · function

```
bool UMLDeformerPaintMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-80415"></a>

## UMLDeformerPaintMode::SetMLDeformerEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintMode.h, строка 38 · prototype

```
UE_API void UMLDeformerPaintMode::SetMLDeformerEditor(UE::MLDeformer::FMLDeformerEditorToolkit * Editor)
```

[Разбор связанной реализации](symbols-0080.md#sym-79367)

<a id="sym-80416"></a>

## UMLDeformerPaintMode::UpdatePose

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintMode.h, строка 39 · prototype

```
UE_API void UMLDeformerPaintMode::UpdatePose(USkeletalMeshComponent * SkeletalMeshComponent,bool bFullUpdate=true)
```

[Разбор связанной реализации](symbols-0080.md#sym-79365)

<a id="sym-80417"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::~FMLDeformerPaintModeToolkit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 23 · prototype

```
UE_API UE::MLDeformer::FMLDeformerPaintModeToolkit::~FMLDeformerPaintModeToolkit()
```

[Разбор связанной реализации](symbols-0080.md#sym-79368)

<a id="sym-80418"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 26 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::Init(const TSharedPtr<IToolkitHost> & InToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0080.md#sym-79369)

Комментарий исходника

```
IToolkit overrides
```

<a id="sym-80419"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetToolkitFName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 27 · prototype

```
UE_API FName UE::MLDeformer::FMLDeformerPaintModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79370)

<a id="sym-80420"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetBaseToolkitName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 28 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerPaintModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79371)

<a id="sym-80421"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetInlineContent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 29 · function

```
TSharedPtr<SWidget> UE::MLDeformer::FMLDeformerPaintModeToolkit::GetInlineContent() const
```

AST · строки 29–29

```
29 Возвращает ToolkitWidget
```

<a id="sym-80422"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::OnToolStarted

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 32 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0080.md#sym-79372)

Комментарий исходника

```
FModeToolkit overrides
```

<a id="sym-80423"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::OnToolEnded

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 33 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0080.md#sym-79373)

<a id="sym-80424"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetActiveToolDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 34 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerPaintModeToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79374)

<a id="sym-80425"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetActiveToolMessage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 35 · prototype

```
UE_API FText UE::MLDeformer::FMLDeformerPaintModeToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79375)

<a id="sym-80426"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::SetMLDeformerEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 37 · function

```
void UE::MLDeformer::FMLDeformerPaintModeToolkit::SetMLDeformerEditor(FMLDeformerEditorToolkit * Editor)
```

Выполняет присваивание MLDeformerEditor из Editor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в MLDeformerEditor значение Editor
```

<a id="sym-80427"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::GetMLDeformerEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 38 · function

```
UE::MLDeformer::FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerPaintModeToolkit::GetMLDeformerEditor() const
```

AST · строки 38–38

```
38 Возвращает MLDeformerEditor
```

<a id="sym-80428"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::PostNotification

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 41 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::PostNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0080.md#sym-79389)

<a id="sym-80429"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::ClearNotification

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 42 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::ClearNotification()
```

[Разбор связанной реализации](symbols-0080.md#sym-79390)

<a id="sym-80430"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::PostWarning

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 44 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::PostWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0080.md#sym-79391)

<a id="sym-80431"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::ClearWarning

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 45 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::ClearWarning()
```

[Разбор связанной реализации](symbols-0080.md#sym-79392)

<a id="sym-80432"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::UpdateActiveToolProperties

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 47 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::UpdateActiveToolProperties(UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0080.md#sym-79393)

<a id="sym-80433"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::RegisterPalettes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 49 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::RegisterPalettes()
```

[Разбор связанной реализации](symbols-0080.md#sym-79376)

<a id="sym-80434"></a>

## UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerPaintModeToolkit.h, строка 52 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPaintModeToolkit::MakeToolAcceptCancelWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79378)

<a id="sym-80435"></a>

## UE::MLDeformer::FMLDeformerSampler::~FMLDeformerSampler

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 42 · prototype

```
UE_API UE::MLDeformer::FMLDeformerSampler::~FMLDeformerSampler()
```

[Разбор связанной реализации](symbols-0080.md#sym-79394)

<a id="sym-80436"></a>

## UE::MLDeformer::FMLDeformerSampler::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 45 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::Init(FMLDeformerEditorModel * Model,int32 AnimIndex)
```

[Разбор связанной реализации](symbols-0080.md#sym-79395)

Комментарий исходника

```
Call Init whenever assets or other relevant settings change.
```

<a id="sym-80437"></a>

## UE::MLDeformer::FMLDeformerSampler::Sample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 48 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::Sample(int32 AnimFrameIndex)
```

[Разбор связанной реализации](symbols-0080.md#sym-79400)

Комментарий исходника

```
Call this every time the frame changes. This will update all buffer contents.
```

<a id="sym-80438"></a>

## UE::MLDeformer::FMLDeformerSampler::GetTimeAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 51 · function

```
float UE::MLDeformer::FMLDeformerSampler::GetTimeAtFrame(int32 InAnimFrameIndex) const
```

AST · строки 51–51

```
51 Возвращает 0.0f
```

<a id="sym-80439"></a>

## UE::MLDeformer::FMLDeformerSampler::GetSkinnedVertexPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 54 · function

```
const TArray<FVector3f> & UE::MLDeformer::FMLDeformerSampler::GetSkinnedVertexPositions() const
```

Границы Ctags · строки 54–54

```
54 Возвращает SkinnedVertexPositions
```

<a id="sym-80440"></a>

## UE::MLDeformer::FMLDeformerSampler::GetUnskinnedVertexPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 57 · function

```
const TArray<FVector3f> & UE::MLDeformer::FMLDeformerSampler::GetUnskinnedVertexPositions() const
```

Границы Ctags · строки 57–57

```
57 Возвращает UnskinnedVertexPositions
```

<a id="sym-80441"></a>

## UE::MLDeformer::FMLDeformerSampler::GetVertexDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 60 · function

```
const TArray<float> & UE::MLDeformer::FMLDeformerSampler::GetVertexDeltas() const
```

Границы Ctags · строки 60–60

```
60 Возвращает VertexDeltas
```

<a id="sym-80442"></a>

## UE::MLDeformer::FMLDeformerSampler::GetBoneRotations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 68 · function

```
const TArray<float> & UE::MLDeformer::FMLDeformerSampler::GetBoneRotations() const
```

Границы Ctags · строки 68–68

```
68 Возвращает BoneRotations
```

<a id="sym-80443"></a>

## UE::MLDeformer::FMLDeformerSampler::GetCurveValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 71 · function

```
const TArray<float> & UE::MLDeformer::FMLDeformerSampler::GetCurveValues() const
```

Границы Ctags · строки 71–71

```
71 Возвращает CurveValues
```

<a id="sym-80444"></a>

## UE::MLDeformer::FMLDeformerSampler::GetNumImportedVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 74 · function

```
int32 UE::MLDeformer::FMLDeformerSampler::GetNumImportedVertices() const
```

AST · строки 74–74

```
74 Возвращает NumImportedVertices
```

<a id="sym-80445"></a>

## UE::MLDeformer::FMLDeformerSampler::GetVertexDeltaSpace

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 77 · function

```
EVertexDeltaSpace UE::MLDeformer::FMLDeformerSampler::GetVertexDeltaSpace() const
```

AST · строки 77–77

```
77 Возвращает VertexDeltaSpace
```

<a id="sym-80446"></a>

## UE::MLDeformer::FMLDeformerSampler::SetVertexDeltaSpace

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 80 · function

```
void UE::MLDeformer::FMLDeformerSampler::SetVertexDeltaSpace(EVertexDeltaSpace DeltaSpace)
```

Выполняет присваивание VertexDeltaSpace из DeltaSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в VertexDeltaSpace значение DeltaSpace
```

<a id="sym-80447"></a>

## UE::MLDeformer::FMLDeformerSampler::GetSkinningMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 83 · function

```
EMLDeformerSkinningMode UE::MLDeformer::FMLDeformerSampler::GetSkinningMode() const
```

AST · строки 83–83

```
83 Возвращает SkinningMode
```

<a id="sym-80448"></a>

## UE::MLDeformer::FMLDeformerSampler::SetSkinningMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 86 · function

```
void UE::MLDeformer::FMLDeformerSampler::SetSkinningMode(const EMLDeformerSkinningMode Mode)
```

Выполняет присваивание SkinningMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в SkinningMode значение Mode
```

<a id="sym-80449"></a>

## UE::MLDeformer::FMLDeformerSampler::IsInitialized

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 89 · function

```
bool UE::MLDeformer::FMLDeformerSampler::IsInitialized() const
```

AST · строки 89–89

```
89 Возвращает SkelMeshActor.Get() != nullptr
```

<a id="sym-80450"></a>

## UE::MLDeformer::FMLDeformerSampler::GetNumBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 92 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerSampler::GetNumBones() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79410)

Комментарий исходника

```
Get the number of bones.
```

<a id="sym-80451"></a>

## UE::MLDeformer::FMLDeformerSampler::CalcMemUsagePerFrameInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 95 · prototype

```
UE_API SIZE_T UE::MLDeformer::FMLDeformerSampler::CalcMemUsagePerFrameInBytes() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79413)

Комментарий исходника

```
Calculate the memory usage of the sampler.
```

<a id="sym-80452"></a>

## UE::MLDeformer::FMLDeformerSampler::GetSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 96 · function

```
UDebugSkelMeshComponent * UE::MLDeformer::FMLDeformerSampler::GetSkeletalMeshComponent()
```

AST · строки 96–96

```
96 Возвращает SkeletalMeshComponent
```

<a id="sym-80453"></a>

## UE::MLDeformer::FMLDeformerSampler::SetNumFloatsPerCurve

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 102 · function

```
void UE::MLDeformer::FMLDeformerSampler::SetNumFloatsPerCurve(int32 NumFloats)
```

AST · строки 102–102

```
102 Вызывает check(NumFloats > 0)
102 Записывает в NumFloatsPerCurve значение NumFloats
```

<a id="sym-80454"></a>

## UE::MLDeformer::FMLDeformerSampler::GetNumFloatsPerCurve

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 105 · function

```
int32 UE::MLDeformer::FMLDeformerSampler::GetNumFloatsPerCurve() const
```

AST · строки 105–105

```
105 Возвращает NumFloatsPerCurve
```

<a id="sym-80455"></a>

## UE::MLDeformer::FMLDeformerSampler::ExtractSkinnedPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 108 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::ExtractSkinnedPositions(int32 LODIndex,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-0080.md#sym-79408)

Комментарий исходника

```
Get the skinned positions for a given LOD level.
```

<a id="sym-80456"></a>

## UE::MLDeformer::FMLDeformerSampler::CreateActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 112 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::CreateActors()
```

[Разбор связанной реализации](symbols-0080.md#sym-79411)

Комментарий исходника

```
Create the actors used for sampling. This creates two actors, one for the base skeletal mesh and one for the target mesh.
```

<a id="sym-80457"></a>

## UE::MLDeformer::FMLDeformerSampler::ExtractSkinnedPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 115 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::ExtractSkinnedPositions(int32 LODIndex,TArray<FMatrix44f> & InBoneMatrices,TArray<FVector3f> & TempPositions,TArray<FVector3f> & OutPositions) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79409)

Комментарий исходника

```
Extract the skinned vertex positions, of the skeletal mesh.
```

<a id="sym-80458"></a>

## UE::MLDeformer::FMLDeformerSampler::ExtractUnskinnedPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 118 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::ExtractUnskinnedPositions(int32 LODIndex,TArray<FVector3f> & OutPositions) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79407)

Комментарий исходника

```
Extract the unskinned vertex positions, of the skeletal mesh.
```

<a id="sym-80459"></a>

## UE::MLDeformer::FMLDeformerSampler::CalcInverseSkinningTransform

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 121 · prototype

```
UE_API FMatrix44f UE::MLDeformer::FMLDeformerSampler::CalcInverseSkinningTransform(int32 VertexIndex,const FSkeletalMeshLODRenderData & SkelMeshLODData,const FSkinWeightVertexBuffer & SkinWeightBuffer) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79401)

Комментарий исходника

```
Calculate the inverse skinning transform, which is used to convert from post-skinning to pre-skinning space.
```

<a id="sym-80460"></a>

## UE::MLDeformer::FMLDeformerSampler::CalcDualQuaternionDelta

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 124 · prototype

```
UE_API FVector3f UE::MLDeformer::FMLDeformerSampler::CalcDualQuaternionDelta(int32 VertexIndex,const FVector3f & WorldDelta,const FSkeletalMeshLODRenderData & SkelMeshLODData,const FSkinWeightVertexBuffer & SkinWeightBuffer) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79406)

Комментарий исходника

```
Calculate the delta using dual quaternions, taking a world space delta vector as input.
```

<a id="sym-80461"></a>

## UE::MLDeformer::FMLDeformerSampler::CreateNewActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 127 · prototype

```
UE_API AActor * UE::MLDeformer::FMLDeformerSampler::CreateNewActor(UWorld * InWorld,const FName & Name) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79412)

Комментарий исходника

```
Create a new actor with a specific name, in a specified world.
```

<a id="sym-80462"></a>

## UE::MLDeformer::FMLDeformerSampler::UpdateSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 130 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::UpdateSkeletalMeshComponent()
```

[Разбор связанной реализации](symbols-0080.md#sym-79396)

Комментарий исходника

```
Update the skeletal mesh component's play position, and refresh its bone transforms internally.
```

<a id="sym-80463"></a>

## UE::MLDeformer::FMLDeformerSampler::UpdateSkinnedPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 133 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::UpdateSkinnedPositions()
```

[Разбор связанной реализации](symbols-0080.md#sym-79397)

Комментарий исходника

```
Update the skinned vertex positions.
```

<a id="sym-80464"></a>

## UE::MLDeformer::FMLDeformerSampler::UpdateBoneRotations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 136 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::UpdateBoneRotations()
```

[Разбор связанной реализации](symbols-0080.md#sym-79398)

Комментарий исходника

```
Update the bone rotation buffers.
```

<a id="sym-80465"></a>

## UE::MLDeformer::FMLDeformerSampler::UpdateCurveValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerSampler.h, строка 139 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerSampler::UpdateCurveValues()
```

[Разбор связанной реализации](symbols-0080.md#sym-79399)

Комментарий исходника

```
Update the curve value buffers.
```

<a id="sym-80466"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 22 · prototype

```
UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-80467"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 23 · prototype

```
UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor(const FMLDeformerScopedEditor &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-80468"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 24 · prototype

```
UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor(FMLDeformerScopedEditor &&)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-80469"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 25 · prototype

```
UE_API UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor(FMLDeformerEditorToolkit * InEditor)
```

[Разбор связанной реализации](symbols-0080.md#sym-79414)

<a id="sym-80470"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 26 · prototype

```
UE_API UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor(UMLDeformerAsset * Asset)
```

[Разбор связанной реализации](symbols-0080.md#sym-79415)

<a id="sym-80471"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 27 · prototype

```
UE_API UE::MLDeformer::FMLDeformerScopedEditor::FMLDeformerScopedEditor(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0080.md#sym-79416)

<a id="sym-80472"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::~FMLDeformerScopedEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 28 · prototype

```
UE_API UE::MLDeformer::FMLDeformerScopedEditor::~FMLDeformerScopedEditor()
```

[Разбор связанной реализации](symbols-0080.md#sym-79417)

<a id="sym-80473"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 29 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerScopedEditor::IsValid() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79420)

<a id="sym-80474"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::SetCloseEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 30 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerScopedEditor::SetCloseEditor(bool bCloseOnDestroy)
```

[Разбор связанной реализации](symbols-0080.md#sym-79419)

<a id="sym-80475"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::Get

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 31 · prototype

```
UE_API FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerScopedEditor::Get() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79418)

<a id="sym-80476"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::operator =

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 32 · prototype

```
FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerScopedEditor::operator =(const FMLDeformerScopedEditor &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-80477"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::operator =

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 33 · prototype

```
FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerScopedEditor::operator =(const FMLDeformerScopedEditor &&)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-80478"></a>

## UE::MLDeformer::FMLDeformerScopedEditor::operator ->

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 34 · prototype

```
UE_API FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerScopedEditor::operator ->() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79421)

<a id="sym-80479"></a>

## UE::MLDeformer::FMLDeformerTestHelpers::OpenAssetEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 51 · prototype

```
UE_API FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerTestHelpers::OpenAssetEditor(UMLDeformerAsset * Asset)
```

[Разбор связанной реализации](symbols-0080.md#sym-79422)

Комментарий исходника

```
Open the asset editor for a given ML Deformer asset.
This will log an error when something doesn't succeed.
@param Asset A pointer to the asset to open an editor for.
@return A pointer to the editor toolkit, or nullptr when it didn't succeed.
```

<a id="sym-80480"></a>

## UE::MLDeformer::FMLDeformerTestHelpers::OpenAssetEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 60 · prototype

```
UE_API FMLDeformerEditorToolkit * UE::MLDeformer::FMLDeformerTestHelpers::OpenAssetEditor(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0080.md#sym-79423)

Комментарий исходника

```
Open the asset editor for a given ML Deformer asset, by its package name.
This will log an error when something doesn't succeed.
Examples of failure cases are when the package cannot be loaded, or if it doesn't contain a valid ML Deformer asset.
@param Asset The package name, for example something like: "/MLDeformerFramework/Tests/MLD_Rampage.MLD_Rampage".
@return A pointer to the editor toolkit, or nullptr when it didn't succeed.
```

<a id="sym-80481"></a>

## UE::MLDeformer::FMLDeformerTestHelpers::PostModelPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTestHelpers.h, строка 68 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerTestHelpers::PostModelPropertyChanged(UMLDeformerModel * Model,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0080.md#sym-79424)

Комментарий исходника

```
Post an edit change event for a given property in the Model class.
@param Model The model that the property has been changed in.
@param PropertyName The name of the property (the class member name).
@return Returns true if successfully emitted the PostEditChangeProperty call, or false if the property cannot be found.
```

<a id="sym-80482"></a>

## UE::MLDeformer::NewDerivedObject

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 21 · function

```
T * UE::MLDeformer::NewDerivedObject()
```

AST · строки 21–30

```
23 Объявляет — TArray<UClass*> Classes;
24 Вызывает GetDerivedClasses(T::StaticClass(), Classes)
25 Если (Classes.IsEmpty())
27   Возвращает nullptr
29 Возвращает NewObject<T>(GetTransientPackage(), Classes.Last())
```

<a id="sym-80483"></a>

## UMLDeformerTrainingModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 72 · prototype

```
UE_API void UMLDeformerTrainingModel::Init(UE::MLDeformer::FMLDeformerEditorModel * InEditorModel)
```

[Разбор связанной реализации](symbols-0080.md#sym-79432)

Комментарий исходника

```
Initialize the training model.
This is automatically called by the editor.
@param InEditorModel The pointer to the editor model that this is a training model for.
```

<a id="sym-80484"></a>

## UMLDeformerTrainingModel::GetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 76 · prototype

```
UE_API UMLDeformerModel * UMLDeformerTrainingModel::GetModel() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79431)

Комментарий исходника

```
Get the runtime ML Deformer model object.
```

<a id="sym-80485"></a>

## UMLDeformerTrainingModel::GetNumberSampleTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 80 · prototype

```
UE_API int32 UMLDeformerTrainingModel::GetNumberSampleTransforms() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79435)

Комментарий исходника

```
Get the number of input transforms. This is the number of bones.
```

<a id="sym-80486"></a>

## UMLDeformerTrainingModel::GetNumberSampleCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 84 · prototype

```
UE_API int32 UMLDeformerTrainingModel::GetNumberSampleCurves() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79436)

Комментарий исходника

```
Get number of input curves.
```

<a id="sym-80487"></a>

## UMLDeformerTrainingModel::GetNumberSampleDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 88 · prototype

```
UE_API int32 UMLDeformerTrainingModel::GetNumberSampleDeltas() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79439)

Комментарий исходника

```
Get the number of vertex deltas.
```

<a id="sym-80488"></a>

## UMLDeformerTrainingModel::NumSamples

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 92 · prototype

```
UE_API int32 UMLDeformerTrainingModel::NumSamples() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79437)

Комментарий исходника

```
Get the number of samples in this data set. This is the number of sample frames we want to train on.
```

<a id="sym-80489"></a>

## UMLDeformerTrainingModel::ResetSampling

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 96 · prototype

```
UE_API void UMLDeformerTrainingModel::ResetSampling()
```

[Разбор связанной реализации](symbols-0080.md#sym-79438)

Комментарий исходника

```
This will make the sampling start again from the beginning. This can be used if you have to iterate multiple times over the data set.
```

<a id="sym-80490"></a>

## UMLDeformerTrainingModel::SetCurrentSampleIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 106 · prototype

```
UE_API bool UMLDeformerTrainingModel::SetCurrentSampleIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0080.md#sym-79444)

Комментарий исходника

```
Set the current sample frame. This will internally call the SampleFrame method, which will update the deltas, curve values and bone rotations. 
You call this before getting the input bone/curve and vertex delta values.
@param Index The training data frame/sample number.
@return Returns true when successful, or false when the specified sample index is out of range.
```

<a id="sym-80491"></a>

## UMLDeformerTrainingModel::NextSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 113 · prototype

```
UE_API bool UMLDeformerTrainingModel::NextSample()
```

[Разбор связанной реализации](symbols-0080.md#sym-79447)

Комментарий исходника

```
Take the next sample. This will update the deltas, curve values and bone rotation arrays with values sampled at the next frame.
This will return false when there is something wrong or we sampled more times than NumSamples() returns.
```

<a id="sym-80492"></a>

## UMLDeformerTrainingModel::GetNeedsResampling

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 121 · prototype

```
UE_API bool UMLDeformerTrainingModel::GetNeedsResampling() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79445)

Комментарий исходника

```
Check whether we need to resample the inputs and outputs, or if we can use a cached version. 
This will return true if any inputs changed, that indicate that we should regenerate any cached data.
@return Returns true when we need to regenerate any cached data, otherwise false is returned.
```

<a id="sym-80493"></a>

## UMLDeformerTrainingModel::SetNeedsResampling

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 125 · prototype

```
UE_API void UMLDeformerTrainingModel::SetNeedsResampling(bool bNeedsResampling)
```

[Разбор связанной реализации](symbols-0080.md#sym-79446)

Комментарий исходника

```
Specify whether we need to resample any cached data or not, because our input assets, or any other relevant settings changed that would invalidate the cached data.
```

<a id="sym-80494"></a>

## UMLDeformerTrainingModel::SetNumFloatsPerCurve

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 129 · prototype

```
UE_API void UMLDeformerTrainingModel::SetNumFloatsPerCurve(int32 NumFloatsPerCurve)
```

[Разбор связанной реализации](symbols-0080.md#sym-79440)

Комментарий исходника

```
Set the number of floats per curve. On default this is one.
```

<a id="sym-80495"></a>

## UMLDeformerTrainingModel::GetTrainingInputAnimMasks

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 133 · prototype

```
UE_API TArray<FName> UMLDeformerTrainingModel::GetTrainingInputAnimMasks() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79441)

Комментарий исходника

```
Get the names of all valid training animation masks. They are valid when they are used, the anim is enabled, and the attribute exists on the skeletal mesh.
```

<a id="sym-80496"></a>

## UMLDeformerTrainingModel::GetTrainingInputAnimMaskData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 137 · prototype

```
UE_API TArray<float> UMLDeformerTrainingModel::GetTrainingInputAnimMaskData(FName MaskName) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79442)

Комментарий исходника

```
Get the per vertex data for a given mask name. The mask name must be one that is present in the array returned by GetTrainingInputAnimMasks.
```

<a id="sym-80497"></a>

## UMLDeformerTrainingModel::GetMaskIndexPerSampleArray

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 143 · function

```
TArray<int32> UMLDeformerTrainingModel::GetMaskIndexPerSampleArray() const
```

AST · строки 143–143

```
143 Возвращает MaskIndexPerSample
```

<a id="sym-80498"></a>

## UMLDeformerTrainingModel::SetDeviceList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 147 · prototype

```
UE_API void UMLDeformerTrainingModel::SetDeviceList(const TArray<FString> & DeviceNames,int32 PreferredDeviceIndex)
```

[Разбор связанной реализации](symbols-0080.md#sym-79449)

Комментарий исходника

```
Set the list of possible training devices.
```

<a id="sym-80499"></a>

## UMLDeformerTrainingModel::UpdateAvailableDevices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 150 · prototype

```
UE_API void UMLDeformerTrainingModel::UpdateAvailableDevices() const
```

Явное объявление · строки 150–150

```
150 Объявляет событие UMLDeformerTrainingModel::UpdateAvailableDevices для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-80500"></a>

## UMLDeformerTrainingModel::SampleNextFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 154 · prototype

```
UE_API bool UMLDeformerTrainingModel::SampleNextFrame()
```

[Разбор связанной реализации](symbols-0080.md#sym-79448)

Комментарий исходника

```
Sample the next frame in the sequence of samples.
```

<a id="sym-80501"></a>

## UMLDeformerTrainingModel::SetEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 157 · prototype

```
UE_API void UMLDeformerTrainingModel::SetEditorModel(UE::MLDeformer::FMLDeformerEditorModel * InModel)
```

[Разбор связанной реализации](symbols-0080.md#sym-79433)

Комментарий исходника

```
Change the pointer to the editor model.
```

<a id="sym-80502"></a>

## UMLDeformerTrainingModel::GetEditorModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 160 · prototype

```
UE_API UE::MLDeformer::FMLDeformerEditorModel * UMLDeformerTrainingModel::GetEditorModel() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79434)

Комментарий исходника

```
Get a pointer to the editor model.
```

<a id="sym-80503"></a>

## UMLDeformerTrainingModel::FindNextAnimToSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 169 · function

```
bool UMLDeformerTrainingModel::FindNextAnimToSample(int32 & OutNextAnimIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–169

```
169 Возвращает false
```

<a id="sym-80504"></a>

## UMLDeformerTrainingModel::GetMaskIndexForAnimIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerTrainingModel.h, строка 175 · prototype

```
UE_API int32 UMLDeformerTrainingModel::GetMaskIndexForAnimIndex(int32 AnimIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79443)

Комментарий исходника

```
Get the mask index for a given input training animation.
@see GetTrainingInputAnimMasks.
```

<a id="sym-80505"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::CustomizeDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 32 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerVizSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0080.md#sym-79456)

Комментарий исходника

```
ILayoutDetails overrides.
```

<a id="sym-80506"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::GetDetailLayoutBuilder

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 36 · function

```
IDetailLayoutBuilder * UE::MLDeformer::FMLDeformerVizSettingsDetails::GetDetailLayoutBuilder() const
```

AST · строки 36–36

```
36 Возвращает DetailLayoutBuilder
```

<a id="sym-80507"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 39 · prototype

```
UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-80508"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 40 · prototype

```
UE_API UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails(const FMLDeformerVizSettingsDetails &)
```

[Разбор связанной реализации](symbols-0080.md#sym-79450)

<a id="sym-80509"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 41 · prototype

```
UE_API UE::MLDeformer::FMLDeformerVizSettingsDetails::FMLDeformerVizSettingsDetails(FMLDeformerVizSettingsDetails &&)
```

[Разбор связанной реализации](symbols-0080.md#sym-79451)

<a id="sym-80510"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::operator =

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 42 · prototype

```
UE_API FMLDeformerVizSettingsDetails & UE::MLDeformer::FMLDeformerVizSettingsDetails::operator =(const FMLDeformerVizSettingsDetails &)
```

[Разбор связанной реализации](symbols-0080.md#sym-79452)

<a id="sym-80511"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::operator =

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 43 · prototype

```
UE_API FMLDeformerVizSettingsDetails & UE::MLDeformer::FMLDeformerVizSettingsDetails::operator =(FMLDeformerVizSettingsDetails &&)
```

[Разбор связанной реализации](symbols-0080.md#sym-79453)

<a id="sym-80512"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::FilterAnimSequences

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 48 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerVizSettingsDetails::FilterAnimSequences(const FAssetData & AssetData,USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0080.md#sym-79459)

Комментарий исходника

```
The filter that only shows anim sequences that are compatible with the given skeleton.
```

<a id="sym-80513"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::OnResetToDefaultDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 51 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerVizSettingsDetails::OnResetToDefaultDeformerGraph(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0080.md#sym-79460)

Комментарий исходника

```
When we click the reset to default button next to the deformer graph property.
```

<a id="sym-80514"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::IsResetToDefaultDeformerGraphVisible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 54 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerVizSettingsDetails::IsResetToDefaultDeformerGraphVisible(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0080.md#sym-79461)

Комментарий исходника

```
Check if the reset to default button next to the deformer graph property should be visible or not.
```

<a id="sym-80515"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::UpdateMemberPointers

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 60 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerVizSettingsDetails::UpdateMemberPointers(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-0080.md#sym-79454)

Комментарий исходника

```
Update the class member pointers, which includes the pointer to the model, its editor model, and the viz settings.
@param Objects The array of objects that the detail customization is showing.
```

<a id="sym-80516"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::CreateCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 63 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerVizSettingsDetails::CreateCategories()
```

[Разбор связанной реализации](symbols-0080.md#sym-79455)

Комментарий исходника

```
Create the categories to which we can add properties. Update the member category pointers to those.
```

<a id="sym-80517"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddTestSequenceErrors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 66 · function

```
void UE::MLDeformer::FMLDeformerVizSettingsDetails::AddTestSequenceErrors()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-80518"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddDeformerGraphErrors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 69 · function

```
void UE::MLDeformer::FMLDeformerVizSettingsDetails::AddDeformerGraphErrors()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-80519"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 72 · function

```
void UE::MLDeformer::FMLDeformerVizSettingsDetails::AddGroundTruth()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-80520"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddAdditionalSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 75 · function

```
void UE::MLDeformer::FMLDeformerVizSettingsDetails::AddAdditionalSettings()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-80521"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 78 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatistics()
```

[Разбор связанной реализации](symbols-0080.md#sym-79464)

Комментарий исходника

```
Add any statistics.
```

<a id="sym-80522"></a>

## UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatsPerfRow

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/MLDeformerVizSettingsDetails.h, строка 80 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerVizSettingsDetails::AddStatsPerfRow(IDetailGroup & Group,const FText & Label,const FMLDeformerEditorModel * InEditorModel,const FNumberFormattingOptions & Format,bool bHighlight,TFunctionRef<int32 (const FMLDeformerEditorModel *)> GetCyclesFunction)
```

[Разбор связанной реализации](symbols-0080.md#sym-79462)

<a id="sym-80523"></a>

## UE::MLDeformer::FMLDeformerBonePickerTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 28 · prototype

```
TSharedRef<ITableRow> UE::MLDeformer::FMLDeformerBonePickerTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMLDeformerBonePickerTreeElement> InTreeElement,TSharedPtr<SMLDeformerBonePickerTreeWidget> InTreeWidget)
```

[Разбор связанной реализации](symbols-0080.md#sym-79478)

<a id="sym-80524"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 41 · prototype

```
void UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMLDeformerBonePickerTreeElement> InTreeElement,TSharedPtr<SMLDeformerBonePickerTreeWidget> InTreeView)
```

[Разбор связанной реализации](symbols-0080.md#sym-79485)

<a id="sym-80525"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 45 · prototype

```
FText UE::MLDeformer::SMLDeformerBonePickerTreeRowWidget::GetName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79487)

<a id="sym-80526"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 54 · function

```
UE::MLDeformer::SMLDeformerBonePickerTreeWidget::SLATE_BEGIN_ARGS(SMLDeformerBonePickerTreeWidget)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-80527"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 60 · prototype

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79479)

<a id="sym-80528"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::GetRootElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 61 · function

```
const TArray<TSharedPtr<FMLDeformerBonePickerTreeElement>> & UE::MLDeformer::SMLDeformerBonePickerTreeWidget::GetRootElements() const
```

Границы Ctags · строки 61–61

```
61 Возвращает RootElements
```

<a id="sym-80529"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 62 · prototype

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::AddElement(TSharedPtr<FMLDeformerBonePickerTreeElement> Element,TSharedPtr<FMLDeformerBonePickerTreeElement> ParentElement)
```

[Разбор связанной реализации](symbols-0080.md#sym-79482)

<a id="sym-80530"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::Clear

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 63 · prototype

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::Clear()
```

[Разбор связанной реализации](symbols-0080.md#sym-79484)

<a id="sym-80531"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 66 · prototype

```
TSharedRef<ITableRow> UE::MLDeformer::SMLDeformerBonePickerTreeWidget::MakeTableRowWidget(TSharedPtr<FMLDeformerBonePickerTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0080.md#sym-79483)

<a id="sym-80532"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 67 · prototype

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::HandleGetChildrenForTree(TSharedPtr<FMLDeformerBonePickerTreeElement> InItem,TArray<TSharedPtr<FMLDeformerBonePickerTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0080.md#sym-79481)

<a id="sym-80533"></a>

## UE::MLDeformer::SMLDeformerBonePickerTreeWidget::OnMouseDoubleClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 68 · prototype

```
void UE::MLDeformer::SMLDeformerBonePickerTreeWidget::OnMouseDoubleClicked(TSharedPtr<FMLDeformerBonePickerTreeElement> ClickedItem)
```

[Разбор связанной реализации](symbols-0080.md#sym-79480)

<a id="sym-80534"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 86 · function

```
UE::MLDeformer::SMLDeformerBonePickerDialog::SLATE_BEGIN_ARGS(SMLDeformerBonePickerDialog)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-80535"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 87 · prototype

```
UE::MLDeformer::SMLDeformerBonePickerDialog::SLATE_ARGUMENT(FReferenceSkeleton const *,RefSkeleton)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-80536"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::GetPickedBoneNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 104 · prototype

```
UE_API const TArray<FName> & UE::MLDeformer::SMLDeformerBonePickerDialog::GetPickedBoneNames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79492)

Комментарий исходника

```
Get the array of picked bone names.
This will be an empty list when nothing got selected, which means we basically cancelled.
@return The array of selected bone names. Empty if cancelled or if no bones were there to begin with.
```

<a id="sym-80537"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::CreateBoneTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 107 · prototype

```
UE_API TSharedRef<SMLDeformerBonePickerTreeWidget> UE::MLDeformer::SMLDeformerBonePickerDialog::CreateBoneTree()
```

[Разбор связанной реализации](symbols-0080.md#sym-79491)

<a id="sym-80538"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 108 · prototype

```
UE_API FReply UE::MLDeformer::SMLDeformerBonePickerDialog::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79495)

<a id="sym-80539"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::OnOkClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 109 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerBonePickerDialog::OnOkClicked()
```

[Разбор связанной реализации](symbols-0080.md#sym-79493)

<a id="sym-80540"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::OnCancelClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 110 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerBonePickerDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0080.md#sym-79494)

<a id="sym-80541"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 111 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerBonePickerDialog::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0080.md#sym-79496)

<a id="sym-80542"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::RefreshBoneTreeElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 112 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerBonePickerDialog::RefreshBoneTreeElements() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79488)

<a id="sym-80543"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::SelectInitialItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 113 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerBonePickerDialog::SelectInitialItems()
```

[Разбор связанной реализации](symbols-0080.md#sym-79490)

<a id="sym-80544"></a>

## UE::MLDeformer::SMLDeformerBonePickerDialog::SelectInitialItemsRecursive

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerBonePickerDialog.h, строка 114 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerBonePickerDialog::SelectInitialItemsRecursive(const TSharedPtr<FMLDeformerBonePickerTreeElement> & Item)
```

[Разбор связанной реализации](symbols-0080.md#sym-79489)

<a id="sym-80545"></a>

## UE::MLDeformer::FMLDeformerCurvePickerElement::FMLDeformerCurvePickerElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 30 · prototype

```
UE::MLDeformer::FMLDeformerCurvePickerElement::FMLDeformerCurvePickerElement(const FName InName,const FSlateColor & InTextColor)
```

[Разбор связанной реализации](symbols-0080.md#sym-79498)

<a id="sym-80546"></a>

## UE::MLDeformer::FMLDeformerCurvePickerElement::MakeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 31 · prototype

```
TSharedRef<ITableRow> UE::MLDeformer::FMLDeformerCurvePickerElement::MakeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMLDeformerCurvePickerElement> InElement,TSharedPtr<SMLDeformerCurvePickerListView> InListView)
```

[Разбор связанной реализации](symbols-0080.md#sym-79499)

<a id="sym-80547"></a>

## UE::MLDeformer::SMLDeformerCurvePickerRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 43 · prototype

```
void UE::MLDeformer::SMLDeformerCurvePickerRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMLDeformerCurvePickerElement> InTreeElement,TSharedPtr<SMLDeformerCurvePickerListView> InListView)
```

[Разбор связанной реализации](symbols-0080.md#sym-79505)

<a id="sym-80548"></a>

## UE::MLDeformer::SMLDeformerCurvePickerRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 47 · prototype

```
FText UE::MLDeformer::SMLDeformerCurvePickerRowWidget::GetName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79507)

<a id="sym-80549"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 56 · function

```
UE::MLDeformer::SMLDeformerCurvePickerListView::SLATE_BEGIN_ARGS(SMLDeformerCurvePickerListView)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-80550"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 62 · prototype

```
void UE::MLDeformer::SMLDeformerCurvePickerListView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79500)

<a id="sym-80551"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 63 · prototype

```
void UE::MLDeformer::SMLDeformerCurvePickerListView::AddElement(TSharedPtr<FMLDeformerCurvePickerElement> Element)
```

[Разбор связанной реализации](symbols-0080.md#sym-79503)

<a id="sym-80552"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::Clear

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 64 · prototype

```
void UE::MLDeformer::SMLDeformerCurvePickerListView::Clear()
```

[Разбор связанной реализации](symbols-0080.md#sym-79501)

<a id="sym-80553"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 67 · prototype

```
TSharedRef<ITableRow> UE::MLDeformer::SMLDeformerCurvePickerListView::MakeTableRowWidget(TSharedPtr<FMLDeformerCurvePickerElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0080.md#sym-79504)

<a id="sym-80554"></a>

## UE::MLDeformer::SMLDeformerCurvePickerListView::OnMouseDoubleClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 68 · prototype

```
void UE::MLDeformer::SMLDeformerCurvePickerListView::OnMouseDoubleClicked(TSharedPtr<FMLDeformerCurvePickerElement> ClickedItem)
```

[Разбор связанной реализации](symbols-0080.md#sym-79502)

<a id="sym-80555"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 82 · function

```
UE::MLDeformer::SMLDeformerCurvePickerDialog::SLATE_BEGIN_ARGS(SMLDeformerCurvePickerDialog)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-80556"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 83 · prototype

```
UE::MLDeformer::SMLDeformerCurvePickerDialog::SLATE_ARGUMENT(USkeletalMesh *,SkeletalMesh)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-80557"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::GetPickedCurveNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 98 · prototype

```
UE_API const TArray<FName> & UE::MLDeformer::SMLDeformerCurvePickerDialog::GetPickedCurveNames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79509)

Комментарий исходника

```
Get the array of picked curves names.
This will be an empty list when nothing got selected, which means we basically cancelled.
@return The array of selected curves names. Empty if cancelled or if no curves were there to begin with.
```

<a id="sym-80558"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::CreateListWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 101 · prototype

```
UE_API TSharedRef<SMLDeformerCurvePickerListView> UE::MLDeformer::SMLDeformerCurvePickerDialog::CreateListWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79508)

<a id="sym-80559"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 102 · prototype

```
UE_API FReply UE::MLDeformer::SMLDeformerCurvePickerDialog::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79512)

<a id="sym-80560"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::OnOkClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 103 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerCurvePickerDialog::OnOkClicked()
```

[Разбор связанной реализации](symbols-0080.md#sym-79510)

<a id="sym-80561"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::OnCancelClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 104 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerCurvePickerDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0080.md#sym-79511)

<a id="sym-80562"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 105 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerCurvePickerDialog::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0080.md#sym-79514)

<a id="sym-80563"></a>

## UE::MLDeformer::SMLDeformerCurvePickerDialog::RefreshListElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerDialog.h, строка 106 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerCurvePickerDialog::RefreshListElements() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79513)

<a id="sym-80564"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCurveSelectionChanged,const FString &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCurveSelectionChanged,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-80565"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCurveNamePicked,const FString &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCurveNamePicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-80566"></a>

## UE::MLDeformer::SCurvePickerWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 34 · function

```
UE::MLDeformer::SCurvePickerWidget::SLATE_BEGIN_ARGS(SCurvePickerWidget)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-80567"></a>

## UE::MLDeformer::SCurvePickerWidget::SLATE_EVENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 35 · prototype

```
UE::MLDeformer::SCurvePickerWidget::SLATE_EVENT(FOnCurveNamePicked,OnCurveNamePicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-80568"></a>

## UE::MLDeformer::SCurvePickerWidget::GetFilterTextWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 41 · function

```
TSharedPtr<SSearchBox> UE::MLDeformer::SCurvePickerWidget::GetFilterTextWidget() const
```

AST · строки 41–41

```
41 Возвращает SearchBox
```

<a id="sym-80569"></a>

## UE::MLDeformer::SCurvePickerWidget::RefreshListItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 44 · prototype

```
UE_API void UE::MLDeformer::SCurvePickerWidget::RefreshListItems()
```

[Разбор связанной реализации](symbols-0080.md#sym-79520)

<a id="sym-80570"></a>

## UE::MLDeformer::SCurvePickerWidget::FilterAvailableCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 45 · prototype

```
UE_API void UE::MLDeformer::SCurvePickerWidget::FilterAvailableCurves()
```

[Разбор связанной реализации](symbols-0080.md#sym-79521)

<a id="sym-80571"></a>

## UE::MLDeformer::SCurvePickerWidget::HandleSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 46 · prototype

```
UE_API void UE::MLDeformer::SCurvePickerWidget::HandleSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0080.md#sym-79517)

<a id="sym-80572"></a>

## UE::MLDeformer::SCurvePickerWidget::HandleFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 47 · prototype

```
UE_API void UE::MLDeformer::SCurvePickerWidget::HandleFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0080.md#sym-79522)

<a id="sym-80573"></a>

## UE::MLDeformer::SCurvePickerWidget::HandleGenerateRow

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 48 · prototype

```
UE_API TSharedRef<ITableRow> UE::MLDeformer::SCurvePickerWidget::HandleGenerateRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0080.md#sym-79518)

<a id="sym-80574"></a>

## UE::MLDeformer::SCurveSelectionWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 83 · function

```
UE::MLDeformer::SCurveSelectionWidget::SLATE_BEGIN_ARGS(SCurveSelectionWidget)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-80575"></a>

## UE::MLDeformer::SCurveSelectionWidget::SLATE_EVENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 84 · prototype

```
UE::MLDeformer::SCurveSelectionWidget::SLATE_EVENT(FOnCurveSelectionChanged,OnCurveSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-80576"></a>

## UE::MLDeformer::SCurveSelectionWidget::SLATE_EVENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 85 · prototype

```
UE::MLDeformer::SCurveSelectionWidget::SLATE_EVENT(FOnGetSelectedCurve,OnGetSelectedCurve)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-80577"></a>

## UE::MLDeformer::SCurveSelectionWidget::SLATE_EVENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 86 · prototype

```
UE::MLDeformer::SCurveSelectionWidget::SLATE_EVENT(FOnGetSkeletalMesh,OnGetSkeletalMesh)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-80578"></a>

## UE::MLDeformer::SCurveSelectionWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 89 · prototype

```
void UE::MLDeformer::SCurveSelectionWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79523)

<a id="sym-80579"></a>

## UE::MLDeformer::SCurveSelectionWidget::CreateSkeletonWidgetMenu

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 92 · prototype

```
TSharedRef<SWidget> UE::MLDeformer::SCurveSelectionWidget::CreateSkeletonWidgetMenu()
```

[Разбор связанной реализации](symbols-0080.md#sym-79524)

<a id="sym-80580"></a>

## UE::MLDeformer::SCurveSelectionWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 93 · prototype

```
void UE::MLDeformer::SCurveSelectionWidget::OnSelectionChanged(const FString & CurveName)
```

[Разбор связанной реализации](symbols-0080.md#sym-79525)

<a id="sym-80581"></a>

## UE::MLDeformer::SCurveSelectionWidget::GetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 94 · prototype

```
USkeletalMesh * UE::MLDeformer::SCurveSelectionWidget::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79528)

<a id="sym-80582"></a>

## UE::MLDeformer::SCurveSelectionWidget::GetCurrentCurveName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 95 · prototype

```
FText UE::MLDeformer::SCurveSelectionWidget::GetCurrentCurveName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79526)

<a id="sym-80583"></a>

## UE::MLDeformer::SCurveSelectionWidget::GetFinalToolTip

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerCurvePickerWidget.h, строка 96 · prototype

```
FText UE::MLDeformer::SCurveSelectionWidget::GetFinalToolTip() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79527)

<a id="sym-80584"></a>

## UE::MLDeformer::FMLDeformerInputBonesWidgetCommands::FMLDeformerInputBonesWidgetCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 29 · prototype

```
UE::MLDeformer::FMLDeformerInputBonesWidgetCommands::FMLDeformerInputBonesWidgetCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79607)

<a id="sym-80585"></a>

## UE::MLDeformer::FMLDeformerInputBonesWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 30 · prototype

```
void UE::MLDeformer::FMLDeformerInputBonesWidgetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79608)

<a id="sym-80586"></a>

## UE::MLDeformer::FMLDeformerInputBoneTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 46 · prototype

```
UE_API TSharedRef<ITableRow> UE::MLDeformer::FMLDeformerInputBoneTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMLDeformerInputBoneTreeElement> InTreeElement,TSharedPtr<SMLDeformerInputBoneTreeWidget> InTreeWidget)
```

[Разбор связанной реализации](symbols-0080.md#sym-79577)

<a id="sym-80587"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 59 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMLDeformerInputBoneTreeElement> InTreeElement,TSharedPtr<SMLDeformerInputBoneTreeWidget> InTreeView)
```

[Разбор связанной реализации](symbols-0080.md#sym-79592)

<a id="sym-80588"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 63 · prototype

```
UE_API FText UE::MLDeformer::SMLDeformerInputBoneTreeRowWidget::GetName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79594)

<a id="sym-80589"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 72 · function

```
UE::MLDeformer::SMLDeformerInputBoneTreeWidget::SLATE_BEGIN_ARGS(SMLDeformerInputBoneTreeWidget)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-80590"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 77 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79578)

<a id="sym-80591"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::GetRootElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 78 · function

```
const TArray<TSharedPtr<FMLDeformerInputBoneTreeElement>> & UE::MLDeformer::SMLDeformerInputBoneTreeWidget::GetRootElements() const
```

Границы Ctags · строки 78–78

```
78 Возвращает RootElements
```

<a id="sym-80592"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 79 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::AddElement(TSharedPtr<FMLDeformerInputBoneTreeElement> Element,TSharedPtr<FMLDeformerInputBoneTreeElement> ParentElement)
```

[Разбор связанной реализации](symbols-0080.md#sym-79582)

<a id="sym-80593"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RefreshElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 80 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RefreshElements(const TArray<FName> & BoneNames,const FReferenceSkeleton * RefSkeleton)
```

[Разбор связанной реализации](symbols-0080.md#sym-79586)

<a id="sym-80594"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::ExtractAllElementNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 81 · prototype

```
UE_API TArray<FName> UE::MLDeformer::SMLDeformerInputBoneTreeWidget::ExtractAllElementNames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79591)

<a id="sym-80595"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 84 · prototype

```
UE_API TSharedRef<ITableRow> UE::MLDeformer::SMLDeformerInputBoneTreeWidget::MakeTableRowWidget(TSharedPtr<FMLDeformerInputBoneTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0080.md#sym-79588)

<a id="sym-80596"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 85 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::HandleGetChildrenForTree(TSharedPtr<FMLDeformerInputBoneTreeElement> InItem,TArray<TSharedPtr<FMLDeformerInputBoneTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0080.md#sym-79581)

<a id="sym-80597"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 86 · prototype

```
UE_API FReply UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79589)

<a id="sym-80598"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnContextMenuOpening

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 87 · prototype

```
UE_API TSharedPtr<SWidget> UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnContextMenuOpening() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79580)

<a id="sym-80599"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveSortElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 88 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveSortElements(TSharedPtr<FMLDeformerInputBoneTreeElement> Element)
```

[Разбор связанной реализации](symbols-0080.md#sym-79583)

<a id="sym-80600"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveAddNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 89 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::RecursiveAddNames(const FMLDeformerInputBoneTreeElement & Element,TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79590)

<a id="sym-80601"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 90 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBoneTreeWidget::OnSelectionChanged(TSharedPtr<FMLDeformerInputBoneTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0080.md#sym-79579)

<a id="sym-80602"></a>

## UE::MLDeformer::SMLDeformerInputBoneTreeWidget::FindParentElementForBone

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 91 · prototype

```
UE_API TSharedPtr<FMLDeformerInputBoneTreeElement> UE::MLDeformer::SMLDeformerInputBoneTreeWidget::FindParentElementForBone(FName BoneName,const FReferenceSkeleton & RefSkeleton,const TMap<FName,TSharedPtr<FMLDeformerInputBoneTreeElement>> & NameToElementMap) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79587)

<a id="sym-80603"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 104 · function

```
UE::MLDeformer::SMLDeformerInputBonesWidget::SLATE_BEGIN_ARGS(SMLDeformerInputBonesWidget)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-80604"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 110 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79595)

<a id="sym-80605"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 111 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::Refresh()
```

[Разбор связанной реализации](symbols-0080.md#sym-79610)

<a id="sym-80606"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::BindCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 112 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0080.md#sym-79598)

<a id="sym-80607"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::GetTreeWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 113 · prototype

```
UE_API TSharedPtr<SMLDeformerInputBoneTreeWidget> UE::MLDeformer::SMLDeformerInputBonesWidget::GetTreeWidget() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79611)

<a id="sym-80608"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::GetInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 114 · prototype

```
UE_API TSharedPtr<SMLDeformerInputWidget> UE::MLDeformer::SMLDeformerInputBonesWidget::GetInputWidget() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79612)

<a id="sym-80609"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::GetSectionTitle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 115 · prototype

```
UE_API FText UE::MLDeformer::SMLDeformerInputBonesWidget::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79609)

<a id="sym-80610"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 118 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0080.md#sym-79597)

<a id="sym-80611"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::RefreshTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 119 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::RefreshTree(bool bBroadCastPropertyChanged=true)
```

[Разбор связанной реализации](symbols-0080.md#sym-79605)

<a id="sym-80612"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::BroadcastModelPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 120 · prototype

```
UE_API bool UE::MLDeformer::SMLDeformerInputBonesWidget::BroadcastModelPropertyChanged(const FName PropertyName)
```

[Разбор связанной реализации](symbols-0080.md#sym-79606)

<a id="sym-80613"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnAddInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 122 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::OnAddInputBones()
```

[Разбор связанной реализации](symbols-0080.md#sym-79601)

<a id="sym-80614"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnDeleteInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 123 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::OnDeleteInputBones()
```

[Разбор связанной реализации](symbols-0080.md#sym-79603)

<a id="sym-80615"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnClearInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 124 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::OnClearInputBones()
```

[Разбор связанной реализации](symbols-0080.md#sym-79602)

<a id="sym-80616"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnAddAnimatedBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 125 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::OnAddAnimatedBones()
```

[Разбор связанной реализации](symbols-0080.md#sym-79604)

<a id="sym-80617"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnCopyInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 126 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::OnCopyInputBones() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79599)

<a id="sym-80618"></a>

## UE::MLDeformer::SMLDeformerInputBonesWidget::OnPasteInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputBonesWidget.h, строка 127 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputBonesWidget::OnPasteInputBones()
```

[Разбор связанной реализации](symbols-0080.md#sym-79600)

<a id="sym-80619"></a>

## UE::MLDeformer::FMLDeformerInputCurvesWidgetCommands::FMLDeformerInputCurvesWidgetCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 29 · prototype

```
UE::MLDeformer::FMLDeformerInputCurvesWidgetCommands::FMLDeformerInputCurvesWidgetCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79638)

<a id="sym-80620"></a>

## UE::MLDeformer::FMLDeformerInputCurvesWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 30 · prototype

```
void UE::MLDeformer::FMLDeformerInputCurvesWidgetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79639)

<a id="sym-80621"></a>

## UE::MLDeformer::FMLDeformerInputCurveListElement::MakeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 46 · prototype

```
UE_API TSharedRef<ITableRow> UE::MLDeformer::FMLDeformerInputCurveListElement::MakeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FMLDeformerInputCurveListElement> InTreeElement,TSharedPtr<SMLDeformerInputCurveListWidget> InTreeWidget)
```

[Разбор связанной реализации](symbols-0080.md#sym-79613)

<a id="sym-80622"></a>

## UE::MLDeformer::SMLDeformerInputCurveListRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 58 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurveListRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FMLDeformerInputCurveListElement> InElement,TSharedPtr<SMLDeformerInputCurveListWidget> InListView)
```

[Разбор связанной реализации](symbols-0080.md#sym-79623)

<a id="sym-80623"></a>

## UE::MLDeformer::SMLDeformerInputCurveListRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 62 · prototype

```
UE_API FText UE::MLDeformer::SMLDeformerInputCurveListRowWidget::GetName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79625)

<a id="sym-80624"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 71 · function

```
UE::MLDeformer::SMLDeformerInputCurveListWidget::SLATE_BEGIN_ARGS(SMLDeformerInputCurveListWidget)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-80625"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 76 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurveListWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79614)

<a id="sym-80626"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::GetElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 77 · function

```
const TArray<TSharedPtr<FMLDeformerInputCurveListElement>> & UE::MLDeformer::SMLDeformerInputCurveListWidget::GetElements() const
```

Границы Ctags · строки 77–77

```
77 Возвращает Elements
```

<a id="sym-80627"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 78 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurveListWidget::AddElement(TSharedPtr<FMLDeformerInputCurveListElement> Element)
```

[Разбор связанной реализации](symbols-0080.md#sym-79617)

<a id="sym-80628"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::RefreshElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 79 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurveListWidget::RefreshElements(const TArray<FName> & CurveNames,USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0080.md#sym-79618)

<a id="sym-80629"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 82 · prototype

```
UE_API TSharedRef<ITableRow> UE::MLDeformer::SMLDeformerInputCurveListWidget::MakeTableRowWidget(TSharedPtr<FMLDeformerInputCurveListElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0080.md#sym-79621)

<a id="sym-80630"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 83 · prototype

```
UE_API FReply UE::MLDeformer::SMLDeformerInputCurveListWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79622)

<a id="sym-80631"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::OnContextMenuOpening

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 84 · prototype

```
UE_API TSharedPtr<SWidget> UE::MLDeformer::SMLDeformerInputCurveListWidget::OnContextMenuOpening() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79616)

<a id="sym-80632"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::SortElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 85 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurveListWidget::SortElements()
```

[Разбор связанной реализации](symbols-0080.md#sym-79619)

<a id="sym-80633"></a>

## UE::MLDeformer::SMLDeformerInputCurveListWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 86 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurveListWidget::OnSelectionChanged(TSharedPtr<FMLDeformerInputCurveListElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0080.md#sym-79615)

<a id="sym-80634"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 99 · function

```
UE::MLDeformer::SMLDeformerInputCurvesWidget::SLATE_BEGIN_ARGS(SMLDeformerInputCurvesWidget)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-80635"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 105 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79626)

<a id="sym-80636"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 106 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::Refresh()
```

[Разбор связанной реализации](symbols-0080.md#sym-79641)

<a id="sym-80637"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::BindCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 107 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0080.md#sym-79629)

<a id="sym-80638"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::GetSectionTitle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 108 · prototype

```
UE_API FText UE::MLDeformer::SMLDeformerInputCurvesWidget::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79640)

<a id="sym-80639"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::GetListWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 109 · prototype

```
UE_API TSharedPtr<SMLDeformerInputCurveListWidget> UE::MLDeformer::SMLDeformerInputCurvesWidget::GetListWidget() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79642)

<a id="sym-80640"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::GetInputWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 110 · prototype

```
UE_API TSharedPtr<SMLDeformerInputWidget> UE::MLDeformer::SMLDeformerInputCurvesWidget::GetInputWidget() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79643)

<a id="sym-80641"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 113 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0080.md#sym-79628)

<a id="sym-80642"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::RefreshList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 114 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::RefreshList(bool bBroadCastPropertyChanged=true)
```

[Разбор связанной реализации](symbols-0080.md#sym-79636)

<a id="sym-80643"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::BroadcastModelPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 115 · prototype

```
UE_API bool UE::MLDeformer::SMLDeformerInputCurvesWidget::BroadcastModelPropertyChanged(const FName PropertyName)
```

[Разбор связанной реализации](symbols-0080.md#sym-79637)

<a id="sym-80644"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnCopyInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 117 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnCopyInputCurves() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79630)

<a id="sym-80645"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnPasteInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 118 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnPasteInputCurves()
```

[Разбор связанной реализации](symbols-0080.md#sym-79631)

<a id="sym-80646"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnAddInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 120 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnAddInputCurves()
```

[Разбор связанной реализации](symbols-0080.md#sym-79632)

<a id="sym-80647"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnDeleteInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 121 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnDeleteInputCurves()
```

[Разбор связанной реализации](symbols-0080.md#sym-79634)

<a id="sym-80648"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnClearInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 122 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnClearInputCurves()
```

[Разбор связанной реализации](symbols-0080.md#sym-79633)

<a id="sym-80649"></a>

## UE::MLDeformer::SMLDeformerInputCurvesWidget::OnAddAnimatedCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputCurvesWidget.h, строка 123 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputCurvesWidget::OnAddAnimatedCurves()
```

[Разбор связанной реализации](symbols-0080.md#sym-79635)

<a id="sym-80650"></a>

## UE::MLDeformer::SMLDeformerInputWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 28 · function

```
UE::MLDeformer::SMLDeformerInputWidget::SLATE_BEGIN_ARGS(SMLDeformerInputWidget)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-80651"></a>

## UE::MLDeformer::SMLDeformerInputWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 39 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79650)

<a id="sym-80652"></a>

## UE::MLDeformer::SMLDeformerInputWidget::AddSection

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 40 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputWidget::AddSection(TSharedPtr<SWidget> Widget,const FSectionInfo & SectionInfo)
```

[Разбор связанной реализации](symbols-0080.md#sym-79644)

<a id="sym-80653"></a>

## UE::MLDeformer::SMLDeformerInputWidget::GetBonesCommandList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 42 · prototype

```
UE_API TSharedPtr<FUICommandList> UE::MLDeformer::SMLDeformerInputWidget::GetBonesCommandList() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79658)

<a id="sym-80654"></a>

## UE::MLDeformer::SMLDeformerInputWidget::GetCurvesCommandList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 43 · prototype

```
UE_API TSharedPtr<FUICommandList> UE::MLDeformer::SMLDeformerInputWidget::GetCurvesCommandList() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79659)

<a id="sym-80655"></a>

## UE::MLDeformer::SMLDeformerInputWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 48 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputWidget::Refresh()
```

[Разбор связанной реализации](symbols-0080.md#sym-79651)

Комментарий исходника

```
Refresh all sub-widget contents.
```

<a id="sym-80656"></a>

## UE::MLDeformer::SMLDeformerInputWidget::AddInputBonesMenuItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 50 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::AddInputBonesMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-80657"></a>

## UE::MLDeformer::SMLDeformerInputWidget::AddInputBonesPlusIconMenuItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 51 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::AddInputBonesPlusIconMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-80658"></a>

## UE::MLDeformer::SMLDeformerInputWidget::AddInputCurvesMenuItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 52 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::AddInputCurvesMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-80659"></a>

## UE::MLDeformer::SMLDeformerInputWidget::AddInputCurvesPlusIconMenuItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 53 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::AddInputCurvesPlusIconMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-80660"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnClearInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 55 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnClearInputBones()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-80661"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnAddInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 56 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnAddInputBones(const TArray<FName> & Names)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-80662"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnDeleteInputBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 57 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnDeleteInputBones(const TArray<FName> & Names)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-80663"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnAddAnimatedBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 58 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnAddAnimatedBones()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-80664"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnClearInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 60 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnClearInputCurves()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-80665"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnAddInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 61 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnAddInputCurves(const TArray<FName> & Names)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-80666"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnDeleteInputCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 62 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnDeleteInputCurves(const TArray<FName> & Names)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-80667"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnAddAnimatedCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 63 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnAddAnimatedCurves()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-80668"></a>

## UE::MLDeformer::SMLDeformerInputWidget::ClearSelectionForAllWidgetsExceptThis

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 65 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputWidget::ClearSelectionForAllWidgetsExceptThis(TSharedPtr<SWidget> ExceptThisWidget)
```

[Разбор связанной реализации](symbols-0080.md#sym-79652)

<a id="sym-80669"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnSelectInputBone

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 66 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnSelectInputBone(FName BoneName)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-80670"></a>

## UE::MLDeformer::SMLDeformerInputWidget::OnSelectInputCurve

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 67 · function

```
void UE::MLDeformer::SMLDeformerInputWidget::OnSelectInputCurve(FName BoneName)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-80671"></a>

## UE::MLDeformer::SMLDeformerInputWidget::GetExtraBonePickerWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 69 · prototype

```
UE_API TSharedPtr<SWidget> UE::MLDeformer::SMLDeformerInputWidget::GetExtraBonePickerWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79660)

<a id="sym-80672"></a>

## UE::MLDeformer::SMLDeformerInputWidget::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 72 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputWidget::RegisterCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79653)

Комментарий исходника

```
Registers the commands that are being executed by the different widgets.
```

<a id="sym-80673"></a>

## UE::MLDeformer::SMLDeformerInputWidget::UnregisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 73 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputWidget::UnregisterCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79654)

<a id="sym-80674"></a>

## UE::MLDeformer::SMLDeformerInputWidget::GetJsonObject

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 75 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::MLDeformer::SMLDeformerInputWidget::GetJsonObject(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0080.md#sym-79655)

<a id="sym-80675"></a>

## UE::MLDeformer::SMLDeformerInputWidget::ExtractStringFromJson

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 76 · prototype

```
UE_API bool UE::MLDeformer::SMLDeformerInputWidget::ExtractStringFromJson(const TSharedPtr<FJsonObject> & JsonObject,const FString & Key,FString & OutString)
```

[Разбор связанной реализации](symbols-0080.md#sym-79656)

<a id="sym-80676"></a>

## UE::MLDeformer::SMLDeformerInputWidget::HasValidClipBoardData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 77 · prototype

```
UE_API bool UE::MLDeformer::SMLDeformerInputWidget::HasValidClipBoardData(const FString & DataTypeId,TSharedPtr<FJsonObject> & OutJsonObject)
```

[Разбор связанной реализации](symbols-0080.md#sym-79657)

<a id="sym-80677"></a>

## UE::MLDeformer::SMLDeformerInputWidget::AddSectionSeparator

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 80 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputWidget::AddSectionSeparator()
```

[Разбор связанной реализации](symbols-0080.md#sym-79649)

<a id="sym-80678"></a>

## UE::MLDeformer::SMLDeformerInputWidget::CreateBonesWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 81 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputWidget::CreateBonesWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79646)

<a id="sym-80679"></a>

## UE::MLDeformer::SMLDeformerInputWidget::CreateCurvesWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 82 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerInputWidget::CreateCurvesWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79647)

<a id="sym-80680"></a>

## UE::MLDeformer::SMLDeformerInputWidget::ShowCurvesPlusIconContextMenu

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 84 · prototype

```
UE_API FReply UE::MLDeformer::SMLDeformerInputWidget::ShowCurvesPlusIconContextMenu()
```

[Разбор связанной реализации](symbols-0080.md#sym-79648)

<a id="sym-80681"></a>

## UE::MLDeformer::SMLDeformerInputWidget::ShowBonesPlusIconContextMenu

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerInputWidget.h, строка 85 · prototype

```
UE_API FReply UE::MLDeformer::SMLDeformerInputWidget::ShowBonesPlusIconContextMenu()
```

[Разбор связанной реализации](symbols-0080.md#sym-79645)

<a id="sym-80682"></a>

## UE::MLDeformer::DECLARE_DELEGATE_OneParam

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerMaskConfigDialog.h, строка 19 · prototype

```
UE::MLDeformer::DECLARE_DELEGATE_OneParam(FOnSetNewVertexAttributeValues,TVertexAttributesRef<float>)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetNewVertexAttributeValues,TVertexAttributesRef<float>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-80683"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerMaskConfigDialog.h, строка 30 · function

```
UE::MLDeformer::SMLDeformerMaskConfigDialog::SLATE_BEGIN_ARGS(SMLDeformerMaskConfigDialog)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-80684"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerMaskConfigDialog.h, строка 31 · prototype

```
UE::MLDeformer::SMLDeformerMaskConfigDialog::SLATE_ARGUMENT(FMLDeformerMaskInfo,InitialMaskInfo)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-80685"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::GetMaskInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerMaskConfigDialog.h, строка 41 · function

```
const FMLDeformerMaskInfo & UE::MLDeformer::SMLDeformerMaskConfigDialog::GetMaskInfo() const
```

Границы Ctags · строки 41–41

```
41 Возвращает MaskInfo
```

<a id="sym-80686"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::UpdateAttributeNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerMaskConfigDialog.h, строка 44 · prototype

```
UE_API void UE::MLDeformer::SMLDeformerMaskConfigDialog::UpdateAttributeNames()
```

[Разбор связанной реализации](symbols-0080.md#sym-79666)

<a id="sym-80687"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerMaskConfigDialog.h, строка 45 · prototype

```
UE_API TSharedPtr<SWidget> UE::MLDeformer::SMLDeformerMaskConfigDialog::CreateMeshAttributeModeWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79668)

<a id="sym-80688"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::MaskModeEnumToString

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerMaskConfigDialog.h, строка 46 · prototype

```
UE_API TSharedPtr<FString> UE::MLDeformer::SMLDeformerMaskConfigDialog::MaskModeEnumToString(EMLDeformerMaskingMode MaskMode) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79667)

<a id="sym-80689"></a>

## UE::MLDeformer::SMLDeformerMaskConfigDialog::OnCreateVertexAttributeClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerMaskConfigDialog.h, строка 47 · prototype

```
UE_API FReply UE::MLDeformer::SMLDeformerMaskConfigDialog::OnCreateVertexAttributeClicked()
```

[Разбор связанной реализации](symbols-0080.md#sym-79672)

<a id="sym-80690"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerNewVertexAttributeDialog.h, строка 49 · function

```
UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::SLATE_BEGIN_ARGS(SMLDeformerNewVertexAttributeDialog)
```

AST · строки 49–52

```
50 Инициализирует — : _bAutoCreateAttribute(true) , _DefaultAttributeValue(0.0f)
52 Пустое тело функции.
```

<a id="sym-80691"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerNewVertexAttributeDialog.h, строка 55 · prototype

```
UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::SLATE_ARGUMENT(bool,bAutoCreateAttribute)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Should we automatically create the vertex attribute? The default is true.
```

<a id="sym-80692"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::ShowModal

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerNewVertexAttributeDialog.h, строка 65 · prototype

```
EReturnCode UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::ShowModal()
```

[Разбор связанной реализации](symbols-0080.md#sym-79681)

Комментарий исходника

```
Shows the dialog. The return code tells you whether the user canceled or pressed create.
```

<a id="sym-80693"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::GetAttributeName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerNewVertexAttributeDialog.h, строка 71 · function

```
const FString & UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::GetAttributeName() const
```

Границы Ctags · строки 71–71

```
71 Возвращает AttributeName
```

<a id="sym-80694"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerNewVertexAttributeDialog.h, строка 76 · prototype

```
FReply UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79679)

Комментарий исходника

```
Override the OnKeyDown to detect when the Escape key has been pressed, to cancel and close the dialog.
```

<a id="sym-80695"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::OnCreateClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerNewVertexAttributeDialog.h, строка 79 · prototype

```
FReply UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::OnCreateClicked()
```

[Разбор связанной реализации](symbols-0080.md#sym-79678)

Комментарий исходника

```
Perform actions when the create button has been clicked.
```

<a id="sym-80696"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::HasVertexAttribute

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerNewVertexAttributeDialog.h, строка 85 · prototype

```
bool UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::HasVertexAttribute(const USkeletalMesh * SkeletalMesh,FName InAttributeName)
```

[Разбор связанной реализации](symbols-0080.md#sym-79680)

Комментарий исходника

```
Check whether a given skeletal mesh has a given vertex attribute already.
@return Returns True when the attribute already exists, or false when not.
```

<a id="sym-80697"></a>

## UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::CreateVertexAttribute

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/SMLDeformerNewVertexAttributeDialog.h, строка 94 · prototype

```
bool UE::MLDeformer::SMLDeformerNewVertexAttributeDialog::CreateVertexAttribute(USkeletalMesh & SkeletalMesh,const FString & AttributeName,float DefaultValue=0.0f)
```

[Разбор связанной реализации](symbols-0080.md#sym-79682)

Комментарий исходника

```
Create a float based vertex attribute with a given name, using a specific default value.
When there already is an attribute with the specified name, then false is returned and nothing is changed.
When the attribute name is unique, the new attribute will be created and all vertices will have the default value.
This will create the attribute on LOD 0.
@result Returns true on success, or false when failed. A fail can occur when there is already an attribute with the given name or when no Mesh Description can be found.
```

<a id="sym-80698"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/AnimCustomization.h, строка 22 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0080.md#sym-79838)

<a id="sym-80699"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/AnimCustomization.h, строка 25 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0080.md#sym-79839)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization overrides.
```

<a id="sym-80700"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeChildren

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/AnimCustomization.h, строка 26 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0080.md#sym-79840)

<a id="sym-80701"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::GetAnimErrorVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/AnimCustomization.h, строка 27 · prototype

```
UE_API EVisibility UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::GetAnimErrorVisibility(const TSharedRef<IPropertyHandle> StructPropertyHandle,int32 AnimIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79842)

<a id="sym-80702"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::RefreshProperties

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/AnimCustomization.h, строка 31 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::RefreshProperties() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79843)

<a id="sym-80703"></a>

## UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::FindSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/AnimCustomization.h, строка 32 · prototype

```
UE_API UMLDeformerTrainingDataProcessorSettings * UE::MLDeformer::TrainingDataProcessor::FAnimCustomization::FindSettings(const TSharedRef<IPropertyHandle> & StructPropertyHandle)
```

[Разбор связанной реализации](symbols-0080.md#sym-79844)

<a id="sym-80704"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/BoneGroupsListCustomization.h, строка 23 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0080.md#sym-79845)

<a id="sym-80705"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/BoneGroupsListCustomization.h, строка 26 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0080.md#sym-79846)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization overrides.
```

<a id="sym-80706"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::CustomizeChildren

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/BoneGroupsListCustomization.h, строка 28 · function

```
void UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-80707"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::GetBoneGroups

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/BoneGroupsListCustomization.h, строка 33 · prototype

```
UE_API TArray<FMLDeformerTrainingDataProcessorBoneGroup> * UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListCustomization::GetBoneGroups() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79847)

<a id="sym-80708"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/BoneListCustomization.h, строка 22 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0080.md#sym-79848)

<a id="sym-80709"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/BoneListCustomization.h, строка 25 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0080.md#sym-79849)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization overrides.
```

<a id="sym-80710"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::CustomizeChildren

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/BoneListCustomization.h, строка 27 · function

```
void UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-80711"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::GetBoneNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/BoneListCustomization.h, строка 32 · prototype

```
UE_API TArray<FName> * UE::MLDeformer::TrainingDataProcessor::FBoneListCustomization::GetBoneNames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79850)

<a id="sym-80712"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListWidgetCommands::FBoneGroupsListWidgetCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 29 · prototype

```
UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListWidgetCommands::FBoneGroupsListWidgetCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79851)

<a id="sym-80713"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 30 · prototype

```
void UE::MLDeformer::TrainingDataProcessor::FBoneGroupsListWidgetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79852)

<a id="sym-80714"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 43 · prototype

```
UE_API TSharedRef<ITableRow> UE::MLDeformer::TrainingDataProcessor::FBoneGroupTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,const TSharedRef<FBoneGroupTreeElement> & InTreeElement,const TSharedPtr<SBoneGroupsTreeWidget> & InTreeWidget)
```

[Разбор связанной реализации](symbols-0080.md#sym-79857)

<a id="sym-80715"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneGroupTreeElement::IsGroup

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 47 · function

```
bool UE::MLDeformer::TrainingDataProcessor::FBoneGroupTreeElement::IsGroup() const
```

Результат определяет оператор != для левого операнда GroupIndex и правого операнда INDEX_NONE.

AST · строки 47–47

```
47 Возвращает GroupIndex != INDEX_NONE
```

<a id="sym-80716"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 62 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FBoneGroupTreeElement> & InTreeElement,const TSharedPtr<SBoneGroupsTreeWidget> & InTreeView)
```

[Разбор связанной реализации](symbols-0080.md#sym-79864)

<a id="sym-80717"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 66 · prototype

```
UE_API FText UE::MLDeformer::TrainingDataProcessor::SBoneGroupTreeRowWidget::GetName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79867)

<a id="sym-80718"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 79 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::SLATE_BEGIN_ARGS(SBoneGroupsTreeWidget)
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-80719"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 83 · prototype

```
UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::SLATE_ARGUMENT(TSharedPtr<SBoneGroupsListWidget>,BoneGroupsWidget)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-80720"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 87 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::Refresh()
```

[Разбор связанной реализации](symbols-0080.md#sym-79868)

<a id="sym-80721"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::GetNumSelectedGroups

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 88 · prototype

```
UE_API int32 UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::GetNumSelectedGroups() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79855)

<a id="sym-80722"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 92 · prototype

```
UE_API FReply UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79861)

Комментарий исходника

```
~ Begin STreeView overrides.
```

<a id="sym-80723"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::AddElement

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 95 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::AddElement(const TSharedPtr<FBoneGroupTreeElement> & Element,const TSharedPtr<FBoneGroupTreeElement> & ParentElement)
```

[Разбор связанной реализации](symbols-0080.md#sym-79856)

<a id="sym-80724"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::GetRootElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 96 · prototype

```
UE_API const TArray<TSharedPtr<FBoneGroupTreeElement>> & UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::GetRootElements() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79869)

<a id="sym-80725"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 97 · prototype

```
UE_API TSharedRef<ITableRow> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::MakeTableRowWidget(TSharedPtr<FBoneGroupTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0080.md#sym-79858)

<a id="sym-80726"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::CreateContextMenuWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 98 · prototype

```
UE_API TSharedPtr<SWidget> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::CreateContextMenuWidget() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79854)

<a id="sym-80727"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::UpdateTreeElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 99 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::UpdateTreeElements()
```

[Разбор связанной реализации](symbols-0080.md#sym-79860)

<a id="sym-80728"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::RefreshTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 100 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::RefreshTree()
```

[Разбор связанной реализации](symbols-0080.md#sym-79862)

<a id="sym-80729"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 102 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::HandleGetChildrenForTree(TSharedPtr<FBoneGroupTreeElement> InItem,TArray<TSharedPtr<FBoneGroupTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0080.md#sym-79859)

<a id="sym-80730"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::CreateContextWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 103 · prototype

```
UE_API TSharedPtr<SWidget> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsTreeWidget::CreateContextWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79863)

<a id="sym-80731"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 122 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::SLATE_BEGIN_ARGS(SBoneGroupsListWidget)
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-80732"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::~SBoneGroupsListWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 132 · prototype

```
UE_API UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::~SBoneGroupsListWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79870)

<a id="sym-80733"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 134 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::Construct(const FArguments & InArgs,FNotifyHook * InNotifyHook)
```

[Разбор связанной реализации](symbols-0080.md#sym-79871)

<a id="sym-80734"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::PostUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 138 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0080.md#sym-79886)

Комментарий исходника

```
~ Begin FEditorUndoClient overrides.
```

<a id="sym-80735"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::PostRedo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 139 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0080.md#sym-79887)

<a id="sym-80736"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::BindCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 142 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::BindCommands(const TSharedPtr<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0080.md#sym-79872)

<a id="sym-80737"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 143 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0080.md#sym-79873)

<a id="sym-80738"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::RefreshTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 144 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::RefreshTree() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79874)

<a id="sym-80739"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnAddButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 145 · prototype

```
UE_API FReply UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnAddButtonClicked() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79880)

<a id="sym-80740"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnClearButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 146 · prototype

```
UE_API FReply UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnClearButtonClicked() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79881)

<a id="sym-80741"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetTreeWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 148 · prototype

```
UE_API TSharedPtr<SBoneGroupsTreeWidget> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetTreeWidget() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79882)

<a id="sym-80742"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetCommandList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 149 · prototype

```
UE_API TSharedPtr<FUICommandList> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetCommandList() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79883)

<a id="sym-80743"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetBoneGroupsValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 150 · prototype

```
UE_API TArray<FMLDeformerTrainingDataProcessorBoneGroup> * UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetBoneGroupsValues() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79884)

<a id="sym-80744"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetSkeleton

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 151 · prototype

```
UE_API TWeakObjectPtr<USkeleton> UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79885)

<a id="sym-80745"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetFilterText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 152 · prototype

```
UE_API const FString & UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::GetFilterText() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79888)

<a id="sym-80746"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnCreateBoneGroup

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 154 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnCreateBoneGroup() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79875)

<a id="sym-80747"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnDeleteSelectedItems

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 155 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnDeleteSelectedItems() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79876)

<a id="sym-80748"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnClearBoneGroups

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 156 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnClearBoneGroups() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79878)

<a id="sym-80749"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnAddBoneToGroup

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneGroupsListWidget.h, строка 157 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneGroupsListWidget::OnAddBoneToGroup() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79879)

<a id="sym-80750"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListWidgetCommands::FBoneListWidgetCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 30 · prototype

```
UE::MLDeformer::TrainingDataProcessor::FBoneListWidgetCommands::FBoneListWidgetCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79915)

<a id="sym-80751"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneListWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 31 · prototype

```
void UE::MLDeformer::TrainingDataProcessor::FBoneListWidgetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0080.md#sym-79916)

<a id="sym-80752"></a>

## UE::MLDeformer::TrainingDataProcessor::FBoneTreeWidgetElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 43 · prototype

```
UE_API TSharedRef<ITableRow> UE::MLDeformer::TrainingDataProcessor::FBoneTreeWidgetElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FBoneTreeWidgetElement> InTreeElement,TSharedPtr<SBoneTreeWidget> InTreeWidget)
```

[Разбор связанной реализации](symbols-0080.md#sym-79889)

<a id="sym-80753"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 56 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FBoneTreeWidgetElement> & InTreeElement,const TSharedPtr<SBoneTreeWidget> & InTreeView)
```

[Разбор связанной реализации](symbols-0080.md#sym-79902)

<a id="sym-80754"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::GetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 61 · prototype

```
UE_API FText UE::MLDeformer::TrainingDataProcessor::SBoneTreeRowWidget::GetName() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79904)

<a id="sym-80755"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 67 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::SLATE_BEGIN_ARGS(SBoneTreeWidget)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-80756"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 72 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79890)

<a id="sym-80757"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RefreshElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 73 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RefreshElements(const TArray<FName> & BoneNames,const FReferenceSkeleton * RefSkeleton,const FString & FilterText)
```

[Разбор связанной реализации](symbols-0080.md#sym-79896)

<a id="sym-80758"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::ExtractAllElementNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 74 · prototype

```
UE_API TArray<FName> UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::ExtractAllElementNames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79901)

<a id="sym-80759"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::GetRootElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 75 · function

```
const TArray<TSharedPtr<FBoneTreeWidgetElement>> & UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::GetRootElements() const
```

Границы Ctags · строки 75–75

```
75 Возвращает RootElements
```

<a id="sym-80760"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::OnKeyDown

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 78 · prototype

```
UE_API FReply UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0080.md#sym-79899)

<a id="sym-80761"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveAddNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 80 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveAddNames(const FBoneTreeWidgetElement & Element,TArray<FName> & OutNames)
```

[Разбор связанной реализации](symbols-0080.md#sym-79900)

<a id="sym-80762"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 81 · prototype

```
UE_API TSharedRef<ITableRow> UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::MakeTableRowWidget(TSharedPtr<FBoneTreeWidgetElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0080.md#sym-79898)

<a id="sym-80763"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::OnContextMenuOpening

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 82 · prototype

```
UE_API TSharedPtr<SWidget> UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::OnContextMenuOpening() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79891)

<a id="sym-80764"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::FindParentElementForBone

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 83 · prototype

```
UE_API TSharedPtr<FBoneTreeWidgetElement> UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::FindParentElementForBone(FName BoneName,const FReferenceSkeleton & RefSkeleton,const TMap<FName,TSharedPtr<FBoneTreeWidgetElement>> & NameToElementMap)
```

[Разбор связанной реализации](symbols-0080.md#sym-79897)

<a id="sym-80765"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveSortElements

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 84 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::RecursiveSortElements(const TSharedPtr<FBoneTreeWidgetElement> & Element)
```

[Разбор связанной реализации](symbols-0080.md#sym-79893)

<a id="sym-80766"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 85 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneTreeWidget::HandleGetChildrenForTree(TSharedPtr<FBoneTreeWidgetElement> InItem,TArray<TSharedPtr<FBoneTreeWidgetElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0080.md#sym-79892)

<a id="sym-80767"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 105 · function

```
UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::SLATE_BEGIN_ARGS(SBoneListWidget)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-80768"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::~SBoneListWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 115 · prototype

```
UE_API UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::~SBoneListWidget()
```

[Разбор связанной реализации](symbols-0080.md#sym-79905)

<a id="sym-80769"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 117 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::Construct(const FArguments & InArgs,FNotifyHook * InNotifyHook)
```

[Разбор связанной реализации](symbols-0080.md#sym-79906)

<a id="sym-80770"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 118 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::Refresh() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79917)

<a id="sym-80771"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::GetTreeWidget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 119 · prototype

```
UE_API TSharedPtr<SBoneTreeWidget> UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::GetTreeWidget() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79918)

<a id="sym-80772"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::GetCommandList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 120 · prototype

```
UE_API TSharedPtr<FUICommandList> UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::GetCommandList() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79919)

<a id="sym-80773"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::PostUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 124 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0080.md#sym-79921)

Комментарий исходника

```
FEditorUndoClient overrides.
```

<a id="sym-80774"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::PostRedo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 125 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0080.md#sym-79922)

<a id="sym-80775"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::BindCommands

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 128 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::BindCommands(const TSharedPtr<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0080.md#sym-79910)

<a id="sym-80776"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnFilterTextChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 129 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0080.md#sym-79909)

<a id="sym-80777"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::RefreshTree

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 130 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::RefreshTree() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79914)

<a id="sym-80778"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnAddBonesButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 131 · prototype

```
UE_API FReply UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnAddBonesButtonClicked() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79907)

<a id="sym-80779"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnClearBonesButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 132 · prototype

```
UE_API FReply UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnClearBonesButtonClicked() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79908)

<a id="sym-80780"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::NotifyPropertyChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 133 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::NotifyPropertyChanged() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79920)

<a id="sym-80781"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnAddBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 135 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnAddBones() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79911)

<a id="sym-80782"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnRemoveBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 136 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnRemoveBones() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79913)

<a id="sym-80783"></a>

## UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnClearBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/SBoneListWidget.h, строка 137 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::SBoneListWidget::OnClearBones() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79912)

<a id="sym-80784"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 26 · function

```
UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::SLATE_BEGIN_ARGS(STrainingDataProcessorMainWidget)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-80785"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 27 · prototype

```
UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::SLATE_ARGUMENT(TObjectPtr<UMLDeformerModel>,Model)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-80786"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Construct

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 31 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0080.md#sym-79923)

<a id="sym-80787"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::PostUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 34 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0080.md#sym-79927)

Комментарий исходника

```
~ Begin FEditorUndoClient overrides.
```

<a id="sym-80788"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::PostRedo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 35 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0080.md#sym-79928)

<a id="sym-80789"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::NotifyPostChange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 39 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0080.md#sym-79930)

Комментарий исходника

```
~ Begin FNotifyHook overrides.
```

<a id="sym-80790"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::OnGenerateButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 43 · prototype

```
UE_API FReply UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::OnGenerateButtonClicked() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79934)

<a id="sym-80791"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::IsValidConfiguration

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 44 · prototype

```
UE_API bool UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::IsValidConfiguration() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79931)

<a id="sym-80792"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::IsObjectOfInterest

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 45 · prototype

```
UE_API bool UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::IsObjectOfInterest(UObject * Object) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79932)

<a id="sym-80793"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::OnAssetModified

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 46 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::OnAssetModified(UObject * Object) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79933)

<a id="sym-80794"></a>

## UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/STrainingDataProcessorMainWidget.h, строка 47 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::STrainingDataProcessorMainWidget::Refresh() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79929)

<a id="sym-80795"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::Execute

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 31 · prototype

```
UE_API bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::Execute(const UMLDeformerTrainingDataProcessorSettings & Settings,const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0080.md#sym-79935)

Комментарий исходника

```
Run the algorithm using specific settings.
The output of this process is a UAnimSequence that is specified inside the Settings.
@param Settings The settings to use during execution. This could come from the UMLDeformerModel::GetTrainingDataProcessorSettings() for example.
@param Skeleton The skeleton to use when sampling animations and apply the transforms on in the output animation.
@return Returns true if successful, or false if not. Errors will be logged in case false is returned.
```

<a id="sym-80796"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::Clear

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 34 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::Clear()
```

[Разбор связанной реализации](symbols-0080.md#sym-79939)

<a id="sym-80797"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SampleFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 35 · prototype

```
UE_API bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SampleFrames(const UMLDeformerTrainingDataProcessorSettings & Settings,const USkeleton & Skeleton)
```

[Разбор связанной реализации](symbols-0080.md#sym-79936)

<a id="sym-80798"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::FindBestFrameIndices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 36 · prototype

```
UE_API TArray<int32> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::FindBestFrameIndices(int32 MaxNumFrames,const FReferenceSkeleton & RefSkeleton) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79947)

<a id="sym-80799"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::RemixPoses

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 37 · prototype

```
UE_API bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::RemixPoses(const UMLDeformerTrainingDataProcessorSettings & Settings,const FReferenceSkeleton & RefSkeleton)
```

[Разбор связанной реализации](symbols-0080.md#sym-79950)

<a id="sym-80800"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SaveAnimationDataInAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 38 · prototype

```
UE_API bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::SaveAnimationDataInAnimSequence(const UMLDeformerTrainingDataProcessorSettings & Settings,const FReferenceSkeleton & RefSkeleton,const TArray<int32> & FramesToInclude)
```

[Разбор связанной реализации](symbols-0080.md#sym-79951)

<a id="sym-80801"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetNumFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 39 · prototype

```
UE_API int32 UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetNumFrames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79940)

<a id="sym-80802"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 40 · prototype

```
UE_API TArrayView<FTransform3f> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms(int32 FrameIndex)
```

[Разбор связанной реализации](symbols-0080.md#sym-79941)

<a id="sym-80803"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 41 · prototype

```
UE_API TConstArrayView<FTransform3f> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms(int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79943)

<a id="sym-80804"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 42 · prototype

```
UE_API TConstArrayView<FTransform3f> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetFrameTransforms(const TArray<FTransform3f> & Transforms,int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79942)

<a id="sym-80805"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetRefPoseTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 43 · prototype

```
UE_API TConstArrayView<FTransform3f> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetRefPoseTransforms() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79944)

<a id="sym-80806"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::CalculateMeanError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 44 · prototype

```
UE_API double UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::CalculateMeanError(TConstArrayView<FTransform3f> PoseA,TConstArrayView<FTransform3f> PoseB) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79945)

<a id="sym-80807"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::CalculateMeanError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 45 · prototype

```
UE_API double UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::CalculateMeanError(int32 PreviousPoseIndex,int32 CurrentPoseIndex) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79946)

<a id="sym-80808"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetRefPoseTransform

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessor.h, строка 46 · prototype

```
UE_API FTransform3f UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessor::GetRefPoseTransform(const FReferenceSkeleton & RefSkeleton,FName BoneName)
```

[Разбор связанной реализации](symbols-0080.md#sym-79938)

<a id="sym-80809"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 24 · prototype

```
UE_API TSharedRef<IDetailCustomization> UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0080.md#sym-79952)

<a id="sym-80810"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::CustomizeDetails

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 26 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0080.md#sym-79954)

<a id="sym-80811"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetNoInputBonesWarningVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 29 · prototype

```
UE_API EVisibility UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetNoInputBonesWarningVisibility() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79956)

<a id="sym-80812"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetNoFramesWarningVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 30 · prototype

```
UE_API EVisibility UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetNoFramesWarningVisibility() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79957)

<a id="sym-80813"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetSkeletonMismatchErrorVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 31 · prototype

```
UE_API EVisibility UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetSkeletonMismatchErrorVisibility() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79963)

<a id="sym-80814"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::OnCreateNewButtonClicked

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 33 · prototype

```
UE_API FReply UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::OnCreateNewButtonClicked() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79961)

<a id="sym-80815"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetTotalNumInputFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 34 · prototype

```
UE_API int32 UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::GetTotalNumInputFrames() const
```

[Разбор связанной реализации](symbols-0080.md#sym-79958)

<a id="sym-80816"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::FilterAnimSequences

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 35 · prototype

```
UE_API bool UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::FilterAnimSequences(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0080.md#sym-79962)

<a id="sym-80817"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::Refresh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 37 · prototype

```
UE_API void UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::Refresh(IDetailLayoutBuilder * DetailBuilder)
```

[Разбор связанной реализации](symbols-0080.md#sym-79959)

<a id="sym-80818"></a>

## UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::FindDefaultAnimSequencePath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorSettingsDetailCustomization.h, строка 38 · prototype

```
UE_API FString UE::MLDeformer::TrainingDataProcessor::FTrainingDataProcessorSettingsDetailCustomization::FindDefaultAnimSequencePath(const UMLDeformerModel * Model)
```

[Разбор связанной реализации](symbols-0080.md#sym-79960)

<a id="sym-80819"></a>

## UE::MLDeformer::TrainingDataProcessor::RegisterTool

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorTool.h, строка 15 · prototype

```
void UE::MLDeformer::TrainingDataProcessor::RegisterTool()
```

[Разбор связанной реализации](symbols-0080.md#sym-79972)

Комментарий исходника

```
Registers the Training Data Processor tool to the ML Deformer asset editor tools menu.
```

<a id="sym-80820"></a>

## UE::MLDeformer::TrainingDataProcessor::FindSkeletonForProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Public/Tools/TrainingDataProcessor/TrainingDataProcessorTool.h, строка 24 · prototype

```
USkeleton * UE::MLDeformer::TrainingDataProcessor::FindSkeletonForProperty(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0080.md#sym-79973)

Комментарий исходника

```
Find a skeleton for a given property.
It does this by iterating over the outer objects of the property that's passed as parameter. It then checks the type of the object
against a set of known types for which we know how to get the skeleton for.
@param PropertyHandle The property handle to try to get a skeleton for.
@return A pointer to the skeleton, or nullptr if not found.
```

<a id="sym-80821"></a>

## UE::NearestNeighborModel::FNearestNeighborModelModule::StartupModule

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 37 · function

```
void UE::NearestNeighborModel::FNearestNeighborModelModule::StartupModule()
```

AST · строки 37–41

```
39 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("NearestNeighborModel"))->GetBaseDir(), TEXT("Shaders"));
40 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/MLDeformer/NearestNeighborModel"), PluginShaderDir)
```

<a id="sym-80822"></a>

## UE::NearestNeighborModel::Private::ParseIntegers

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 70 · function

```
TOptional<TArray<int32>> UE::NearestNeighborModel::Private::ParseIntegers(const FString & String)
```

AST · строки 70–127

```
72 Если (String.IsEmpty())
74   Объявляет — TArray<int32> Empty;
75   Возвращает Empty
77 Объявляет — TOptional<TArray<int32>> None;
78 Объявляет — static const FRegexPattern AllowedCharsPattern(TEXT("^[-,0-9\\s]+$"));
80 Если (!FRegexMatcher(AllowedCharsPattern, String).FindNext())
82   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Input contains invalid characters.")
83   Возвращает None
86 Объявляет — static const FRegexPattern SingleNumberPattern(TEXT("^\\s*(\\d+)\\s*$"));
87 Объявляет — static const FRegexPattern RangePattern(TEXT("^\\s*(\\d+)\\s*-\\s*(\\d+)\\s*$"));
89 Объявляет — TArray<FString> Segments;
90 Объявляет — TArray<int32> Result;
91 Вызывает String.ParseIntoArray(Segments, TEXT(","), true)
92 Перебор — for (const FString& Segment : Segments)
94   Объявляет — bool bSegmentValid = false;
96   Объявляет — FRegexMatcher SingleNumberMatcher(SingleNumberPattern, Segment);
97   Если (SingleNumberMatcher.FindNext())
99     Объявляет — const int32 SingleNumber = FCString::Atoi(*SingleNumberMatcher.GetCaptureGroup(1));
100     Вызывает Result.Add(SingleNumber)
101     Записывает в bSegmentValid значение true
103   Иначе
105     Объявляет — FRegexMatcher RangeMatcher(RangePattern, Segment);
106     Если (RangeMatcher.FindNext())
108       Объявляет — const int32 RangeStart = FCString::Atoi(*RangeMatcher.GetCaptureGroup(1));
109       Объявляет — const int32 RangeEnd = FCString::Atoi(*RangeMatcher.GetCaptureGroup(2));
111       Цикл — for (int32 i = RangeStart; i <= RangeEnd; ++i)
113         Вызывает Result.Add(i)
115       Записывает в bSegmentValid значение true
119   Если (!bSegmentValid)
121     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Invalid format in segment: %ls", *Segment)
122     Возвращает None
126 Возвращает Result
```

<a id="sym-80823"></a>

## UE::NearestNeighborModel::Private::IntegersToFormattedString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 129 · function

```
FString UE::NearestNeighborModel::Private::IntegersToFormattedString(const TArray<int32> & Array)
```

AST · строки 129–164

```
131 Если (Array.Num() == 0)
132   Возвращает ""
134 Объявляет — TArray<int32> SortedArray = Array;
135 Вызывает SortedArray.Sort()
137 Объявляет — FString Result;
138 Объявляет — int32 StartRange = SortedArray[0];
139 Объявляет — int32 EndRange = SortedArray[0];
141 Цикл — for (int32 i = 1; i < SortedArray.Num(); ++i)
143   Если (SortedArray[i] == EndRange + 1)
145     Записывает в EndRange значение SortedArray[i]
147   Иначе
149     Если (StartRange == EndRange)
150       Обновляет Result операцией += с FString::Printf(TEXT("%d, "), StartRange)
151     Иначе
152       Обновляет Result операцией += с FString::Printf(TEXT("%d-%d, "), StartRange, EndRange)
154     Записывает в StartRange значение EndRange = SortedArray[i]
158 Если (StartRange == EndRange)
159   Обновляет Result операцией += с FString::FromInt(StartRange)
160 Иначе
161   Обновляет Result операцией += с FString::Printf(TEXT("%d-%d"), StartRange, EndRange)
163 Возвращает Result
```

<a id="sym-80824"></a>

## UE::NearestNeighborModel::Private::ConvertArray

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 167 · function

```
TArray<TgtT> UE::NearestNeighborModel::Private::ConvertArray(TConstArrayView<SrcT> Src)
```

AST · строки 167–176

```
169 Объявляет — TArray<TgtT> Tgt;
170 Вызывает Tgt.SetNum(Src.Num())
171 Цикл — for (int32 Index = 0; Index < Src.Num(); ++Index)
173   Записывает в Tgt[Index] значение static_cast<TgtT>(Src[Index])
175 Возвращает Tgt
```

<a id="sym-80825"></a>

## UE::NearestNeighborModel::Private::GetArchitectureString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 178 · function

```
FString UE::NearestNeighborModel::Private::GetArchitectureString(int32 InputDim,TConstArrayView<int32> HiddenLayerDims,int32 OutputDim)
```

AST · строки 178–187

```
180 Объявляет — FString HiddenLayerString;
181 Цикл — for (int32 Index = 0; Index < HiddenLayerDims.Num() - 1; ++Index)
183   Обновляет HiddenLayerString операцией += с FString::Printf(TEXT("%d, "), HiddenLayerDims[Index])
185 Обновляет HiddenLayerString операцией += с FString::FromInt(HiddenLayerDims.Last())
186 Возвращает FString::Printf(TEXT("%d [%s] %d"), InputDim, *HiddenLayerString, OutputDim)
```

<a id="sym-80826"></a>

## UE::NearestNeighborModel::Private::GetDefaultHiddenLayerDims

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 189 · function

```
TArray<int32> UE::NearestNeighborModel::Private::GetDefaultHiddenLayerDims(int32 InputDim,int32 OutputDim)
```

AST · строки 189–213

```
191 Вызывает check(InputDim > 0 && OutputDim > 0)
192 Объявляет — TArray<int32> HiddenLayerDims;
193 Если (OutputDim >= InputDim)
195   Объявляет — int32 Dim = FMath::RoundUpToPowerOfTwo(InputDim);
196   Тело цикла — do
198     Вызывает HiddenLayerDims.Add(Dim)
199     Обновляет Dim операцией *= с 2
196   Условие продолжения — (Dim < OutputDim)
202 Иначе
204   Объявляет — int32 Dim = FMath::RoundUpToPowerOfTwo(OutputDim);
205   Тело цикла — do
207     Вызывает HiddenLayerDims.Add(Dim)
208     Обновляет Dim операцией *= с 2
205   Условие продолжения — (Dim < InputDim)
210   Вызывает Algo::Reverse(HiddenLayerDims)
212 Возвращает HiddenLayerDims
```

<a id="sym-80827"></a>

## UE::NearestNeighborModel::Private::GetTimeStamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 215 · function

```
TOptional<FDateTime> UE::NearestNeighborModel::Private::GetTimeStamp(const FString & Path)
```

AST · строки 215–226

```
217 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
218 Если (PlatformFile.FileExists(*Path))
220   Возвращает PlatformFile.GetTimeStamp(*Path)
222 Иначе
224   Возвращает TOptional<FDateTime>()
```

<a id="sym-80828"></a>

## UE::NearestNeighborModel::Private::GetLatestTimeStamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 228 · function

```
TOptional<FDateTime> UE::NearestNeighborModel::Private::GetLatestTimeStamp(const TArray<FString> & Paths)
```

AST · строки 228–243

```
230 Объявляет — TOptional<FDateTime> LatestTimeStamp;
231 Перебор — for (const FString& Path : Paths)
233   Объявляет — TOptional<FDateTime> TimeStamp = GetTimeStamp(Path);
234   Если (TimeStamp.IsSet())
236     Если (!LatestTimeStamp.IsSet() || TimeStamp.GetValue() > LatestTimeStamp.GetValue())
238       Записывает в LatestTimeStamp значение TimeStamp
242 Возвращает LatestTimeStamp
```

<a id="sym-80829"></a>

## UE::NearestNeighborModel::Private::GetIncludedFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 245 · function

```
TArray<int32> UE::NearestNeighborModel::Private::GetIncludedFrames(TConstArrayView<int32> ExcludedFrames,int32 NumFrames)
```

AST · строки 245–258

```
247 Объявляет — TArray<int32> IncludedFrames;
248 Объявляет — TArray<int32> FrameMap;
249 Вызывает IncludedFrames.Reserve(NumFrames)
250 Цикл — for (int32 Frame = 0; Frame < NumFrames; Frame++)
252   Если (!ExcludedFrames.Contains(Frame))
254     Вызывает IncludedFrames.Add(Frame)
257 Возвращает IncludedFrames
```

<a id="sym-80830"></a>

## UE::NearestNeighborModel::Private::IsArrayChanged

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 260 · function

```
bool UE::NearestNeighborModel::Private::IsArrayChanged(EPropertyChangeType::Type ChangeType)
```

AST · строки 260–263

```
262 Возвращает (ChangeType & (EPropertyChangeType::ArrayAdd | EPropertyChangeType::ArrayRemove | EPropertyChangeType::ArrayClear | EPropertyChangeType::ArrayMove)) != 0
```

<a id="sym-80831"></a>

## UE::NearestNeighborModel::Private::ReadTxt

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 265 · function

```
TOptional<TArray<float>> UE::NearestNeighborModel::Private::ReadTxt(const FString & FilePath)
```

AST · строки 265–295

```
267 Объявляет — TOptional<TArray<float>> Empty;
269 Объявляет — TArray<FString> Lines;
270 Если (FFileHelper::LoadFileToStringArray(Lines, *FilePath))
272   Объявляет — TArray<float> Result;
273   Вызывает Result.Reserve(Lines.Num())
274   Перебор — for (const FString& Line : Lines)
276     Объявляет — float Value;
277     Если (Line.TrimStartAndEnd().IsNumeric())
279       Записывает в Value значение FCString::Atof(*Line)
280       Вызывает Result.Add(Value)
282     Иначе
284       Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Invalid value in file: %ls", *Line)
285       Возвращает Empty
288   Возвращает Result
290 Иначе
292   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Failed to read file: %ls", *FilePath)
293   Возвращает Empty
```

<a id="sym-80832"></a>

## UE::NearestNeighborModel::Private::GetVertexFloatAttributeNames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 298 · function

```
TArray<FName> UE::NearestNeighborModel::Private::GetVertexFloatAttributeNames(const USkeletalMesh & SkelMesh)
```

AST · строки 298–320

```
300 Объявляет — constexpr int32 LODIndex = 0;
302 Если (!SkelMesh.HasMeshDescription(LODIndex))
304   Возвращает {}
307 Объявляет — const FMeshDescription* MeshDescription = SkelMesh.GetMeshDescription(LODIndex);
309 Объявляет — const TAttributesSet<FVertexID> AttributesSet = MeshDescription->VertexAttributes();
310 Объявляет — TArray<FName> AttributeNames;
311 Вызывает AttributesSet.ForEach([&AttributeNames, &AttributesSet](const FName AttributeName, const auto AttributesRef) { const bool bIsAutoGenerated = (AttributesRef.GetFlags() & EMeshAttributeFlags::AutoGenerated) != EMeshAttributeFlags::None; if (!bIsAutoGenerated && AttributesSet.HasAttributeOfType<float>(AttributeName)) { AttributeNames.Add(AttributeName); } })
319 Возвращает AttributeNames
```

<a id="sym-80833"></a>

## UE::NearestNeighborModel::Private::GetVertexFloatAttributeNames::__anon44bbd28d0102

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 312 · function

```
UE::NearestNeighborModel::Private::GetVertexFloatAttributeNames::__anon44bbd28d0102(const FName AttributeName, const auto AttributesRef)
```

Лямбда AST · строки 312–318

```
311 Захват лямбды — [&AttributeNames, &AttributesSet]
313 Объявляет — const bool bIsAutoGenerated = (AttributesRef.GetFlags() & EMeshAttributeFlags::AutoGenerated) != EMeshAttributeFlags::None;
314 Если (!bIsAutoGenerated && AttributesSet.HasAttributeOfType<float>(AttributeName))
316   Вызывает AttributeNames.Add(AttributeName)
```

<a id="sym-80834"></a>

## IMPLEMENT_MODULE

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 324 · function

```
IMPLEMENT_MODULE(UE::NearestNeighborModel::FNearestNeighborModelModule,NearestNeighborModel) const
```

Границы Ctags · строки 324–332

```
331 Возвращает NeighborPoses
```

<a id="sym-80835"></a>

## UNearestNeighborModelSection::GetMutableNeighborPoses

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 334 · function

```
UAnimSequence * UNearestNeighborModelSection::GetMutableNeighborPoses() const
```

AST · строки 334–337

```
336 Возвращает NeighborPoses
```

<a id="sym-80836"></a>

## UNearestNeighborModelSection::GetNeighborMeshes

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 339 · function

```
const UGeometryCache * UNearestNeighborModelSection::GetNeighborMeshes() const
```

AST · строки 339–342

```
341 Возвращает NeighborMeshes
```

<a id="sym-80837"></a>

## UNearestNeighborModelSection::GetMutableNeighborMeshes

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 344 · function

```
UGeometryCache * UNearestNeighborModelSection::GetMutableNeighborMeshes() const
```

AST · строки 344–347

```
346 Возвращает NeighborMeshes
```

<a id="sym-80838"></a>

## UNearestNeighborModelSection::SetVertexMapString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 349 · function

```
void UNearestNeighborModelSection::SetVertexMapString(const FString & InString)
```

AST · строки 349–355

```
351 Записывает в VertexMapString значение InString
352 Вызывает UpdateVertexWeights()
353 Вызывает check(Model)
354 Вызывает Model->InvalidateTrainingModelOnly()
```

<a id="sym-80839"></a>

## UNearestNeighborModelSection::GetAssetNumNeighbors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 357 · function

```
int32 UNearestNeighborModelSection::GetAssetNumNeighbors() const
```

AST · строки 357–361

```
359 Объявляет — using UE::NearestNeighborModel::FHelpers;
360 Возвращает FMath::Min(FHelpers::GetNumFrames(GetNeighborPoses()), FHelpers::GetNumFrames(GetNeighborMeshes()))
```

<a id="sym-80840"></a>

## UNearestNeighborModelSection::SetBasisData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 363 · function

```
void UNearestNeighborModelSection::SetBasisData(const TArray<float> & InVertexMean,const TArray<float> & InBasis)
```

AST · строки 363–372

```
365 Объявляет — const int32 NumBasis = GetNumBasis();
366 Вызывает check(NumBasis > 0)
367 Вызывает check(InVertexMean.Num() == NumVertices * 3)
368 Вызывает check(InBasis.Num() == NumVertices * 3 * NumBasis)
369 Записывает в VertexMean значение InVertexMean
370 Записывает в Basis значение InBasis
371 Вызывает InvalidateInference()
```

<a id="sym-80841"></a>

## UNearestNeighborModelSection::SetNeighborData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 374 · function

```
void UNearestNeighborModelSection::SetNeighborData(const TArray<float> & InAssetNeighborCoeffs,const TArray<float> & InAssetNeighborOffsets)
```

AST · строки 374–384

```
376 Объявляет — const int32 NumBasis = GetNumBasis();
377 Вызывает check(NumBasis > 0)
378 Объявляет — const int32 TryNumNeighbors = InAssetNeighborCoeffs.Num() / NumBasis;
379 Вызывает check(TryNumNeighbors * NumBasis == InAssetNeighborCoeffs.Num())
380 Вызывает check(TryNumNeighbors * NumVertices * 3 == InAssetNeighborOffsets.Num())
381 Записывает в AssetNeighborCoeffs значение InAssetNeighborCoeffs
382 Записывает в AssetNeighborOffsets значение InAssetNeighborOffsets
383 Вызывает InvalidateInference()
```

<a id="sym-80842"></a>

## UNearestNeighborModelSection::GetVertexMap

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 386 · function

```
const TArray<int32> & UNearestNeighborModelSection::GetVertexMap() const
```

Границы Ctags · строки 386–389

```
388 Возвращает VertexMap
```

<a id="sym-80843"></a>

## UNearestNeighborModelSection::GetVertexWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 391 · function

```
const TArray<float> & UNearestNeighborModelSection::GetVertexWeights() const
```

Границы Ctags · строки 391–394

```
393 Возвращает VertexWeights
```

<a id="sym-80844"></a>

## UNearestNeighborModelSection::GetBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 396 · function

```
const TArray<float> & UNearestNeighborModelSection::GetBasis() const
```

Границы Ctags · строки 396–399

```
398 Возвращает Basis
```

<a id="sym-80845"></a>

## UNearestNeighborModelSection::GetVertexMean

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 401 · function

```
const TArray<float> & UNearestNeighborModelSection::GetVertexMean() const
```

Границы Ctags · строки 401–404

```
403 Возвращает VertexMean
```

<a id="sym-80846"></a>

## UNearestNeighborModelSection::GetAssetNeighborCoeffs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 406 · function

```
const TArray<float> & UNearestNeighborModelSection::GetAssetNeighborCoeffs() const
```

Границы Ctags · строки 406–409

```
408 Возвращает AssetNeighborCoeffs
```

<a id="sym-80847"></a>

## UNearestNeighborModelSection::DoesUsePCA

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 411 · function

```
bool UNearestNeighborModelSection::DoesUsePCA() const
```

AST · строки 411–414

```
413 Возвращает Model && Model->DoesUsePCA()
```

<a id="sym-80848"></a>

## UNearestNeighborModelSection::GetAssetNeighborOffsets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 416 · function

```
const TArray<float> & UNearestNeighborModelSection::GetAssetNeighborOffsets() const
```

Границы Ctags · строки 416–419

```
418 Возвращает AssetNeighborOffsets
```

<a id="sym-80849"></a>

## UNearestNeighborModelSection::GetExcludedFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 421 · function

```
const TArray<int32> & UNearestNeighborModelSection::GetExcludedFrames() const
```

Границы Ctags · строки 421–424

```
423 Возвращает ExcludedFrames
```

<a id="sym-80850"></a>

## UNearestNeighborModelSection::GetAssetNeighborIndexMap

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 426 · function

```
const TArray<int32> & UNearestNeighborModelSection::GetAssetNeighborIndexMap() const
```

Границы Ctags · строки 426–429

```
428 Возвращает AssetNeighborIndexMap
```

<a id="sym-80851"></a>

## UNearestNeighborModelSection::GetInputAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 431 · function

```
FMLDeformerGeomCacheTrainingInputAnim * UNearestNeighborModelSection::GetInputAnim() const
```

AST · строки 431–440

```
433 Если (!InputAnim.IsValid())
435   Записывает в InputAnim значение MakeUnique<FMLDeformerGeomCacheTrainingInputAnim>()
437 Вызывает InputAnim->SetAnimSequence(NeighborPoses)
438 Вызывает InputAnim->SetGeometryCache(NeighborMeshes)
439 Возвращает InputAnim.Get()
```

<a id="sym-80852"></a>

## UNearestNeighborModelSection::UpdateRuntimeNeighbors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 442 · function

```
bool UNearestNeighborModelSection::UpdateRuntimeNeighbors()
```

AST · строки 442–470

```
444 Объявляет — const int32 NumBasis = GetNumBasis();
445 Если (NumBasis <= 0)
447   Возвращает false
449 Объявляет — const int32 AssetNumNeighbors = AssetNeighborCoeffs.Num() / NumBasis;
450 Если (AssetNumNeighbors * NumBasis != AssetNeighborCoeffs.Num())
452   Возвращает false
454 Объявляет — const TArray<int32> IncludedFrames = UE::NearestNeighborModel::Private::GetIncludedFrames(ExcludedFrames, AssetNumNeighbors);
455 Записывает в RuntimeNumNeighbors значение IncludedFrames.Num()
456 Если (RuntimeNumNeighbors <= 0)
458   Возвращает true
460 Вызывает RuntimeNeighborCoeffs.Reset()
461 Вызывает RuntimeNeighborCoeffs.Reserve(RuntimeNumNeighbors * NumBasis)
462 Цикл — for (int32 Index = 0; Index < IncludedFrames.Num(); ++Index)
464   Объявляет — const int32 Frame = IncludedFrames[Index];
465   Объявляет — TConstArrayView<float> AssetCoeffs(AssetNeighborCoeffs.GetData() + Frame * NumBasis, NumBasis);
466   Вызывает Algo::Copy(AssetCoeffs, RuntimeNeighborCoeffs)
468 Записывает в AssetNeighborIndexMap значение IncludedFrames
469 Возвращает true
```

<a id="sym-80853"></a>

## UNearestNeighborModelSection::GetRuntimeNeighborOffsets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 472 · function

```
bool UNearestNeighborModelSection::GetRuntimeNeighborOffsets(TArray<float> & OutNeighborOffsets) const
```

AST · строки 472–491

```
474 Если (!IsReadyForInference())
476   Возвращает false
478 Объявляет — const int32 AssetNumNeighbors = GetAssetNumNeighbors();
479 Вызывает check(AssetNumNeighbors * NumVertices * 3 == AssetNeighborOffsets.Num())
480 Вызывает OutNeighborOffsets.Reset()
481 Вызывает OutNeighborOffsets.Reserve(RuntimeNumNeighbors * NumVertices * 3)
482 Объявляет — const TArray<int32> IncludedFrames = UE::NearestNeighborModel::Private::GetIncludedFrames(ExcludedFrames, AssetNumNeighbors);
483 Вызывает check(IncludedFrames.Num() == RuntimeNumNeighbors)
484 Цикл — for (int32 Index = 0; Index < IncludedFrames.Num(); ++Index)
486   Объявляет — const int32 Frame = IncludedFrames[Index];
487   Объявляет — TConstArrayView<float> AssetOffsets(AssetNeighborOffsets.GetData() + Frame * NumVertices * 3, NumVertices * 3);
488   Вызывает Algo::Copy(AssetOffsets, OutNeighborOffsets)
490 Возвращает true
```

<a id="sym-80854"></a>

## UNearestNeighborModelSection::GetNumBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 494 · function

```
int32 UNearestNeighborModelSection::GetNumBasis() const
```

AST · строки 494–497

```
496 Возвращает NumPCACoeffs
```

<a id="sym-80855"></a>

## UNearestNeighborModelSection::GetNumVertices

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 499 · function

```
int32 UNearestNeighborModelSection::GetNumVertices() const
```

AST · строки 499–502

```
501 Возвращает NumVertices
```

<a id="sym-80856"></a>

## UNearestNeighborModelSection::GetRuntimeNumNeighbors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 504 · function

```
int32 UNearestNeighborModelSection::GetRuntimeNumNeighbors() const
```

AST · строки 504–507

```
506 Возвращает RuntimeNumNeighbors
```

<a id="sym-80857"></a>

## UNearestNeighborModelSection::GetNeighborCoeffs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 509 · function

```
const TArray<float> & UNearestNeighborModelSection::GetNeighborCoeffs() const
```

Границы Ctags · строки 509–512

```
511 Возвращает RuntimeNeighborCoeffs
```

<a id="sym-80858"></a>

## UNearestNeighborModelSection::IsReadyForTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 514 · function

```
bool UNearestNeighborModelSection::IsReadyForTraining() const
```

AST · строки 514–517

```
516 Возвращает bIsReadyForTraining
```

<a id="sym-80859"></a>

## UNearestNeighborModelSection::IsReadyForInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 519 · function

```
bool UNearestNeighborModelSection::IsReadyForInference() const
```

AST · строки 519–522

```
521 Возвращает bIsReadyForInference
```

<a id="sym-80860"></a>

## UNearestNeighborModelSection::UpdateForTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 525 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModelSection::UpdateForTraining()
```

AST · строки 525–544

```
527 Если (bIsReadyForTraining)
529   Возвращает EOpFlag::Success
531 Если (!GetModel())
533   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "The parent is not a NearestNeighborModel.")
534   Возвращает EOpFlag::Error
537 Объявляет — EOpFlag Result = UpdateVertexWeights();
538 Объявляет — using namespace UE::NearestNeighborModel;
539 Если (!OpFlag::HasError(Result))
541   Записывает в bIsReadyForTraining значение true
543 Возвращает Result
```

<a id="sym-80861"></a>

## UNearestNeighborModelSection::UpdateForInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 546 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModelSection::UpdateForInference()
```

AST · строки 546–583

```
548 Если (bIsReadyForInference)
550   Возвращает EOpFlag::Success
553 Объявляет — EOpFlag Result = EOpFlag::Success;
554 Если (!IsReadyForTraining())
556   Обновляет Result операцией |= с UpdateForTraining()
558 Объявляет — using namespace UE::NearestNeighborModel;
559 Если (OpFlag::HasError(Result))
561   Возвращает Result
564 Если (!IsBasisValid())
566   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Basis is invalid. Please re-train your model")
567   Вызывает ResetBasisData()
568   Возвращает EOpFlag::Error
570 Если (!UpdateRuntimeNeighbors())
572   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Failed to update runtime neighbors.")
573   Возвращает EOpFlag::Error
575 Если (!IsNearestNeighborValid())
577   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Nearest neighbor data is invalid. Please re-train your model to update basis data or re-update your model to update nearest neighbor data.")
578   Вызывает ResetNearestNeighborData()
579   Возвращает EOpFlag::Error
581 Записывает в bIsReadyForInference значение true
582 Возвращает Result
```

<a id="sym-80862"></a>

## UNearestNeighborModelSection::InvalidateTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 585 · function

```
void UNearestNeighborModelSection::InvalidateTraining()
```

AST · строки 585–592

```
587 Записывает в bIsReadyForTraining значение bIsReadyForInference = false
588 Если (Model)
590   Вызывает Model->InvalidateTrainingModelOnly()
```

<a id="sym-80863"></a>

## UNearestNeighborModelSection::InvalidateInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 594 · function

```
void UNearestNeighborModelSection::InvalidateInference()
```

AST · строки 594–601

```
596 Записывает в bIsReadyForInference значение false
597 Если (Model)
599   Вызывает Model->InvalidateInferenceModelOnly()
```

<a id="sym-80864"></a>

## UNearestNeighborModelSection::SetModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 603 · function

```
void UNearestNeighborModelSection::SetModel(UNearestNeighborModel * InModel)
```

AST · строки 603–610

```
605 Если (Model != InModel)
607   Записывает в Model значение InModel
608   Вызывает Reset()
```

<a id="sym-80865"></a>

## UNearestNeighborModelSection::GetModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 612 · function

```
const UNearestNeighborModel * UNearestNeighborModelSection::GetModel() const
```

AST · строки 612–615

```
614 Возвращает Model
```

<a id="sym-80866"></a>

## UNearestNeighborModelSection::GetWeightMapCreationMethod

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 617 · function

```
ENearestNeighborModelSectionWeightMapCreationMethod UNearestNeighborModelSection::GetWeightMapCreationMethod() const
```

AST · строки 617–620

```
619 Возвращает WeightMapCreationMethod
```

<a id="sym-80867"></a>

## UNearestNeighborModelSection::GetBoneNamesString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 622 · function

```
FString UNearestNeighborModelSection::GetBoneNamesString() const
```

AST · строки 622–635

```
624 Объявляет — FString Result;
625 Если (BoneNames.IsEmpty())
627   Возвращает TEXT("None")
629 Цикл — for (int32 Index = 0; Index < BoneNames.Num() - 1; ++Index)
631   Обновляет Result операцией += с BoneNames[Index].ToString() + TEXT(", ")
633 Обновляет Result операцией += с BoneNames.Last().ToString()
634 Возвращает Result
```

<a id="sym-80868"></a>

## UNearestNeighborModelSection::GetBoneNames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 637 · function

```
const TArray<FName> & UNearestNeighborModelSection::GetBoneNames() const
```

Границы Ctags · строки 637–640

```
639 Возвращает BoneNames
```

<a id="sym-80869"></a>

## UNearestNeighborModelSection::SetBoneNames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 642 · function

```
void UNearestNeighborModelSection::SetBoneNames(const TArray<FName> & InBoneNames)
```

AST · строки 642–647

```
644 Записывает в BoneNames значение InBoneNames
645 Вызывает InvalidateTraining()
646 Вызывает UpdateVertexWeights()
```

<a id="sym-80870"></a>

## UNearestNeighborModelSection::GetExternalTxtFile

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 649 · function

```
FString UNearestNeighborModelSection::GetExternalTxtFile() const
```

AST · строки 649–652

```
651 Возвращает ExternalTxtFile
```

<a id="sym-80871"></a>

## UNearestNeighborModelSection::SetExternalTxtFile

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 654 · function

```
void UNearestNeighborModelSection::SetExternalTxtFile(const FString & InFile)
```

AST · строки 654–659

```
656 Записывает в ExternalTxtFile значение InFile
657 Вызывает InvalidateTraining()
658 Вызывает UpdateVertexWeights()
```

<a id="sym-80872"></a>

## UNearestNeighborModelSection::PostEditChangeProperty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 661 · function

```
void UNearestNeighborModelSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 661–704

```
663 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
664 Если (!Property)
666   Завершает вызов без значения
668 Если (!Model)
670   Завершает вызов без значения
672 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, NumPCACoeffs))
674   Вызывает Model->UpdateNetworkOutputDim()
675   Вызывает InvalidateTraining()
677 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, WeightMapCreationMethod) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, VertexMapString) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, AttributeName))
681   Вызывает InvalidateTraining()
682   Вызывает UpdateVertexWeights()
684 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, NeighborPoses))
686   Если (NeighborPoses)
688     Вызывает InvalidateInference()
691 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, NeighborMeshes))
693   Если (NeighborMeshes)
695     Вызывает InvalidateInference()
698 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNearestNeighborModelSection, ExcludedFrames))
700   Вызывает InvalidateInference()
702 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
703 Вызывает Model->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-80873"></a>

## UNearestNeighborModelSection::SetNumBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 706 · function

```
void UNearestNeighborModelSection::SetNumBasis(const int32 InNumBasis)
```

AST · строки 706–710

```
708 Записывает в NumPCACoeffs значение InNumBasis
709 Вызывает InvalidateTraining()
```

<a id="sym-80874"></a>

## UNearestNeighborModelSection::GetMeshIndex

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 712 · function

```
int32 UNearestNeighborModelSection::GetMeshIndex() const
```

AST · строки 712–715

```
714 Возвращает MeshIndex
```

<a id="sym-80875"></a>

## UNearestNeighborModelSection::SetMeshIndex

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 717 · function

```
void UNearestNeighborModelSection::SetMeshIndex(int32 Index)
```

AST · строки 717–722

```
719 Записывает в MeshIndex значение Index
720 Вызывает check(Model)
721 Вызывает Model->InvalidateTrainingModelOnly()
```

<a id="sym-80876"></a>

## UNearestNeighborModelSection::IsBasisValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 724 · function

```
bool UNearestNeighborModelSection::IsBasisValid() const
```

AST · строки 724–727

```
726 Возвращает VertexMean.Num() == NumVertices * 3 && Basis.Num() == NumVertices * 3 * GetNumBasis()
```

<a id="sym-80877"></a>

## UNearestNeighborModelSection::IsBasisEmpty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 729 · function

```
bool UNearestNeighborModelSection::IsBasisEmpty() const
```

AST · строки 729–732

```
731 Возвращает VertexMean.IsEmpty() && Basis.IsEmpty()
```

<a id="sym-80878"></a>

## UNearestNeighborModelSection::ResetBasisData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 734 · function

```
void UNearestNeighborModelSection::ResetBasisData()
```

AST · строки 734–738

```
736 Вызывает VertexMean.Reset()
737 Вызывает Basis.Reset()
```

<a id="sym-80879"></a>

## UNearestNeighborModelSection::IsNearestNeighborValid

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 740 · function

```
bool UNearestNeighborModelSection::IsNearestNeighborValid() const
```

AST · строки 740–744

```
742 Возвращает IsNearestNeighborEmpty() || (RuntimeNeighborCoeffs.Num() == RuntimeNumNeighbors * GetNumBasis() && NumVertices > 0)
```

<a id="sym-80880"></a>

## UNearestNeighborModelSection::IsNearestNeighborEmpty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 746 · function

```
bool UNearestNeighborModelSection::IsNearestNeighborEmpty() const
```

AST · строки 746–749

```
748 Возвращает RuntimeNumNeighbors == 0 && RuntimeNeighborCoeffs.IsEmpty()
```

<a id="sym-80881"></a>

## UNearestNeighborModelSection::Reset

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 751 · function

```
void UNearestNeighborModelSection::Reset()
```

AST · строки 751–760

```
753 Записывает в NumVertices значение 0
754 Записывает в RuntimeNumNeighbors значение 0
755 Вызывает VertexMap.Reset()
756 Вызывает ResetBasisData()
757 Вызывает ResetNearestNeighborData()
758 Записывает в bIsReadyForTraining значение false
759 Записывает в bIsReadyForInference значение false
```

<a id="sym-80882"></a>

## UNearestNeighborModelSection::ResetNearestNeighborData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 762 · function

```
void UNearestNeighborModelSection::ResetNearestNeighborData()
```

AST · строки 762–769

```
764 Вызывает AssetNeighborCoeffs.Reset()
765 Вызывает AssetNeighborOffsets.Reset()
766 Вызывает AssetNeighborIndexMap.Reset()
767 Записывает в RuntimeNumNeighbors значение 0
768 Вызывает RuntimeNeighborCoeffs.Reset()
```

<a id="sym-80883"></a>

## UNearestNeighborModelSection::UpdateVertexWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 771 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModelSection::UpdateVertexWeights()
```

AST · строки 771–814

```
773 Объявляет — EOpFlag Result = EOpFlag::Error;
774 Если (WeightMapCreationMethod == ENearestNeighborModelSectionWeightMapCreationMethod::FromText)
776   Записывает в Result значение UpdateVertexWeightsFromText()
778 Иначе
778   Если (WeightMapCreationMethod == ENearestNeighborModelSectionWeightMapCreationMethod::SelectedBones)
780     Записывает в Result значение UpdateVertexWeightsSelectedBones()
782   Иначе
782     Если (WeightMapCreationMethod == ENearestNeighborModelSectionWeightMapCreationMethod::VertexAttributes)
784       Записывает в Result значение UpdateVertexWeightsVertexAttributes()
786     Иначе
786       Если (WeightMapCreationMethod == ENearestNeighborModelSectionWeightMapCreationMethod::ExternalTxt)
788         Записывает в Result значение UpdateVertexWeightsExternalTxt()
790       Иначе
792         Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Invalid WeightMapCreationMethod.")
794 Объявляет — using namespace UE::NearestNeighborModel;
795 Если (OpFlag::HasError(Result))
797   Вызывает VertexMap.Reset()
798   Вызывает VertexWeights.Reset()
799   Возвращает Result
802 Записывает в NumVertices значение VertexMap.Num()
803 Вызывает check(VertexWeights.Num() == NumVertices)
805 Если (DoesUsePCA())
807   Если (NumVertices <= GetNumBasis())
809     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "NumVertices %d needs to be larger than NumBasis %d.", NumVertices, GetNumBasis())
810     Обновляет Result операцией |= с EOpFlag::Error
813 Возвращает Result
```

<a id="sym-80884"></a>

## UNearestNeighborModelSection::UpdateVertexWeightsFromText

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 816 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModelSection::UpdateVertexWeightsFromText()
```

AST · строки 816–863

```
818 Объявляет — using namespace UE::NearestNeighborModel;
819 Если (!GetModel())
821   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "NearestNeighborModel is invalid.")
822   Возвращает EOpFlag::Error
824 Объявляет — const USkeletalMesh* const SkeletalMesh = GetModel()->GetSkeletalMesh();
825 Если (!SkeletalMesh)
827   Возвращает EOpFlag::Error
829 Если (!SkeletalMesh->GetImportedModel())
831   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "SkeletalMesh has no imported model.")
832   Возвращает EOpFlag::Error
834 Объявляет — constexpr int32 LODIndex = 0;
835 Если (!SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
837   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "SkeletalMesh has no LODModel.")
838   Возвращает EOpFlag::Error
840 Объявляет — const FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
842 Объявляет — using namespace Private;
843 Объявляет — TOptional<TArray<int32>> VertexMapOpt = ParseIntegers(VertexMapString);
844 Если (VertexMapOpt.IsSet())
846   Записывает в VertexMap значение MoveTemp(VertexMapOpt.GetValue())
848   Если (const int32 MaxIndex = FMath::Max(VertexMap); MaxIndex >= SkeletalMesh->GetNumImportedVertices())
850     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "MaxIndex %d is invalid, SkeletalMesh has %d vertices.", MaxIndex, SkeletalMesh->GetNumImportedVertices())
851     Вызывает VertexMap.Reset()
852     Возвращает EOpFlag::Error
854   Вызывает VertexWeights.Init(1, VertexMap.Num())
856 Иначе
858   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "VertexMapString is invalid.")
859   Возвращает EOpFlag::Error
862 Возвращает EOpFlag::Success
```

<a id="sym-80885"></a>

## UNearestNeighborModelSection::UpdateVertexWeightsSelectedBones

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 865 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModelSection::UpdateVertexWeightsSelectedBones()
```

AST · строки 865–950

```
867 Объявляет — using namespace UE::NearestNeighborModel;
868 Если (!GetModel())
870   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "NearestNeighborModel is invalid.")
871   Возвращает EOpFlag::Error
873 Объявляет — const USkeletalMesh* const SkeletalMesh = GetModel()->GetSkeletalMesh();
874 Если (!SkeletalMesh)
876   Возвращает EOpFlag::Error
878 Если (!SkeletalMesh->GetImportedModel())
880   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "SkeletalMesh has no imported model.")
881   Возвращает EOpFlag::Error
883 Объявляет — constexpr int32 LODIndex = 0;
884 Если (!SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
886   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "SkeletalMesh has no LODModel.")
887   Возвращает EOpFlag::Error
889 Объявляет — const FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
890 Объявляет — TArray<int32> BoneIndices;
891 Вызывает BoneIndices.Reserve(BoneNames.Num())
892 Перебор — for (const FName& BoneName : BoneNames)
894   Объявляет — const int32 BoneIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(BoneName);
895   Если (BoneIndex == INDEX_NONE)
897     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Bone %ls does not exist in SkeletalMesh.", *BoneName.ToString())
898     Возвращает EOpFlag::Error
900   Вызывает BoneIndices.Add(BoneIndex)
902 Объявляет — const int32 NumImportedVertices = SkeletalMesh->GetNumImportedVertices();
903 Объявляет — TArray<float> Weights;
904 Вызывает Weights.SetNumZeroed(NumImportedVertices)
905 Объявляет — const TArray<FSkelMeshSection>& Sections = LODModel.Sections;
906 Перебор — for (const FSkelMeshSection& Section : Sections)
908   Если (Section.SoftVertices.Num() != Section.NumVertices)
910     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Section %d has invalid soft vertices.", Section.MaterialIndex)
911     Возвращает EOpFlag::Error
913   Цикл — for (int32 VertexIndex = 0; VertexIndex < Section.NumVertices; ++VertexIndex)
915     Объявляет — const FSoftSkinVertex& SoftVertex = Section.SoftVertices[VertexIndex];
916     Объявляет — const int32 ImportedIndex = LODModel.MeshToImportVertexMap[Section.BaseVertexIndex + VertexIndex];
917     Если (Weights[ImportedIndex] > 0)
919       Переходит к следующей итерации — continue;
921     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
923       Объявляет — const uint16 WeightByte = SoftVertex.InfluenceWeights[InfluenceIndex];
924       Если (WeightByte == 0)
926         Выходит из ближайшего цикла или switch — break;
928       Объявляет — const int32 BoneIndex = Section.BoneMap[SoftVertex.InfluenceBones[InfluenceIndex]];
929       Если (BoneIndices.Contains(BoneIndex))
931         Объявляет — const float Weight = static_cast<float>(WeightByte) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
932         Обновляет Weights[ImportedIndex] операцией += с Weight
937 Вызывает VertexMap.Reset()
938 Вызывает VertexMap.Reserve(NumImportedVertices)
939 Вызывает VertexWeights.Reset()
940 Вызывает VertexWeights.Reserve(NumImportedVertices)
941 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumImportedVertices; ++VertexIndex)
943   Если (Weights[VertexIndex] > 0)
945     Вызывает VertexMap.Add(VertexIndex)
946     Вызывает VertexWeights.Add(Weights[VertexIndex])
949 Возвращает EOpFlag::Success
```

<a id="sym-80886"></a>

## UNearestNeighborModelSection::UpdateVertexWeightsVertexAttributes

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 952 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModelSection::UpdateVertexWeightsVertexAttributes()
```

AST · строки 952–1010

```
954 Объявляет — using namespace UE::NearestNeighborModel;
955 Если (!GetModel())
957   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "NearestNeighborModel is invalid.")
958   Возвращает EOpFlag::Error
960 Объявляет — const USkeletalMesh* const SkeletalMesh = GetModel()->GetSkeletalMesh();
961 Если (!SkeletalMesh)
963   Возвращает EOpFlag::Error
966 Если (!SkeletalMesh->GetImportedModel())
968   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "SkeletalMesh has no imported model.")
969   Возвращает EOpFlag::Error
971 Объявляет — constexpr int32 LODIndex = 0;
972 Если (!SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
974   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "SkeletalMesh has no LODModel at LOD 0.")
975   Возвращает EOpFlag::Error
977 Если (!SkeletalMesh->HasMeshDescription(LODIndex))
979   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "SkeletalMesh has no Mesh Description at LOD 0.")
980   Возвращает EOpFlag::Error
982 Объявляет — const FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
984 Объявляет — const FMeshDescription* MeshDescription = SkeletalMesh->GetMeshDescription(LODIndex);
985 Объявляет — const TAttributesSet<FVertexID> AttributesSet = MeshDescription->VertexAttributes();
986 Если (!AttributesSet.HasAttributeOfType<float>(AttributeName))
988   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "There is no float attribute %ls in SkeletalMesh.", *AttributeName.ToString())
989   Возвращает EOpFlag::Error
991 Объявляет — TVertexAttributesConstRef<float> AttributesRef = AttributesSet.GetAttributesRef<float>(AttributeName);
993 Объявляет — const int32 NumImportedVertices = SkeletalMesh->GetNumImportedVertices();
994 Вызывает VertexMap.Reset()
995 Вызывает VertexMap.Reserve(NumImportedVertices)
996 Вызывает VertexWeights.Reset()
997 Вызывает VertexWeights.Reserve(NumImportedVertices)
998 Перебор — for (const FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
1000   Объявляет — const float Value = AttributesRef[VertexID];
1001   Если (Value > 0)
1003     Объявляет — const int32 Index = LODModel.MeshToImportVertexMap[VertexID.GetValue()];
1004     Вызывает VertexMap.Add(VertexID.GetValue())
1005     Вызывает VertexWeights.Add(Value)
1009 Возвращает EOpFlag::Success
```

<a id="sym-80887"></a>

## UNearestNeighborModelSection::UpdateVertexWeightsExternalTxt

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1012 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModelSection::UpdateVertexWeightsExternalTxt()
```

AST · строки 1012–1061

```
1014 Объявляет — using namespace UE::NearestNeighborModel;
1015 Если (!GetModel())
1017   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "NearestNeighborModel is invalid.")
1018   Возвращает EOpFlag::Error
1020 Объявляет — const USkeletalMesh* const SkeletalMesh = GetModel()->GetSkeletalMesh();
1021 Если (!SkeletalMesh)
1023   Возвращает EOpFlag::Error
1025 Если (!GetModel())
1027   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "NearestNeighborModel is invalid.")
1028   Возвращает EOpFlag::Error
1031 Объявляет — const int32 NumBaseMeshVerts = Model->GetNumBaseMeshVerts();
1032 Если (NumBaseMeshVerts <= 0)
1034   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "SkeletalMesh has no vertices.")
1035   Возвращает EOpFlag::Error
1038 Объявляет — using Private::ReadTxt;
1039 Объявляет — TOptional<TArray<float>> WeightsOpt = ReadTxt(ExternalTxtFile);
1040 Если (!WeightsOpt.IsSet())
1042   Возвращает EOpFlag::Error
1044 Объявляет — const TArray<float>& Weights = WeightsOpt.GetValue();
1045 Если (Weights.Num() != NumBaseMeshVerts)
1047   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Number of weights %d does not match number of vertices %d.", Weights.Num(), NumBaseMeshVerts)
1048   Возвращает EOpFlag::Error
1050 Вызывает VertexMap.Reset()
1051 Вызывает VertexWeights.Reset()
1052 Цикл — for (int32 Index = 0; Index < Weights.Num(); ++Index)
1054   Если (Weights[Index] > 0)
1056     Вызывает VertexMap.Add(Index)
1057     Вызывает VertexWeights.Add(Weights[Index])
1060 Возвращает EOpFlag::Success
```

<a id="sym-80888"></a>

## UNearestNeighborModelSection::NormalizeVertexWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1063 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModelSection::NormalizeVertexWeights()
```

AST · строки 1063–1086

```
1065 Если (!Model)
1067   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "NearestNeighborModel in Section is invalid")
1068   Возвращает EOpFlag::Error
1070 Объявляет — const TArray<float>& WeightSum = Model->GetVertexWeightSum();
1071 Если (WeightSum.Num() != Model->GetNumBaseMeshVerts())
1073   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "VertexWeightSum is not initialized. Call UNearestNeighborModel::UpdateForTraining() instead.")
1074   Возвращает EOpFlag::Error
1076 Цикл — for (int32 Index = 0; Index < VertexWeights.Num(); ++Index)
1078   Объявляет — const int32 VertexIndex = VertexMap[Index];
1079   Объявляет — const float Sum = WeightSum[VertexIndex];
1080   Если (Sum > 1)
1082     Обновляет VertexWeights[Index] операцией /= с Sum
1085 Возвращает EOpFlag::Success
```

<a id="sym-80889"></a>

## UNearestNeighborModel::UpdateVersion

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1088 · function

```
void UNearestNeighborModel::UpdateVersion()
```

AST · строки 1088–1092

```
1090 Объявляет — using UE::NearestNeighborModel::FNearestNeighborModelCustomVersion;
1091 Записывает в Version значение FNearestNeighborModelCustomVersion::LatestVersion
```

<a id="sym-80890"></a>

## UNearestNeighborModelSection::GetVertexAttributeNames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1094 · function

```
TArray<FName> UNearestNeighborModelSection::GetVertexAttributeNames() const
```

AST · строки 1094–1108

```
1096 Если (!Model)
1098   Возвращает {}
1100 Объявляет — const USkeletalMesh* const SkeletalMesh = Model->GetSkeletalMesh();
1101 Если (!SkeletalMesh)
1103   Возвращает {}
1106 Объявляет — using UE::NearestNeighborModel::Private::GetVertexFloatAttributeNames;
1107 Возвращает GetVertexFloatAttributeNames(*SkeletalMesh)
```

<a id="sym-80891"></a>

## UNearestNeighborModel::UNearestNeighborModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1112 · function

```
UNearestNeighborModel::UNearestNeighborModel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1112–1122

```
1113 Инициализирует — : Super(ObjectInitializer)
1115 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1116   Вызывает SetVizSettings(ObjectInitializer.CreateEditorOnlyDefaultSubobject<UNearestNeighborModelVizSettings>(this, TEXT("VizSettings")))
1119   Вызывает HiddenLayerDims.Add(128)
1120   Вызывает HiddenLayerDims.Add(128)
```

<a id="sym-80892"></a>

## UNearestNeighborModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1124 · function

```
void UNearestNeighborModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 1124–1141

```
1126 Вызывает Super::GetAssetRegistryTags(Context)
1128 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1129   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.NumIterations", FString::FromInt(NumIterations), FAssetRegistryTag::TT_Numerical))
1130   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.BatchSize", FString::FromInt(BatchSize), FAssetRegistryTag::TT_Numerical))
1131   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.NumHiddenLayers", FString::FromInt(HiddenLayerDims.Num()), FAssetRegistryTag::TT_Numerical))
1132   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.LearningRate", FString::Printf(TEXT("%f"), LearningRate), FAssetRegistryTag::TT_Numerical))
1133   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.EarlyStopEpochs", FString::FromInt(EarlyStopEpochs), FAssetRegistryTag::TT_Numerical))
1134   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.UseDualQuaternions", bUseDualQuaternionDeltas ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1137 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.DecayFactor", FString::Printf(TEXT("%f"), DecayFactor), FAssetRegistryTag::TT_Numerical))
1138 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.NearestNeighborOffsetWeight", FString::Printf(TEXT("%f"), NearestNeighborOffsetWeight), FAssetRegistryTag::TT_Numerical))
1139 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.UseRBF", bUseRBF ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1140 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NearestNeighborModel.RBFSigma", FString::Printf(TEXT("%f"), RBFSigma), FAssetRegistryTag::TT_Numerical))
```

<a id="sym-80893"></a>

## UNearestNeighborModel::PostEditChangeProperty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1144 · function

```
void UNearestNeighborModel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1144–1210

```
1146 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
1147 Если (!Property)
1149   Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1150   Завершает вызов без значения
1152 Если (Property->GetFName() == UMLDeformerModel::GetSkeletalMeshPropertyName() || Property->GetFName() == UMLDeformerModel::GetAlignmentTransformPropertyName() || Property->GetFName() == UMLDeformerModel::GetBoneIncludeListPropertyName() || Property->GetFName() == UMLDeformerModel::GetCurveIncludeListPropertyName() || Property->GetFName() == UMLDeformerModel::GetMaxTrainingFramesPropertyName() || Property->GetFName() == UNearestNeighborModel::GetHiddenLayerDimsPropertyName() || Property->GetFName() == UNearestNeighborModel::GetNumIterationsPropertyName() || Property->GetFName() == UNearestNeighborModel::GetBatchSizePropertyName() || Property->GetFName() == UNearestNeighborModel::GetLearningRatePropertyName() || Property->GetFName() == UNearestNeighborModel::GetEarlyStopEpochsPropertyName())
1163   Вызывает InvalidateTraining()
1166 Если (Property->GetFName() == UNearestNeighborModel::GetBoneIncludeListPropertyName() || Property->GetFName() == UNearestNeighborModel::GetCurveIncludeListPropertyName())
1169   Вызывает UpdateNetworkInputDim()
1171 Если (Property->GetFName() == UNearestNeighborModel::GetSectionsPropertyName())
1173   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd)
1175     Объявляет — const int32 NewIndex = PropertyChangedEvent.GetArrayIndex(UNearestNeighborModel::GetSectionsPropertyName().ToString());
1176     Объявляет — FSection* const Section = OnSectionAdded(NewIndex);
1177     Вызывает check(Section)
1179     Объявляет — FString MapString;
1180     Если (GetSkeletalMesh())
1182       Объявляет — const TArray<FInt32Range> Ranges = GetMeshVertRanges(*GetSkeletalMesh());
1183       Объявляет — const int32 MeshIndex = Section->GetMeshIndex();
1184       Если (Ranges.IsValidIndex(MeshIndex))
1186         Записывает в MapString значение FString::Printf(TEXT("%d-%d"), Ranges[MeshIndex].GetLowerBoundValue(), Ranges[MeshIndex].GetUpperBoundValue() - 1)
1189     Вызывает Section->SetVertexMapString(MapString)
1191   Если (UE::NearestNeighborModel::Private::IsArrayChanged(PropertyChangedEvent.ChangeType))
1193     Вызывает InvalidateTrainingModelOnly()
1194     Вызывает UpdateNetworkOutputDim()
1197 Если (Property->GetFName() == UNearestNeighborModel::GetUsePCAPropertyName() || Property->GetFName() == UNearestNeighborModel::GetNumBasisPerSectionPropertyName())
1200   Вызывает UpdateSectionNumBasis()
1201   Вызывает UpdateNetworkOutputDim()
1202   Вызывает InvalidateTraining()
1204 Если (Property->GetFName() == UNearestNeighborModel::GetUseFileCachePropertyName() || Property->GetFName() == UNearestNeighborModel::GetFileCacheDirectoryPropertyName())
1207   Вызывает UpdateFileCache()
1209 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-80894"></a>

## UNearestNeighborModel::PostEditChangeChainProperty

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1212 · function

```
void UNearestNeighborModel::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 1212–1248

```
1214 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
1215 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
1216 Если (!Property)
1218   Завершает вызов без значения
1220 Объявляет — const FProperty* MemberProperty = PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue();
1221 Если (!MemberProperty)
1223   Завершает вызов без значения
1226 Объявляет — const FString MemberPropertyName = MemberProperty->GetName();
1227 Если (MemberPropertyName == TEXT("TrainingInputAnims"))
1229   Объявляет — bool bInvalidate = true;
1230   Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(MemberPropertyName);
1231   Объявляет — const TArray<FMLDeformerGeomCacheTrainingInputAnim> InputAnims = GetTrainingInputAnims();
1232   Если (ArrayIndex >= 0 && ArrayIndex < InputAnims.Num())
1234     Если (Property->GetFName() == FMLDeformerTrainingInputAnim::GetAnimSequencePropertyName() && !InputAnims[ArrayIndex].GetAnimSequence())
1236       Записывает в bInvalidate значение false
1238     Если (Property->GetFName() == FMLDeformerGeomCacheTrainingInputAnim::GetGeomCachePropertyName() && !InputAnims[ArrayIndex].GetGeometryCache())
1240       Записывает в bInvalidate значение false
1243   Если (bInvalidate)
1245     Вызывает InvalidateTraining()
```

<a id="sym-80895"></a>

## UNearestNeighborModel::FinalizeMorphTargets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1250 · function

```
void UNearestNeighborModel::FinalizeMorphTargets()
```

AST · строки 1250–1257

```
1252 Перебор — for(FSection* Section : Sections)
1254   Вызывает Section->FinalizeMorphTargets()
1256 Вызывает Super::FinalizeMorphTargets()
```

<a id="sym-80896"></a>

## UNearestNeighborModel::CreateInputInfo

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1260 · function

```
UMLDeformerInputInfo * UNearestNeighborModel::CreateInputInfo()
```

AST · строки 1260–1263

```
1262 Возвращает NewObject<UNearestNeighborModelInputInfo>(this, NAME_None, RF_Transactional)
```

<a id="sym-80897"></a>

## UNearestNeighborModel::GetDisplayName

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1265 · function

```
FString UNearestNeighborModel::GetDisplayName() const
```

AST · строки 1265–1268

```
1267 Возвращает "Nearest Neighbor Model"
```

<a id="sym-80898"></a>

## UNearestNeighborModel::IsTrained

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1270 · function

```
bool UNearestNeighborModel::IsTrained() const
```

AST · строки 1270–1273

```
1272 Возвращает GetOptimizedNetwork() != nullptr
```

<a id="sym-80899"></a>

## UNearestNeighborModel::GetDefaultDeformerGraphAssetPath

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1275 · function

```
FString UNearestNeighborModel::GetDefaultDeformerGraphAssetPath() const
```

AST · строки 1275–1285

```
1277 Если (bUseDualQuaternionDeltas)
1279   Возвращает TEXT("/NearestNeighborModel/Deformers/DG_DQ_RecomputeNormals.DG_DQ_RecomputeNormals")
1281 Иначе
1283   Возвращает TEXT("/DeformerGraph/Deformers/DG_LinearBlendSkin_Morph_Cloth_RecomputeNormals.DG_LinearBlendSkin_Morph_Cloth_RecomputeNormals")
```

<a id="sym-80900"></a>

## UNearestNeighborModel::CreateModelInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1287 · function

```
UMLDeformerModelInstance * UNearestNeighborModel::CreateModelInstance(UMLDeformerComponent * Component)
```

AST · строки 1287–1290

```
1289 Возвращает NewObject<UNearestNeighborModelInstance>(Component)
```

<a id="sym-80901"></a>

## UNearestNeighborModel::Serialize

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1292 · function

```
void UNearestNeighborModel::Serialize(FArchive & Archive)
```

AST · строки 1292–1301

```
1294 Вызывает Super::Serialize(Archive)
1295 Объявляет — using UE::NearestNeighborModel::FNearestNeighborModelCustomVersion;
1296 Если (Archive.IsLoading())
1298   Записывает в Version значение Archive.CustomVer(FNearestNeighborModelCustomVersion::GUID)
1300 Вызывает Archive.UsingCustomVersion(FNearestNeighborModelCustomVersion::GUID)
```

<a id="sym-80902"></a>

## UNearestNeighborModel::PostLoad

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1303 · function

```
void UNearestNeighborModel::PostLoad()
```

AST · строки 1303–1333

```
1305 Вызывает Super::PostLoad()
1307 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1309   Если (IsBeforeTrainedBasisAdded())
1311     Записывает в bUsePCA значение true
1314   Если (IsBeforeDeprecateNumEpochs())
1316     Записывает в NumIterations значение 20000
1320   Вызывает UpdateNetworkInputDim()
1321   Вызывает UpdateNetworkOutputDim()
1323   Вызывает UpdateFileCache()
1325   Перебор — for (FSection* Section : Sections)
1327     Если (Section)
1329       Вызывает Section->SetModel(this)
```

<a id="sym-80903"></a>

## UNearestNeighborModel::GetNumSections

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1335 · function

```
int32 UNearestNeighborModel::GetNumSections() const
```

Возвращает результат Sections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1338

```
1337 Возвращает Sections.Num()
```

<a id="sym-80904"></a>

## UNearestNeighborModel::GetSectionPtr

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1340 · function

```
const UNearestNeighborModelSection * UNearestNeighborModel::GetSectionPtr(int32 Index) const
```

Возвращает результат индексирования Sections значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Sections.

AST · строки 1340–1343

```
1342 Возвращает Sections[Index]
```

<a id="sym-80905"></a>

## UNearestNeighborModel::GetSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1345 · function

```
const UNearestNeighborModelSection & UNearestNeighborModel::GetSection(int32 Index) const
```

Границы Ctags · строки 1345–1348

```
1347 Возвращает *Sections[Index]
```

<a id="sym-80906"></a>

## UNearestNeighborModel::GetSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1350 · function

```
UNearestNeighborModelSection & UNearestNeighborModel::GetSection(int32 Index)
```

Границы Ctags · строки 1350–1353

```
1352 Возвращает *Sections[Index]
```

<a id="sym-80907"></a>

## UNearestNeighborModel::GetPCACoeffStarts

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1355 · function

```
const TArray<int32> & UNearestNeighborModel::GetPCACoeffStarts() const
```

Границы Ctags · строки 1355–1358

```
1357 Возвращает PCACoeffStarts
```

<a id="sym-80908"></a>

## UNearestNeighborModel::GetTotalNumBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1360 · function

```
int32 UNearestNeighborModel::GetTotalNumBasis() const
```

AST · строки 1360–1375

```
1362 Если (DoesUsePCA())
1364   Объявляет — int32 Sum = 0;
1365   Перебор — for(const FSection* Section : Sections)
1367     Обновляет Sum операцией += с Section->GetNumBasis()
1369   Возвращает Sum
1371 Иначе
1373   Возвращает NumBasisPerSection
```

<a id="sym-80909"></a>

## UNearestNeighborModel::GetNumBasisPerSection

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1377 · function

```
int32 UNearestNeighborModel::GetNumBasisPerSection() const
```

AST · строки 1377–1380

```
1379 Возвращает NumBasisPerSection
```

<a id="sym-80910"></a>

## UNearestNeighborModel::GetTotalNumNeighbors

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1382 · function

```
int32 UNearestNeighborModel::GetTotalNumNeighbors() const
```

AST · строки 1382–1390

```
1384 Объявляет — int32 Sum = 0;
1385 Перебор — for(const FSection* Section : Sections)
1387   Обновляет Sum операцией += с Section->GetRuntimeNumNeighbors()
1389 Возвращает Sum
```

<a id="sym-80911"></a>

## UNearestNeighborModel::GetDecayFactor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1392 · function

```
float UNearestNeighborModel::GetDecayFactor() const
```

AST · строки 1392–1395

```
1394 Возвращает DecayFactor
```

<a id="sym-80912"></a>

## UNearestNeighborModel::GetNearestNeighborOffsetWeight

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1397 · function

```
float UNearestNeighborModel::GetNearestNeighborOffsetWeight() const
```

AST · строки 1397–1400

```
1399 Возвращает NearestNeighborOffsetWeight
```

<a id="sym-80913"></a>

## UNearestNeighborModel::ClipInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1402 · function

```
void UNearestNeighborModel::ClipInputs(TArrayView<float> Inputs) const
```

AST · строки 1402–1417

```
1404 Объявляет — const int32 Num = FMath::Min(Inputs.Num(), FMath::Min(InputsMin.Num(), InputsMax.Num()));
1405 Цикл — for(int32 Index = 0; Index < Num; Index++)
1407   Объявляет — float Max = InputsMax[Index];
1408   Объявляет — float Min = InputsMin[Index];
1409   Если (bUseInputMultipliers && Index / 3 < InputMultipliers.Num())
1411     Объявляет — const float Multiplier = InputMultipliers[Index / 3][Index % 3];
1412     Обновляет Max операцией *= с Multiplier
1413     Обновляет Min операцией *= с Multiplier
1415   Записывает в Inputs[Index] значение FMath::Clamp(Inputs[Index], Min, Max)
```

<a id="sym-80914"></a>

## UNearestNeighborModel::GetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1420 · function

```
TWeakObjectPtr<const UNearestNeighborOptimizedNetwork> UNearestNeighborModel::GetOptimizedNetwork() const
```

AST · строки 1420–1423

```
1422 Возвращает OptimizedNetwork
```

<a id="sym-80915"></a>

## UNearestNeighborModel::GetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1425 · function

```
TWeakObjectPtr<UNearestNeighborOptimizedNetwork> UNearestNeighborModel::GetOptimizedNetwork()
```

AST · строки 1425–1428

```
1427 Возвращает OptimizedNetwork
```

<a id="sym-80916"></a>

## UNearestNeighborModel::IsReadyForTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1430 · function

```
bool UNearestNeighborModel::IsReadyForTraining() const
```

AST · строки 1430–1433

```
1432 Возвращает bIsReadyForTraining
```

<a id="sym-80917"></a>

## UNearestNeighborModel::IsReadyForInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1435 · function

```
bool UNearestNeighborModel::IsReadyForInference() const
```

AST · строки 1435–1438

```
1437 Возвращает bIsReadyForInference
```

<a id="sym-80918"></a>

## UNearestNeighborModel::DoesUseRBF

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1440 · function

```
bool UNearestNeighborModel::DoesUseRBF() const
```

AST · строки 1440–1443

```
1442 Возвращает bUseRBF
```

<a id="sym-80919"></a>

## UNearestNeighborModel::GetRBFSigma

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1445 · function

```
float UNearestNeighborModel::GetRBFSigma() const
```

AST · строки 1445–1448

```
1447 Возвращает RBFSigma
```

<a id="sym-80920"></a>

## UNearestNeighborModel::GetMeshVertRanges

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1452 · function

```
TArray<FInt32Range> UNearestNeighborModel::GetMeshVertRanges(const USkeletalMesh & SkelMesh)
```

AST · строки 1452–1478

```
1454 Объявляет — constexpr int32 LODIndex = 0;
1456 Если (!SkelMesh.HasMeshDescription(LODIndex))
1458   Возвращает {}
1461 Объявляет — const FMeshDescription* MeshDescription = SkelMesh.GetMeshDescription(LODIndex);
1462 Объявляет — const FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
1464 Если (!MeshAttributes.HasSourceGeometryParts())
1466   Возвращает {}
1469 Объявляет — TArray<FInt32Range> MeshVertRanges;
1470 Вызывает MeshVertRanges.Reserve(MeshAttributes.GetNumSourceGeometryParts())
1471 Объявляет — const FSkeletalMeshAttributesShared::FSourceGeometryPartVertexOffsetAndCountConstRef PartOffsetAndCountRef = MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts();
1472 Перебор — for (const FSourceGeometryPartID GeometryPartID: MeshAttributes.SourceGeometryParts().GetElementIDs())
1474   Объявляет — TArrayView<const int32> OffsetAndCount = PartOffsetAndCountRef.Get(GeometryPartID);
1475   Вызывает MeshVertRanges.Emplace(OffsetAndCount[0], OffsetAndCount[0] + OffsetAndCount[1])
1477 Возвращает MeshVertRanges
```

<a id="sym-80921"></a>

## UNearestNeighborModel::OnSectionAdded

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1483 · function

```
UNearestNeighborModelSection * UNearestNeighborModel::OnSectionAdded(int32 NewIndex)
```

AST · строки 1483–1501

```
1485 Если (!Sections.IsValidIndex(NewIndex))
1487   Возвращает nullptr
1489 Объявляет — UNearestNeighborModelSection* Section = NewObject<UNearestNeighborModelSection>(this);
1490 Если (!Section)
1492   Возвращает nullptr
1494 Вызывает Section->SetModel(this)
1495 Если (!DoesUsePCA())
1497   Вызывает Section->SetNumBasis(NumBasisPerSection)
1499 Записывает в Sections[NewIndex] значение Section
1500 Возвращает Section
```

<a id="sym-80922"></a>

## UNearestNeighborModel::GetNetworkLastWriteTime

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1503 · function

```
FDateTime UNearestNeighborModel::GetNetworkLastWriteTime() const
```

AST · строки 1503–1506

```
1505 Возвращает NetworkLastWriteTime
```

<a id="sym-80923"></a>

## UNearestNeighborModel::GetNetworkLastWriteArchitectureString

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1508 · function

```
FString UNearestNeighborModel::GetNetworkLastWriteArchitectureString() const
```

AST · строки 1508–1511

```
1510 Возвращает NetworkLastWriteArchitectureString
```

<a id="sym-80924"></a>

## UNearestNeighborModel::GetMorphTargetsLastWriteTime

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1513 · function

```
FDateTime UNearestNeighborModel::GetMorphTargetsLastWriteTime() const
```

AST · строки 1513–1516

```
1515 Возвращает MorphTargetsLastWriteTime
```

<a id="sym-80925"></a>

## UNearestNeighborModel::GetCachedDeltasPaths

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1518 · function

```
TArray<FString> UNearestNeighborModel::GetCachedDeltasPaths() const
```

AST · строки 1518–1521

```
1520 Возвращает {FString::Printf(TEXT("%s/deltas.bin"), *GetModelDir())}
```

<a id="sym-80926"></a>

## UNearestNeighborModel::GetCachedPCAPaths

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1523 · function

```
TArray<FString> UNearestNeighborModel::GetCachedPCAPaths() const
```

AST · строки 1523–1536

```
1525 Объявляет — const int32 NumSections = GetNumSections();
1526 Объявляет — TArray<FString> FilePaths;
1527 Вызывает FilePaths.Reserve(NumSections * 2)
1528 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
1530   Объявляет — const FString VertexMeanPath = FString::Printf(TEXT("%s/vertex_mean_%d.npy"), *GetModelDir(), SectionIndex);
1531   Вызывает FilePaths.Add(VertexMeanPath)
1532   Объявляет — const FString PCABasisPath = FString::Printf(TEXT("%s/pca_basis_%d.npy"), *GetModelDir(), SectionIndex);
1533   Вызывает FilePaths.Add(PCABasisPath)
1535 Возвращает FilePaths
```

<a id="sym-80927"></a>

## UNearestNeighborModel::GetCachedNetworkPaths

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1538 · function

```
TArray<FString> UNearestNeighborModel::GetCachedNetworkPaths() const
```

AST · строки 1538–1541

```
1540 Возвращает {FString::Printf(TEXT("%s/NearestNeighborModel.ubnne"), *GetModelDir())}
```

<a id="sym-80928"></a>

## UNearestNeighborModel::GetCachedDeltasTimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1543 · function

```
TOptional<FDateTime> UNearestNeighborModel::GetCachedDeltasTimestamp() const
```

AST · строки 1543–1546

```
1545 Возвращает CachedDeltasTimestamp
```

<a id="sym-80929"></a>

## UNearestNeighborModel::GetCachedPCATimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1548 · function

```
TOptional<FDateTime> UNearestNeighborModel::GetCachedPCATimestamp() const
```

AST · строки 1548–1551

```
1550 Возвращает CachedPCATimestamp
```

<a id="sym-80930"></a>

## UNearestNeighborModel::GetCachedNetworkTimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1553 · function

```
TOptional<FDateTime> UNearestNeighborModel::GetCachedNetworkTimestamp() const
```

AST · строки 1553–1556

```
1555 Возвращает CachedNetworkTimestamp
```

<a id="sym-80931"></a>

## UNearestNeighborModel::GetNearestNeighborAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1558 · function

```
FMLDeformerGeomCacheTrainingInputAnim * UNearestNeighborModel::GetNearestNeighborAnim(int32 SectionIndex)
```

AST · строки 1558–1565

```
1560 Если (FMath::IsWithin<int32>(SectionIndex, 0, Sections.Num()))
1562   Возвращает Sections[SectionIndex]->GetInputAnim()
1564 Возвращает nullptr
```

<a id="sym-80932"></a>

## UNearestNeighborModel::GetNearestNeighborAnim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1567 · function

```
const FMLDeformerGeomCacheTrainingInputAnim * UNearestNeighborModel::GetNearestNeighborAnim(int32 SectionIndex) const
```

AST · строки 1567–1574

```
1569 Если (FMath::IsWithin<int32>(SectionIndex, 0, Sections.Num()))
1571   Возвращает Sections[SectionIndex]->GetInputAnim()
1573 Возвращает nullptr
```

<a id="sym-80933"></a>

## UNearestNeighborModel::UpdatePCACoeffStarts

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1576 · function

```
void UNearestNeighborModel::UpdatePCACoeffStarts()
```

AST · строки 1576–1585

```
1578 Объявляет — uint32 Acc = 0;
1579 Вызывает PCACoeffStarts.Reset(Sections.Num())
1580 Перебор — for(const FSection* Section : Sections)
1582   Вызывает PCACoeffStarts.Add(Acc)
1583   Обновляет Acc операцией += с Section->GetNumBasis()
```

<a id="sym-80934"></a>

## UNearestNeighborModel::UpdateNetworkInputDim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1587 · function

```
void UNearestNeighborModel::UpdateNetworkInputDim()
```

AST · строки 1587–1590

```
1589 Записывает в InputDim значение 3 * GetBoneIncludeList().Num()
```

<a id="sym-80935"></a>

## UNearestNeighborModel::UpdateNetworkOutputDim

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1592 · function

```
void UNearestNeighborModel::UpdateNetworkOutputDim()
```

AST · строки 1592–1595

```
1594 Записывает в OutputDim значение GetTotalNumBasis()
```

<a id="sym-80936"></a>

## UNearestNeighborModel::ClearReferences

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1597 · function

```
void UNearestNeighborModel::ClearReferences()
```

AST · строки 1597–1616

```
1599 Перебор — for (FSection* Section : Sections)
1601   Если (Section)
1603     Вызывает Section->ClearReferences()
1606 Перебор — for (FMLDeformerGeomCacheTrainingInputAnim& InputAnim : GetTrainingInputAnims())
1608   Вызывает InputAnim.SetAnimSequence(nullptr)
1609   Вызывает InputAnim.SetGeometryCache(nullptr)
1611 Объявляет — UMLDeformerVizSettings* const Viz = GetVizSettings();
1612 Если (Viz)
1614   Вызывает Viz->SetTestAnimSequence(nullptr)
```

<a id="sym-80937"></a>

## UNearestNeighborModel::IsBeforeCustomVersionWasAdded

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1618 · function

```
bool UNearestNeighborModel::IsBeforeCustomVersionWasAdded() const
```

AST · строки 1618–1622

```
1620 Объявляет — using UE::NearestNeighborModel::FNearestNeighborModelCustomVersion;
1621 Возвращает Version < FNearestNeighborModelCustomVersion::BeforeCustomVersionWasAdded
```

<a id="sym-80938"></a>

## UNearestNeighborModel::IsBeforeTrainedBasisAdded

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1624 · function

```
bool UNearestNeighborModel::IsBeforeTrainedBasisAdded() const
```

AST · строки 1624–1628

```
1626 Объявляет — using UE::NearestNeighborModel::FNearestNeighborModelCustomVersion;
1627 Возвращает Version < FNearestNeighborModelCustomVersion::AddTrainedBasis
```

<a id="sym-80939"></a>

## UNearestNeighborModel::IsBeforeDeprecateNumEpochs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1630 · function

```
bool UNearestNeighborModel::IsBeforeDeprecateNumEpochs() const
```

AST · строки 1630–1634

```
1632 Объявляет — using UE::NearestNeighborModel::FNearestNeighborModelCustomVersion;
1633 Возвращает Version < FNearestNeighborModelCustomVersion::DeprecateNumEpochs
```

<a id="sym-80940"></a>

## UNearestNeighborModel::CheckHiddenLayerDims

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1636 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModel::CheckHiddenLayerDims()
```

AST · строки 1636–1654

```
1638 Вызывает check(InputDim > 0 && OutputDim > 0)
1639 Если (HiddenLayerDims.IsEmpty())
1641   Записывает в HiddenLayerDims значение UE::NearestNeighborModel::Private::GetDefaultHiddenLayerDims(InputDim, OutputDim)
1642   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "HiddenLayerDims is empty, which will lead to bad results. Default hidden layer dims are added for you. Please double check and train model again.")
1643   Возвращает EOpFlag::Error
1645 Цикл — for (int32 Index = 0; Index < HiddenLayerDims.Num(); ++Index)
1647   Если (HiddenLayerDims[Index] <= 0)
1649     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "HiddenLayerDims[%d] is %d. Non-positive numbers will lead to bad results", Index, HiddenLayerDims[Index])
1650     Возвращает EOpFlag::Error
1653 Возвращает EOpFlag::Success
```

<a id="sym-80941"></a>

## UNearestNeighborModel::UpdateInputMultipliers

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1656 · function

```
void UNearestNeighborModel::UpdateInputMultipliers()
```

AST · строки 1656–1668

```
1658 Если (bUseInputMultipliers)
1660   Объявляет — const int32 NumMultipliers = InputMultipliers.Num();
1661   Объявляет — const int32 NumBones = GetBoneIncludeList().Num();
1662   Вызывает InputMultipliers.SetNum(NumBones)
1663   Цикл — for (int32 Index = NumMultipliers; Index < NumBones; ++Index)
1665     Записывает в InputMultipliers[Index] значение FVector3f(1.0f, 1.0f, 1.0f)
```

<a id="sym-80942"></a>

## UNearestNeighborModel::UpdateFileCache

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1670 · function

```
void UNearestNeighborModel::UpdateFileCache()
```

AST · строки 1670–1675

```
1672 Вызывает UpdateCachedDeltasTimestamp()
1673 Вызывает UpdateCachedPCATimestamp()
1674 Вызывает UpdateCachedNetworkTimestamp()
```

<a id="sym-80943"></a>

## UNearestNeighborModel::GetFileCacheDirectory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1677 · function

```
const FString & UNearestNeighborModel::GetFileCacheDirectory() const
```

Границы Ctags · строки 1677–1680

```
1679 Возвращает FileCacheDirectory
```

<a id="sym-80944"></a>

## UNearestNeighborModel::SetFileCacheDirectory

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1682 · function

```
void UNearestNeighborModel::SetFileCacheDirectory(const FString & InFileCacheDirectory)
```

Выполняет присваивание FileCacheDirectory из InFileCacheDirectory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1682–1685

```
1684 Записывает в FileCacheDirectory значение InFileCacheDirectory
```

<a id="sym-80945"></a>

## UNearestNeighborModel::UpdateSectionNumBasis

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1687 · function

```
void UNearestNeighborModel::UpdateSectionNumBasis()
```

AST · строки 1687–1696

```
1689 Перебор — for (FSection* Section : Sections)
1691   Если (Section)
1693     Вызывает Section->SetNumBasis(NumBasisPerSection)
```

<a id="sym-80946"></a>

## UNearestNeighborModel::UpdateCachedDeltasTimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1698 · function

```
void UNearestNeighborModel::UpdateCachedDeltasTimestamp()
```

AST · строки 1698–1701

```
1700 Записывает в CachedDeltasTimestamp значение UE::NearestNeighborModel::Private::GetLatestTimeStamp(GetCachedDeltasPaths())
```

<a id="sym-80947"></a>

## UNearestNeighborModel::UpdateCachedPCATimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1703 · function

```
void UNearestNeighborModel::UpdateCachedPCATimestamp()
```

AST · строки 1703–1706

```
1705 Записывает в CachedPCATimestamp значение UE::NearestNeighborModel::Private::GetLatestTimeStamp(GetCachedPCAPaths())
```

<a id="sym-80948"></a>

## UNearestNeighborModel::UpdateCachedNetworkTimestamp

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1708 · function

```
void UNearestNeighborModel::UpdateCachedNetworkTimestamp()
```

AST · строки 1708–1711

```
1710 Записывает в CachedNetworkTimestamp значение UE::NearestNeighborModel::Private::GetLatestTimeStamp(GetCachedNetworkPaths())
```

<a id="sym-80949"></a>

## UNearestNeighborModel::UpdateMorphTargetsLastWriteTime

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1713 · function

```
void UNearestNeighborModel::UpdateMorphTargetsLastWriteTime()
```

AST · строки 1713–1716

```
1715 Записывает в MorphTargetsLastWriteTime значение FDateTime::UtcNow().GetTicks()
```

<a id="sym-80950"></a>

## UNearestNeighborModel::GetVertexWeightSum

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1718 · function

```
const TArray<float> & UNearestNeighborModel::GetVertexWeightSum() const
```

Границы Ctags · строки 1718–1721

```
1720 Возвращает VertexWeightSum
```

<a id="sym-80951"></a>

## UNearestNeighborModel::NormalizeVertexWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1723 · function

```
void UNearestNeighborModel::NormalizeVertexWeights()
```

AST · строки 1723–1747

```
1725 Если (GetNumBaseMeshVerts() == 0)
1727   Завершает вызов без значения
1730 Вызывает VertexWeightSum.Init(0.f, GetNumBaseMeshVerts())
1731 Перебор — for (const FSection* Section : Sections)
1733   Вызывает check(Section)
1734   Объявляет — const TArray<int32>& SectionVertexMap = Section->GetVertexMap();
1735   Объявляет — const TArray<float>& SectionVertexWeights = Section->GetVertexWeights();
1736   Цикл — for (int32 Index = 0; Index < SectionVertexMap.Num(); ++Index)
1738     Обновляет VertexWeightSum[SectionVertexMap[Index]] операцией += с SectionVertexWeights[Index]
1741 Перебор — for (FSection* Section : Sections)
1743   Вызывает check(Section)
1744   Вызывает Section->NormalizeVertexWeights()
1746 Вызывает VertexWeightSum.Reset()
```

<a id="sym-80952"></a>

## UNearestNeighborModelSection::ClearReferences

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1749 · function

```
void UNearestNeighborModelSection::ClearReferences()
```

AST · строки 1749–1753

```
1751 Записывает в NeighborPoses значение nullptr
1752 Записывает в NeighborMeshes значение nullptr
```

<a id="sym-80953"></a>

## UNearestNeighborModelSection::FinalizeMorphTargets

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1755 · function

```
void UNearestNeighborModelSection::FinalizeMorphTargets()
```

AST · строки 1755–1762

```
1757 Вызывает VertexMean.Empty()
1758 Вызывает Basis.Empty()
1759 Вызывает AssetNeighborCoeffs.Empty()
1760 Вызывает AssetNeighborOffsets.Empty()
1761 Вызывает AssetNeighborIndexMap.Empty()
```

<a id="sym-80954"></a>

## UNearestNeighborModel::UpdateForTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1764 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModel::UpdateForTraining()
```

AST · строки 1764–1812

```
1766 Если (IsReadyForTraining())
1768   Возвращает EOpFlag::Success
1770 Объявляет — using namespace UE::NearestNeighborModel;
1771 Объявляет — EOpFlag Result = EOpFlag::Success;
1772 Если (DoesUsePCA())
1774   Вызывает UpdatePCACoeffStarts()
1776 Вызывает UpdateNetworkInputDim()
1777 Если (InputDim == 0)
1779   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "InputDim is 0. Please add bones to the include list.")
1780   Возвращает EOpFlag::Error
1782 Вызывает UpdateNetworkOutputDim()
1783 Если (OutputDim == 0)
1785   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "OutputDim is 0. Please create at least one section.")
1786   Возвращает EOpFlag::Error
1788 Обновляет Result операцией |= с CheckHiddenLayerDims()
1789 Если (OpFlag::HasError(Result))
1791   Возвращает Result
1794 Если (GetNumSections() == 0)
1796   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "At least one section is required. Please create a section using the '+' button.")
1797   Возвращает EOpFlag::Error
1799 Перебор — for (FSection* Section : Sections)
1801   Вызывает Section->SetModel(this)
1802   Обновляет Result операцией |= с Section->UpdateForTraining()
1804 Вызывает NormalizeVertexWeights()
1805 Вызывает VertexWeightSum.Reset()
1807 Если (!OpFlag::HasError(Result))
1809   Записывает в bIsReadyForTraining значение true
1811 Возвращает Result
```

<a id="sym-80955"></a>

## UNearestNeighborModel::InvalidateTraining

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1814 · function

```
void UNearestNeighborModel::InvalidateTraining()
```

AST · строки 1814–1824

```
1816 Вызывает InvalidateTrainingModelOnly()
1817 Перебор — for (FSection* Section : Sections)
1819   Если (Section)
1821     Вызывает Section->InvalidateTraining()
```

<a id="sym-80956"></a>

## UNearestNeighborModel::InvalidateTrainingModelOnly

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1826 · function

```
void UNearestNeighborModel::InvalidateTrainingModelOnly()
```

AST · строки 1826–1829

```
1828 Записывает в bIsReadyForTraining значение bIsReadyForInference = false
```

<a id="sym-80957"></a>

## UNearestNeighborModel::UpdateForInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1831 · function

```
UE::NearestNeighborModel::EOpFlag UNearestNeighborModel::UpdateForInference()
```

AST · строки 1831–1855

```
1833 Если (IsReadyForInference())
1835   Возвращает EOpFlag::Success
1837 Объявляет — using namespace UE::NearestNeighborModel;
1838 Если (!bIsReadyForTraining)
1840   Возвращает EOpFlag::Error
1843 Объявляет — EOpFlag Result = EOpFlag::Success;
1844 Перебор — for (FSection* Section : Sections)
1846   Обновляет Result операцией |= с Section->UpdateForInference()
1847   Если (OpFlag::HasError(Result))
1849     Возвращает Result
1852 Вызывает UpdateInputMultipliers()
1853 Записывает в bIsReadyForInference значение true
1854 Возвращает Result
```

<a id="sym-80958"></a>

## UNearestNeighborModel::InvalidateInference

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1857 · function

```
void UNearestNeighborModel::InvalidateInference()
```

AST · строки 1857–1864

```
1859 Вызывает InvalidateInferenceModelOnly()
1860 Перебор — for (FSection* Section : Sections)
1862   Вызывает Section->InvalidateInference()
```

<a id="sym-80959"></a>

## UNearestNeighborModel::InvalidateInferenceModelOnly

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1866 · function

```
void UNearestNeighborModel::InvalidateInferenceModelOnly()
```

Выполняет присваивание bIsReadyForInference из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1866–1869

```
1868 Записывает в bIsReadyForInference значение false
```

<a id="sym-80960"></a>

## UNearestNeighborModel::GetModelDir

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1871 · function

```
FString UNearestNeighborModel::GetModelDir() const
```

AST · строки 1871–1881

```
1873 Если (bUseFileCache)
1875   Возвращает FileCacheDirectory
1877 Иначе
1879   Возвращает FPaths::ProjectIntermediateDir() + TEXT("NearestNeighborModel/")
```

<a id="sym-80961"></a>

## UNearestNeighborModel::SetOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1883 · function

```
void UNearestNeighborModel::SetOptimizedNetwork(UNearestNeighborOptimizedNetwork * InOptimizedNetwork)
```

AST · строки 1883–1887

```
1885 Записывает в OptimizedNetwork значение InOptimizedNetwork
1886 Вызывает GetReinitModelInstanceDelegate().Broadcast()
```

<a id="sym-80962"></a>

## UNearestNeighborModel::ClearOptimizedNetwork

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1889 · function

```
void UNearestNeighborModel::ClearOptimizedNetwork()
```

AST · строки 1889–1899

```
1891 Если (OptimizedNetwork)
1893   Вызывает OptimizedNetwork->ConditionalBeginDestroy()
1894   Записывает в OptimizedNetwork значение nullptr
1895   Записывает в NetworkLastWriteTime значение 0
1896   Записывает в NetworkLastWriteArchitectureString значение FString()
1897   Вызывает InvalidateInference()
```

<a id="sym-80963"></a>

## UNearestNeighborModel::LoadOptimizedNetworkFromFile

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1901 · function

```
bool UNearestNeighborModel::LoadOptimizedNetworkFromFile(const FString & Filename)
```

AST · строки 1901–1937

```
1903 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(Filename);
1904 Если (FPaths::FileExists(FullPath))
1906   Вызывает UE_LOGF(LogNearestNeighborModel, Display, "Loading Network file '%ls'...", *FullPath)
1910   Объявляет — UNearestNeighborOptimizedNetwork* Result = NewObject<UNearestNeighborOptimizedNetwork>(this);
1911   Вызывает Result->SetNumInputs(InputDim)
1912   Вызывает Result->SetNumOutputs(OutputDim)
1913   Объявляет — const bool bSuccess = Result->Load(FullPath);
1915   Если (bSuccess)
1917     Вызывает ClearOptimizedNetwork()
1918     Вызывает SetOptimizedNetwork(Result)
1919     Записывает в NetworkLastWriteTime значение FDateTime::UtcNow().GetTicks()
1920     Объявляет — using UE::NearestNeighborModel::Private::GetArchitectureString;
1921     Записывает в NetworkLastWriteArchitectureString значение GetArchitectureString(InputDim, HiddenLayerDims, OutputDim)
1922     Вызывает InvalidateInference()
1923     Вызывает UpdateVersion()
1924     Возвращает true
1926   Иначе
1928     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Failed to load Network file '%ls'!", *FullPath)
1929     Вызывает Result->ConditionalBeginDestroy()
1932 Иначе
1934   Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Network file '%ls' does not exist!", *FullPath)
1936 Возвращает false
```

<a id="sym-80964"></a>

## UNearestNeighborModel::RemoveAllSections

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1939 · function

```
void UNearestNeighborModel::RemoveAllSections()
```

AST · строки 1939–1946

```
1941 Перебор — for (TObjectPtr<UNearestNeighborModelSection>& Section : Sections)
1943   Вызывает Section->ConditionalBeginDestroy()
1945 Вызывает Sections.Empty()
```

<a id="sym-80965"></a>

## UNearestNeighborModel::GetNumNetworkOutputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModel.cpp, строка 1949 · function

```
int32 UNearestNeighborModel::GetNumNetworkOutputs() const
```

AST · строки 1949–1952

```
1951 Возвращает OptimizedNetwork ? OptimizedNetwork->GetNumOutputs() : 0
```

<a id="sym-80966"></a>

## UE::NearestNeighborModel::FHelpers::GetNumFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 13 · function

```
int32 UE::NearestNeighborModel::FHelpers::GetNumFrames(const UAnimSequence * Anim)
```

AST · строки 13–23

```
15 Если (Anim)
17   Если (const IAnimationDataModel* DataModel = Anim->GetDataModel())
19     Возвращает DataModel->GetNumberOfKeys()
22 Возвращает 0
```

<a id="sym-80967"></a>

## UE::NearestNeighborModel::FHelpers::GetNumFrames

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 25 · function

```
int32 UE::NearestNeighborModel::FHelpers::GetNumFrames(const UGeometryCache * Cache)
```

AST · строки 25–28

```
27 Возвращает Cache ? Cache->GetEndFrame() - Cache->GetStartFrame() + 1 : 0
```

<a id="sym-80968"></a>

## UE::NearestNeighborModel::OpFlag::HasError

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 33 · function

```
bool UE::NearestNeighborModel::OpFlag::HasError(EOpFlag Flag)
```

AST · строки 33–36

```
35 Возвращает (Flag & EOpFlag::Error) != EOpFlag::Success
```

<a id="sym-80969"></a>

## UE::NearestNeighborModel::OpFlag::AddError

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 38 · function

```
EOpFlag UE::NearestNeighborModel::OpFlag::AddError(EOpFlag Flag)
```

AST · строки 38–41

```
40 Возвращает Flag | EOpFlag::Error
```

<a id="sym-80970"></a>

## UE::NearestNeighborModel::OpFlag::HasWarning

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 43 · function

```
bool UE::NearestNeighborModel::OpFlag::HasWarning(EOpFlag Flag)
```

AST · строки 43–46

```
45 Возвращает (Flag & EOpFlag::Warning) != EOpFlag::Success
```

<a id="sym-80971"></a>

## UE::NearestNeighborModel::OpFlag::AddWarning

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 48 · function

```
EOpFlag UE::NearestNeighborModel::OpFlag::AddWarning(EOpFlag Flag)
```

AST · строки 48–51

```
50 Возвращает Flag | EOpFlag::Warning
```

<a id="sym-80972"></a>

## UE::NearestNeighborModel::operator |

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 54 · function

```
EOpFlag UE::NearestNeighborModel::operator |(EOpFlag A,EOpFlag B)
```

AST · строки 54–57

```
56 Возвращает static_cast<EOpFlag>(static_cast<uint8>(A) | static_cast<uint8>(B))
```

<a id="sym-80973"></a>

## UE::NearestNeighborModel::operator |=

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 59 · function

```
EOpFlag & UE::NearestNeighborModel::operator |=(EOpFlag & A,EOpFlag B)
```

Границы Ctags · строки 59–63

```
61 Записывает в A значение A | B
62 Возвращает A
```

<a id="sym-80974"></a>

## UE::NearestNeighborModel::operator &

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 65 · function

```
EOpFlag UE::NearestNeighborModel::operator &(EOpFlag A,EOpFlag B)
```

AST · строки 65–68

```
67 Возвращает static_cast<EOpFlag>(static_cast<uint8>(A) & static_cast<uint8>(B))
```

<a id="sym-80975"></a>

## UE::NearestNeighborModel::operator &=

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 70 · function

```
EOpFlag & UE::NearestNeighborModel::operator &=(EOpFlag & A,EOpFlag B)
```

Границы Ctags · строки 70–74

```
72 Записывает в A значение A & B
73 Возвращает A
```

<a id="sym-80976"></a>

## UE::NearestNeighborModel::ToOpFlag

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelHelpers.cpp, строка 76 · function

```
EOpFlag UE::NearestNeighborModel::ToOpFlag(int32 Value)
```

AST с фрагментами · строки 76–80

```
78 Вызывает check(Value >= 0 && Value <= 2)
79 Возвращает static_cast<EOpFlag>(Value)
```

<a id="sym-80977"></a>

## UNearestNeighborModelInputInfo::ExtractBoneRotations

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInputInfo.cpp, строка 9 · function

```
void UNearestNeighborModelInputInfo::ExtractBoneRotations(USkeletalMeshComponent * SkelMeshComponent,TArray<float> & OutRotations) const
```

AST · строки 9–33

```
11 Объявляет — const int32 NumBones = GetNumBones();
12 Объявляет — const int32 NumFloats = NumBones * 3;
13 Вызывает OutRotations.Reset(NumFloats)
14 Вызывает OutRotations.AddUninitialized(NumFloats)
16 Объявляет — const TArray<FTransform>& BoneTransforms = SkelMeshComponent->GetBoneSpaceTransforms();
19 Объявляет — TArray<FQuat> BoneRotations;
20 Вызывает BoneRotations.AddZeroed(NumBones)
21 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
23   Объявляет — const FName BoneName = GetBoneName(Index);
24   Объявляет — const int32 SkelMeshBoneIndex = SkelMeshComponent->GetBoneIndex(BoneName);
25   Объявляет — FVector RotationVector = FVector::Zero();
26   Если (SkelMeshBoneIndex != INDEX_NONE)
28     Записывает в BoneRotations[Index] значение BoneTransforms[SkelMeshBoneIndex].GetRotation()
32 Вызывает ComputeNetworkInput(BoneRotations, OutRotations)
```

<a id="sym-80978"></a>

## UNearestNeighborModelInputInfo::CalcNumNeuralNetInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInputInfo.cpp, строка 35 · function

```
int32 UNearestNeighborModelInputInfo::CalcNumNeuralNetInputs(int32 NumFloatsPerBone,int32 NumFloatsPerCurve) const
```

AST · строки 35–40

```
37 Возвращает BoneNames.Num() * NumFloatsPerBone + CurveNames.Num() * NumFloatsPerCurve
```

<a id="sym-80979"></a>

## UNearestNeighborModelInputInfo::InitRefBoneRotations

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInputInfo.cpp, строка 42 · function

```
void UNearestNeighborModelInputInfo::InitRefBoneRotations(const USkeletalMesh * SkelMesh)
```

AST · строки 42–58

```
44 Вызывает RefBoneRotations.Reset()
45 Если (SkelMesh)
47   Объявляет — const FReferenceSkeleton& RefSkel = SkelMesh->GetRefSkeleton();
48   Объявляет — const TArray<FTransform>& RefBonePose = RefSkel.GetRefBonePose();
49   Объявляет — const int32 NumBones = GetNumBones();
50   Вызывает RefBoneRotations.SetNumUninitialized(NumBones)
51   Цикл — for(int32 Index = 0; Index < NumBones; Index++)
53     Объявляет — const FName BoneName = GetBoneName(Index);
54     Объявляет — const int32 BoneIndex = RefSkel.FindBoneIndex(BoneName);
55     Записывает в RefBoneRotations[Index] значение RefBonePose[BoneIndex].GetRotation()
```

<a id="sym-80980"></a>

## UNearestNeighborModelInputInfo::ComputeNetworkInput

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInputInfo.cpp, строка 60 · function

```
void UNearestNeighborModelInputInfo::ComputeNetworkInput(TConstArrayView<FQuat> BoneRotations,TArrayView<float> OutputView) const
```

AST · строки 60–79

```
62 Объявляет — const int32 NumBones = GetNumBones();
63 Вызывает check(BoneRotations.Num() == NumBones && RefBoneRotations.Num() == NumBones)
64 Вызывает check(OutputView.Num() >= NumBones * 3)
66 Объявляет — int32 Index = 0;
67 Цикл — for(int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
69   Объявляет — FQuat RestR = RefBoneRotations[BoneIndex];
70   Объявляет — FQuat LocalR = BoneRotations[BoneIndex];
72   Объявляет — const FQuat R = RestR.Inverse() * LocalR;
73   Объявляет — const float Scalar = R.W >= 0 ? 2.0f : -2.0f;
75   Записывает в OutputView[Index++] значение R.X * Scalar
76   Записывает в OutputView[Index++] значение R.Y * Scalar
77   Записывает в OutputView[Index++] значение R.Z * Scalar
```

<a id="sym-80981"></a>

## UNearestNeighborModelInstance::Init

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 21 · function

```
void UNearestNeighborModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

AST · строки 21–35

```
23 Вызывает UMLDeformerMorphModelInstance::Init(SkelMeshComponent)
24 Вызывает InitInstanceData()
25 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
26 Если (!NearestNeighborModel)
28   Завершает вызов без значения
30 Если (NearestNeighborModel->GetOptimizedNetwork().IsValid())
32   Вызывает InitOptimizedNetworkInstance()
33   Вызывает check(OptimizedNetworkInstance)
```

<a id="sym-80982"></a>

## UNearestNeighborModelInstance::Execute

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 37 · function

```
void UNearestNeighborModelInstance::Execute(float ModelWeight)
```

AST · строки 37–42

```
39 Вызывает CSV_SCOPED_TIMING_STAT(MLDeformer, NearestNeighborExecute)
40 Вызывает check(OptimizedNetworkInstance)
41 Вызывает OptimizedNetworkInstance->Run()
```

<a id="sym-80983"></a>

## UNearestNeighborModelInstance::SetupInputs

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 44 · function

```
bool UNearestNeighborModelInstance::SetupInputs()
```

AST · строки 44–89

```
46 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
47 Если (!NearestNeighborModel || !NearestNeighborModel->GetInputInfo())
49   Возвращает false
51 Если (!NearestNeighborModel->IsReadyForInference())
53   Возвращает false
55 Если (SkeletalMeshComponent == nullptr || SkeletalMeshComponent->GetSkeletalMeshAsset() == nullptr || !bIsCompatible)
59   Возвращает false
61 Объявляет — UConstNetworkPtr OptimizedNetwork = NearestNeighborModel->GetOptimizedNetwork();
62 Если (!OptimizedNetwork.IsValid() || !OptimizedNetworkInstance)
64   Возвращает false
67 Объявляет — TOptional<TArrayView<float>> OptionalInputView = GetInputView();
68 Если (!OptionalInputView.IsSet())
70   Возвращает false
72 Объявляет — TArrayView<float> InputView = OptionalInputView.GetValue();
73 Объявляет — const int32 NumNeuralNetInputs = InputView.Num();
76 Объявляет — const int32 NumFloatsPerBone = NearestNeighborModel->GetNumFloatsPerBone();
77 Объявляет — const int32 NumFloatsPerCurve = NearestNeighborModel->GetNumFloatsPerCurve();
78 Объявляет — const int64 NumDeformerAssetInputs = NearestNeighborModel->GetInputInfo()->CalcNumNeuralNetInputs(NumFloatsPerBone, NumFloatsPerCurve);
79 Если (NumNeuralNetInputs != NumDeformerAssetInputs)
81   Возвращает false
84 Объявляет — const int64 NumFloatsWritten = SetNeuralNetworkInputValues(InputView.GetData(), NumNeuralNetInputs);
85 Вызывает check(NumFloatsWritten == NumNeuralNetInputs)
87 Вызывает NearestNeighborModel->ClipInputs(InputView)
88 Возвращает true
```

<a id="sym-80984"></a>

## UNearestNeighborModelInstance::Tick

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 91 · function

```
void UNearestNeighborModelInstance::Tick(float DeltaTime,float ModelWeight)
```

AST · строки 91–124

```
95 Если (Model && !HasPostInitialized())
97   Вызывает PostMLDeformerComponentInit()
100 Объявляет — bool bExecuteCalled = false;
101 Если (ModelWeight > 0.0001f && HasValidTransforms() && SetupInputs())
106   Вызывает Execute(ModelWeight)
107   Вызывает RunNearestNeighborModel(DeltaTime, ModelWeight)
109   Объявляет — const bool bDrawDebugInputPoses = UE::MLDeformer::CVarMLDeformerDebugDrawInputPoses->GetBool();
110   Если (bDrawDebugInputPoses)
112     Вызывает DrawDebugInputPoses()
115   Записывает в bExecuteCalled значение true
117 Иначе
119   Вызывает HandleZeroModelWeight()
123 Вызывает PostTick(bExecuteCalled)
```

<a id="sym-80985"></a>

## UNearestNeighborModelInstance::SetBoneTransforms

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 126 · function

```
int64 UNearestNeighborModelInstance::SetBoneTransforms(float * OutputBuffer,int64 OutputBufferSize,int64 StartIndex)
```

AST · строки 126–155

```
130 Вызывает UpdateBoneTransforms()
132 Вызывает check(Model)
133 Объявляет — const UNearestNeighborModelInputInfo* InputInfo = static_cast<UNearestNeighborModelInputInfo*>(Model->GetInputInfo());
134 Вызывает check(InputInfo)
135 Объявляет — const int32 NumBones = InputInfo->GetNumBones();
138 Объявляет — TArray<FQuat> BoneRotations;
139 Вызывает BoneRotations.SetNumUninitialized(NumBones)
140 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
141 Вызывает check(NearestNeighborModel)
142 Объявляет — const int32 NumFloatsPerBone = NearestNeighborModel->GetNumFloatsPerBone();
143 Объявляет — const int64 EndIndex = StartIndex + NumBones * NumFloatsPerBone;
144 Вызывает check(EndIndex <= OutputBufferSize)
146 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
148   Записывает в BoneRotations[BoneIndex] значение TrainingBoneTransforms[BoneIndex].GetRotation()
152 Вызывает InputInfo->ComputeNetworkInput(BoneRotations, TArrayView<float>(OutputBuffer + StartIndex, NumBones * NumFloatsPerBone))
154 Возвращает EndIndex
```

<a id="sym-80986"></a>

## UNearestNeighborModelInstance::Reset

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 157 · function

```
void UNearestNeighborModelInstance::Reset()
```

Выполняет присваивание bNeedsReset из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в bNeedsReset значение true
```

<a id="sym-80987"></a>

## UNearestNeighborModelInstance::CheckCompatibility

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 162 · function

```
FString UNearestNeighborModelInstance::CheckCompatibility(USkeletalMeshComponent * InSkelMeshComponent,bool LogIssues)
```

AST · строки 162–210

```
164 Записывает в ErrorText значение FString()
167 Объявляет — USkeletalMesh* const SkelMesh = InSkelMeshComponent ? InSkelMeshComponent->GetSkeletalMeshAsset() : nullptr;
168 Объявляет — UMLDeformerInputInfo* const InputInfo = Model->GetInputInfo();
169 Если (SkelMesh && !InputInfo->IsCompatible(InSkelMeshComponent) && Model->GetDeformerAsset())
171   Обновляет ErrorText операцией += с InputInfo->GenerateCompatibilityErrorString(InSkelMeshComponent)
172   Обновляет ErrorText операцией += с "\n"
173   Если (LogIssues)
175     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "ML Deformer '%ls' isn't compatible with Skeletal Mesh '%ls'.\nReason(s):\n%ls", *Model->GetDeformerAsset()->GetName(), *SkelMesh->GetName(), *ErrorText)
182 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
183 Если (!NearestNeighborModel)
185   Возвращает FString()
188 Объявляет — const int32 NumFloatsPerBone = NearestNeighborModel->GetNumFloatsPerBone();
189 Объявляет — const int32 NumFloatsPerCurve = NearestNeighborModel->GetNumFloatsPerCurve();
190 Объявляет — const int64 NumDeformerAssetInputs = static_cast<int64>(Model->GetInputInfo()->CalcNumNeuralNetInputs(NumFloatsPerBone, NumFloatsPerCurve));
191 Объявляет — int64 NumNeuralNetInputs = -1;
192 Объявляет — UConstNetworkPtr OptimizedNetwork = NearestNeighborModel->GetOptimizedNetwork();
193 Если (OptimizedNetwork.IsValid())
195   Записывает в NumNeuralNetInputs значение OptimizedNetwork->GetNumInputs()
199 Если (NumNeuralNetInputs >= 0 && NumNeuralNetInputs != NumDeformerAssetInputs)
201   Объявляет — const FString InputErrorString = "The number of network inputs doesn't match the asset. Please retrain the asset.";
202   Обновляет ErrorText операцией += с InputErrorString + "\n"
203   Если (LogIssues && Model->GetDeformerAsset())
205     Вызывает UE_LOGF(LogNearestNeighborModel, Error, "Deformer '%ls': %ls", *(Model->GetDeformerAsset()->GetName()), *InputErrorString)
209 Возвращает ErrorText
```

<a id="sym-80988"></a>

## UNearestNeighborModelInstance::InitInstanceData

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 212 · function

```
void UNearestNeighborModelInstance::InitInstanceData(int32 NumMorphWeights)
```

AST · строки 212–224

```
214 Если (NumMorphWeights == INDEX_NONE)
216   Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
217   Если (!NearestNeighborModel)
219     Завершает вызов без значения
221   Записывает в NumMorphWeights значение 1 + NearestNeighborModel->GetTotalNumBasis() + NearestNeighborModel->GetTotalNumNeighbors()
223 Вызывает DistanceBuffer.SetNumZeroed(NumMorphWeights)
```

<a id="sym-80989"></a>

## UNearestNeighborModelInstance::GetCastModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 226 · function

```
UNearestNeighborModel * UNearestNeighborModelInstance::GetCastModel() const
```

AST · строки 226–229

```
228 Возвращает Cast<UNearestNeighborModel>(Model)
```

<a id="sym-80990"></a>

## UNearestNeighborModelInstance::GetNearestNeighborIds

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 232 · function

```
TArray<uint32> UNearestNeighborModelInstance::GetNearestNeighborIds() const
```

AST · строки 232–235

```
234 Возвращает NearestNeighborIds
```

<a id="sym-80991"></a>

## UNearestNeighborModelInstance::InitOptimizedNetworkInstance

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 238 · function

```
void UNearestNeighborModelInstance::InitOptimizedNetworkInstance()
```

AST · строки 238–247

```
240 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
241 Если (!NearestNeighborModel)
243   Завершает вызов без значения
245 Объявляет — UConstNetworkPtr Network = NearestNeighborModel->GetOptimizedNetwork();
246 Записывает в OptimizedNetworkInstance значение Network.IsValid() ? Network->CreateInstance(this) : nullptr
```

<a id="sym-80992"></a>

## UE::NearestNeighborModel::Private::FastExpMinusOne

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 251 · function

```
float UE::NearestNeighborModel::Private::FastExpMinusOne(float X)
```

AST · строки 251–254

```
253 Возвращает X + X * X / 2.0f + X * X * X / 6.0f
```

<a id="sym-80993"></a>

## UE::NearestNeighborModel::Private::GetDecayCoeff

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 256 · function

```
float UE::NearestNeighborModel::Private::GetDecayCoeff(float DeltaTime,float DecayFactor)
```

AST · строки 256–266

```
263 Объявляет — constexpr float Delta0 = 1.0f / 30.f;
264 Объявляет — const float Delta = (DecayFactor - 1.0f) * DeltaTime;
265 Возвращает FastExpMinusOne(FMath::Max(Delta + Delta0, 0.0f)) / FastExpMinusOne(Delta0)
```

<a id="sym-80994"></a>

## UE::NearestNeighborModel::Private::ComputeDistanceSquared

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 268 · function

```
float UE::NearestNeighborModel::Private::ComputeDistanceSquared(TConstArrayView<float> V1,TConstArrayView<float> V2)
```

AST · строки 268–278

```
270 Вызывает check(V1.Num() == V2.Num())
271 Объявляет — float DistanceSquared = 0;
272 Цикл — for (int32 Index = 0; Index < V1.Num(); ++Index)
274   Объявляет — const float D = V1[Index] - V2[Index];
275   Обновляет DistanceSquared операцией += с D * D
277 Возвращает DistanceSquared
```

<a id="sym-80995"></a>

## UE::NearestNeighborModel::Private::ComputeNeighborDistances

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 280 · function

```
void UE::NearestNeighborModel::Private::ComputeNeighborDistances(TArrayView<float> OutDistances,const UNearestNeighborModel::FSection & Section,TConstArrayView<float> Coeffs)
```

AST · строки 280–291

```
282 Объявляет — const int32 NumBasis = Section.GetNumBasis();
283 Объявляет — const int32 NumNeighbors = Section.GetRuntimeNumNeighbors();
284 Вызывает check(OutDistances.Num() == NumNeighbors)
285 Объявляет — TConstArrayView<float> NeighborCoeffs = Section.GetNeighborCoeffs();
286 Цикл — for (int32 NeighborId = 0; NeighborId < NumNeighbors; ++NeighborId)
288   Объявляет — TConstArrayView<float> SingleCoeffs(NeighborCoeffs.GetData() + NeighborId * NumBasis, NumBasis);
289   Записывает в OutDistances[NeighborId] значение ComputeDistanceSquared(Coeffs, SingleCoeffs)
```

<a id="sym-80996"></a>

## UE::NearestNeighborModel::Private::UpdateWeightWithDecay

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 293 · function

```
void UE::NearestNeighborModel::Private::UpdateWeightWithDecay(float & OutDecayedWeight,float & InOutPrevWeight,float NewWeight,float DecayCoeff,bool bReset)
```

AST · строки 293–306

```
295 Если (bReset)
297   Записывает в OutDecayedWeight значение NewWeight
298   Записывает в InOutPrevWeight значение NewWeight
300 Иначе
302   Объявляет — const float NewW = (1.0f - DecayCoeff) * NewWeight + DecayCoeff * InOutPrevWeight;
303   Записывает в OutDecayedWeight значение NewW
304   Записывает в InOutPrevWeight значение NewW
```

<a id="sym-80997"></a>

## UE::NearestNeighborModel::Private::UpdateNearestNeighborWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 308 · function

```
void UE::NearestNeighborModel::Private::UpdateNearestNeighborWeights(TArrayView<float> OutMorphWeights,TArrayView<float> InOutPrevWeights,TConstArrayView<float> SquaredDistances,float OffsetWeight,float DecayCoeff,bool bReset)
```

AST · строки 308–326

```
310 Объявляет — const int32 NumNeighbors = OutMorphWeights.Num();
311 Вызывает check(InOutPrevWeights.Num() == NumNeighbors)
312 Вызывает check(SquaredDistances.Num() == NumNeighbors)
313 Если (NumNeighbors <= 0)
315   Завершает вызов без значения
318 Объявляет — const float* MinD2 = Algo::MinElement(SquaredDistances);
319 Объявляет — const int32 MinIndex = MinD2 - SquaredDistances.GetData();
321 Цикл — for (int32 Index = 0; Index < NumNeighbors; ++Index)
323   Объявляет — const float W = Index == MinIndex ? OffsetWeight : 0.0f;
324   Вызывает UpdateWeightWithDecay(OutMorphWeights[Index], InOutPrevWeights[Index], W, DecayCoeff, bReset)
```

<a id="sym-80998"></a>

## UE::NearestNeighborModel::Private::UpdateRBFWeights

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 329 · function

```
void UE::NearestNeighborModel::Private::UpdateRBFWeights(TArrayView<float> OutMorphWeights,TArrayView<float> InOutPrevWeights,TArrayView<float> SquaredDistances,float Sigma,float OffsetWeight,float DecayCoeff,bool bReset)
```

AST · строки 329–362

```
331 Объявляет — const int32 NumNeighbors = OutMorphWeights.Num();
332 Вызывает check(InOutPrevWeights.Num() == NumNeighbors)
333 Вызывает check(SquaredDistances.Num() == NumNeighbors)
334 Вызывает check(NumNeighbors > 0)
336 Объявляет — const float MinD2 = *Algo::MinElement(SquaredDistances);
337 Объявляет — float SumWeights = 0.0f;
338 Объявляет — const float Sigma2 = FMath::Max(Sigma * Sigma, 1e-6f);
339 Объявляет — TArrayView<float> Weights = SquaredDistances;
340 Цикл — for (int32 Index = 0; Index < NumNeighbors; ++Index)
342   Объявляет — float Weight = (SquaredDistances[Index] - MinD2) / Sigma2;
343   Объявляет — constexpr float CutOff = 3.0f;
344   Если (Weight < CutOff)
346     Записывает в Weight значение FMath::Exp(-Weight)
347     Записывает в Weights[Index] значение Weight
348     Обновляет SumWeights операцией += с Weight
350   Иначе
352     Записывает в Weights[Index] значение 0.0f
356 Записывает в SumWeights значение FMath::Max(SumWeights, 1e-6f)
357 Цикл — for (int32 Index = 0; Index < NumNeighbors; ++Index)
359   Объявляет — const float W = Weights[Index] / SumWeights * OffsetWeight;
360   Вызывает UpdateWeightWithDecay(OutMorphWeights[Index], InOutPrevWeights[Index], W, DecayCoeff, bReset)
```

<a id="sym-80999"></a>

## UNearestNeighborModelInstance::RunNearestNeighborModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 365 · function

```
void UNearestNeighborModelInstance::RunNearestNeighborModel(float DeltaTime,float ModelWeight)
```

AST · строки 365–482

```
367 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
368 Если (!NearestNeighborModel)
370   Завершает вызов без значения
372 Объявляет — using UE::NearestNeighborModel::Private::GetDecayCoeff;
373 Объявляет — const float DecayCoeff = GetDecayCoeff(DeltaTime, NearestNeighborModel->GetDecayFactor());
377 Объявляет — const int32 LOD = SkeletalMeshComponent->GetPredictedLODLevel();
378 Объявляет — FExternalMorphSetWeights* const WeightData = FindWeightData(LOD);
379 Если (WeightData == nullptr)
381   Завершает вызов без значения
384 Ветка препроцессора — #if WITH_EDITOR
385   Вызывает NearestNeighborIds.SetNum(NearestNeighborModel->GetNumSections())
388 Объявляет — TOptional<TArrayView<float>> OptionalOutputView = GetOutputView();
389 Если (!OptionalOutputView.IsSet())
391   Вызывает WeightData->ZeroWeights()
392   Завершает вызов без значения
394 Объявляет — TArrayView<float> OutputView = OptionalOutputView.GetValue();
396 Объявляет — const int32 NumNetworkWeights = OutputView.Num();
397 Объявляет — const int32 NumMorphTargets = WeightData->Weights.Num();
398 Объявляет — const int32 TotalNumNeighbors = NearestNeighborModel->GetTotalNumNeighbors();
400 Если (NumMorphTargets == NumNetworkWeights + 1 + TotalNumNeighbors)
402   Вызывает InitInstanceData(NumMorphTargets)
403   Записывает в bNeedsReset значение PreviousWeights.Num() != NumMorphTargets
404   Если (bNeedsReset)
406     Вызывает PreviousWeights.SetNumZeroed(NumMorphTargets)
409   Объявляет — const float OffsetWeight = NearestNeighborModel->GetNearestNeighborOffsetWeight();
410   Записывает в WeightData->Weights[0] значение ModelWeight
413   Цикл — for (int32 MorphIndex = 0; MorphIndex < NumNetworkWeights; ++MorphIndex)
415     Объявляет — const float W = OutputView[MorphIndex] * ModelWeight;
416     Объявляет — using UE::NearestNeighborModel::Private::UpdateWeightWithDecay;
417     Записывает в WeightData->Weights[MorphIndex + 1] значение W
420   Объявляет — int32 NeighborOffset = NumNetworkWeights + 1;
421   Цикл — for (int32 SectionIndex = 0; SectionIndex < NearestNeighborModel->GetNumSections(); SectionIndex++)
423     Объявляет — const UNearestNeighborModel::FSection& Section = NearestNeighborModel->GetSection(SectionIndex);
424     Если (!Section.IsReadyForInference())
426       Переходит к следующей итерации — continue;
429     Объявляет — int32 CoeffStart = 0;
430     Если (NearestNeighborModel->DoesUsePCA())
432       Объявляет — TConstArrayView<int32> PCACoeffStarts = NearestNeighborModel->GetPCACoeffStarts();
433       Если (!PCACoeffStarts.IsValidIndex(SectionIndex))
435         Переходит к следующей итерации — continue;
437       Записывает в CoeffStart значение PCACoeffStarts[SectionIndex]
439     Иначе
441       Записывает в CoeffStart значение 0
443     Объявляет — const int32 NumCoeffs = Section.GetNumBasis();
444     Объявляет — TConstArrayView<float> Coeffs(OutputView.GetData() + CoeffStart, NumCoeffs);
446     Объявляет — const int32 NumNeighbors = Section.GetRuntimeNumNeighbors();
447     Если (NumNeighbors <= 0)
449       Переходит к следующей итерации — continue;
452     Объявляет — TArrayView<float> SquaredDistances(DistanceBuffer.GetData() + NeighborOffset, NumNeighbors);
453     Объявляет — using UE::NearestNeighborModel::Private::ComputeNeighborDistances;
454     Вызывает ComputeNeighborDistances(SquaredDistances, Section, Coeffs)
455     Ветка препроцессора — #if WITH_EDITOR
456       Объявляет — const int32 NeighborId = NumNeighbors > 0 ? (Algo::MinElement(SquaredDistances) - SquaredDistances.GetData()) : INDEX_NONE;
457       Записывает в NearestNeighborIds[SectionIndex] значение NeighborId
460     Объявляет — TArrayView<float> SectionMorphWeights(WeightData->Weights.GetData() + NeighborOffset, NumNeighbors);
461     Объявляет — TArrayView<float> SectionPreviousWeights(PreviousWeights.GetData() + NeighborOffset, NumNeighbors);
462     Если (NearestNeighborModel->DoesUseRBF())
464       Объявляет — const float Sigma = NearestNeighborModel->GetRBFSigma();
465       Объявляет — using UE::NearestNeighborModel::Private::UpdateRBFWeights;
466       Вызывает UpdateRBFWeights(SectionMorphWeights, SectionPreviousWeights, SquaredDistances, Sigma, OffsetWeight * ModelWeight, DecayCoeff, bNeedsReset)
468     Иначе
470       Объявляет — using UE::NearestNeighborModel::Private::UpdateNearestNeighborWeights;
471       Вызывает UpdateNearestNeighborWeights(SectionMorphWeights, SectionPreviousWeights, SquaredDistances, OffsetWeight * ModelWeight, DecayCoeff, bNeedsReset)
474     Обновляет NeighborOffset операцией += с NumNeighbors
477   Если (bNeedsReset)
479     Записывает в bNeedsReset значение false
```

<a id="sym-81000"></a>

## UNearestNeighborModelInstance::GetInputView

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/Private/NearestNeighborModelInstance.cpp, строка 484 · function

```
TOptional<TArrayView<float>> UNearestNeighborModelInstance::GetInputView() const
```

AST · строки 484–497

```
486 Объявляет — const UNearestNeighborModel* const NearestNeighborModel = GetCastModel();
487 Вызывает check(NearestNeighborModel)
489 Объявляет — UConstNetworkPtr OptimizedNetwork = NearestNeighborModel->GetOptimizedNetwork();
490 Если (OptimizedNetwork.IsValid() && OptimizedNetworkInstance)
492   Объявляет — float* InputData = OptimizedNetworkInstance->GetInputs().GetData();
493   Объявляет — const int32 NumInputs = OptimizedNetwork->GetNumInputs();
494   Возвращает TArrayView<float>(InputData, NumInputs)
496 Возвращает TOptional<TArrayView<float>>()
```

