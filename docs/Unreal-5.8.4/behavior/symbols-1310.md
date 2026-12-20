# Записи 1309001–1310000

[По модулям](README.md) · [Предыдущий том](symbols-1309.md) · [Следующий том](symbols-1311.md)

<a id="sym-1309001"></a>

## FKTaperedCapsuleElem::FKTaperedCapsuleElem

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 49 · prototype

```
FKTaperedCapsuleElem::FKTaperedCapsuleElem(const FKTaperedCapsuleElem &)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319410)

<a id="sym-1309002"></a>

## FKTaperedCapsuleElem::~FKTaperedCapsuleElem

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 50 · prototype

```
FKTaperedCapsuleElem::~FKTaperedCapsuleElem()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319411)

<a id="sym-1309003"></a>

## operator ==

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 52 · function

```
bool operator ==(const FKTaperedCapsuleElem & LHS,const FKTaperedCapsuleElem & RHS)
```

AST · строки 52–61

```
54 Возвращает ( LHS.Center == RHS.Center && LHS.Rotation == RHS.Rotation && LHS.Radius0 == RHS.Radius0 && LHS.Radius1 == RHS.Radius1 && LHS.Length == RHS.Length && LHS.Width == RHS.Width && LHS.bOneSidedCollision == RHS.bOneSidedCollision)
```

<a id="sym-1309004"></a>

## FKTaperedCapsuleElem::GetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 64 · function

```
FTransform FKTaperedCapsuleElem::GetTransform() const
```

Возвращает результат FTransform с аргументами Rotation, Center . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FTransform(Rotation, Center )
```

<a id="sym-1309005"></a>

## FKTaperedCapsuleElem::IsExtruded

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 69 · function

```
bool FKTaperedCapsuleElem::IsExtruded() const
```

Результат определяет оператор > для левого операнда Width и правого операнда UE_SMALL_NUMBER.

AST · строки 69–72

```
71 Возвращает Width > UE_SMALL_NUMBER
```

<a id="sym-1309006"></a>

## FKTaperedCapsuleElem::IsOneSidedCollision

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 74 · function

```
bool FKTaperedCapsuleElem::IsOneSidedCollision() const
```

AST · строки 74–77

```
76 Возвращает bOneSidedCollision && !IsExtruded()
```

<a id="sym-1309007"></a>

## FKTaperedCapsuleElem::SetTransform

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 79 · function

```
void FKTaperedCapsuleElem::SetTransform(const FTransform & InTransform)
```

AST · строки 79–84

```
81 Вызывает ensure(InTransform.IsValid())
82 Записывает в Rotation значение InTransform.Rotator()
83 Записывает в Center значение InTransform.GetLocation()
```

<a id="sym-1309008"></a>

## FKTaperedCapsuleElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 86 · prototype

```
void FKTaperedCapsuleElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,float Scale,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345468)

<a id="sym-1309009"></a>

## FKTaperedCapsuleElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 87 · prototype

```
void FKTaperedCapsuleElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,float Scale,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345469)

<a id="sym-1309010"></a>

## FKTaperedCapsuleElem::DrawElemWire

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 89 · prototype

```
void FKTaperedCapsuleElem::DrawElemWire(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const FVector & Scale3D,const FColor Color) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345470)

<a id="sym-1309011"></a>

## FKTaperedCapsuleElem::DrawElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 90 · prototype

```
void FKTaperedCapsuleElem::DrawElemSolid(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345474)

<a id="sym-1309012"></a>

## FKTaperedCapsuleElem::GetElemSolid

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 92 · prototype

```
void FKTaperedCapsuleElem::GetElemSolid(const FTransform & ElemTM,const FVector & Scale3D,const FMaterialRenderProxy * MaterialRenderProxy,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345473)

<a id="sym-1309013"></a>

## FKTaperedCapsuleElem::CalcAABB

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 93 · prototype

```
FBox FKTaperedCapsuleElem::CalcAABB(const FTransform & BoneTM,float Scale) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319412)

<a id="sym-1309014"></a>

## FKTaperedCapsuleElem::ScaleElem

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 95 · prototype

```
void FKTaperedCapsuleElem::ScaleElem(FVector DeltaSize,float MinSize)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344179)

<a id="sym-1309015"></a>

## FKTaperedCapsuleElem::GetFinalScaled

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 97 · prototype

```
FKTaperedCapsuleElem FKTaperedCapsuleElem::GetFinalScaled(const FVector & Scale3D,const FTransform & RelativeTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344180)

<a id="sym-1309016"></a>

## FKTaperedCapsuleElem::GetScaledRadii

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 100 · prototype

```
void FKTaperedCapsuleElem::GetScaledRadii(const FVector & Scale3D,float & OutRadius0,float & OutRadius1) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344181)

Комментарий исходника

```
Returns the scaled radius for this Sphyl, which is determined by the Max scale on X/Y and clamped by half the total length
```

<a id="sym-1309017"></a>

## FKTaperedCapsuleElem::GetScaledCylinderLength

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 102 · prototype

```
float FKTaperedCapsuleElem::GetScaledCylinderLength(const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344182)

Комментарий исходника

```
Returns the scaled length of the cylinder part of the Sphyl *
```

<a id="sym-1309018"></a>

## FKTaperedCapsuleElem::GetScaledHalfLength

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 104 · prototype

```
float FKTaperedCapsuleElem::GetScaledHalfLength(const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344183)

Комментарий исходника

```
Returns half of the total scaled length of the Sphyl, which includes the scaled top and bottom caps
```

<a id="sym-1309019"></a>

## FKTaperedCapsuleElem::GetScaledExtrudedCylinderLengths

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 106 · prototype

```
void FKTaperedCapsuleElem::GetScaledExtrudedCylinderLengths(const FVector & Scale3D,float & OutLength0,float & OutLength1) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344184)

Комментарий исходника

```
Returns the scaled length of the two cylinders for extruded Sphyls *
```

<a id="sym-1309020"></a>

## FKTaperedCapsuleElem::GetScaledExtrudedHalfLengths

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 108 · prototype

```
void FKTaperedCapsuleElem::GetScaledExtrudedHalfLengths(const FVector & Scale3D,float & OutLength0,float & OutLength1) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344185)

Комментарий исходника

```
Returns half of the total scaled length of the extruded Sphyl, which includes the scaled top and bottom caps
```

<a id="sym-1309021"></a>

## FKTaperedCapsuleElem::DrawTaperedCapsuleSides

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 116 · prototype

```
void FKTaperedCapsuleElem::DrawTaperedCapsuleSides(FPrimitiveDrawInterface * PDI,const FQuat & CapsuleOrientation,const FVector & InCenter0,const FVector & InCenter1,float InRadius0,float InRadius1,const FColor & Color,bool bInSplitTaperedCylinder=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345466)

<a id="sym-1309022"></a>

## FKTaperedCapsuleElem::DrawTaperedCapsuleSides

Source/Runtime/Engine/Classes/PhysicsEngine/TaperedCapsuleElem.h, строка 117 · function

```
void FKTaperedCapsuleElem::DrawTaperedCapsuleSides(FPrimitiveDrawInterface * PDI,const FTransform & ElemTM,const FVector & InCenter0,const FVector & InCenter1,float InRadius0,float InRadius1,const FColor & Color,bool bInSplitTaperedCylinder=false)
```

AST · строки 117–120

```
119 Вызывает DrawTaperedCapsuleSides(PDI, ElemTM.GetRotation(), InCenter0, InCenter1, InRadius0, InRadius1, Color, bInSplitTaperedCylinder)
```

<a id="sym-1309023"></a>

## FPhysicsFieldResource::FPhysicsFieldResource

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 135 · prototype

```
FPhysicsFieldResource::FPhysicsFieldResource(const int32 TargetCount,const TArray<EFieldPhysicsType> & TargetTypes,const FPhysicsFieldInfos::BufferOffsets & VectorTargets,const FPhysicsFieldInfos::BufferOffsets & ScalarTargets,const FPhysicsFieldInfos::BufferOffsets & IntegerTargets,const FPhysicsFieldInfos::BufferOffsets & PhysicsTargets,const TStaticArray<UE::Core::TAlignedElement<FIntVector4,16>,MAX_PHYSICS_FIELD_TARGETS> & PhysicsBounds,const bool bBuildClipmap)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346175)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1309024"></a>

## FPhysicsFieldResource::ReleaseRHI

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 141 · prototype

```
void FPhysicsFieldResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346177)

Комментарий исходника

```
Release Field resources.
```

<a id="sym-1309025"></a>

## FPhysicsFieldResource::InitRHI

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 144 · prototype

```
void FPhysicsFieldResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346176)

Комментарий исходника

```
Init Field resources.
```

<a id="sym-1309026"></a>

## FPhysicsFieldResource::UpdateResource

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 147 · prototype

```
void FPhysicsFieldResource::UpdateResource(FRHICommandList & RHICmdList,const TStaticArray<int32,EFieldPhysicsType::Field_PhysicsType_Max+1> & TargetsOffsetsDatas,const TArray<int32> & NodesOffsetsDatas,const TArray<float> & NodesParamsDatas,const TArray<FVector> & TargetsMinDatas,const TArray<FVector> & TargetsMaxDatas,const float TimeSeconds,const TArray<FVector4> & BoundsMinDatas,const TArray<FVector4> & BoundsMaxDatas,const TStaticArray<int32,EFieldPhysicsType::Field_PhysicsType_Max+1> & BoundsOffsetsDatas)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346179)

Комментарий исходника

```
Update RHI resources.
```

<a id="sym-1309027"></a>

## FPhysicsFieldResource::UpdateBounds

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 153 · prototype

```
void FPhysicsFieldResource::UpdateBounds(const TArray<FVector> & TargetsMin,const TArray<FVector> & TargetsMax,const TStaticArray<int32,EFieldPhysicsType::Field_PhysicsType_Max+1> & TargetOffsets,const TStaticArray<int32,EFieldPhysicsType::Field_PhysicsType_Max+1> & BoundsOffsets)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346178)

Комментарий исходника

```
Update Bounds.
```

<a id="sym-1309028"></a>

## FPhysicsFieldInstance::FPhysicsFieldInstance

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 166 · function

```
FPhysicsFieldInstance::FPhysicsFieldInstance()
```

AST · строки 166–168

```
167 Инициализирует — : FieldResource(nullptr)
168 Пустое тело функции.
```

<a id="sym-1309029"></a>

## FPhysicsFieldInstance::~FPhysicsFieldInstance

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 171 · prototype

```
FPhysicsFieldInstance::~FPhysicsFieldInstance()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309030"></a>

## FPhysicsFieldInstance::InitInstance

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 177 · prototype

```
void FPhysicsFieldInstance::InitInstance(const TArray<EFieldPhysicsType> & TargetTypes,const bool bBuildClipmap,const bool bNeedsResource)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346180)

Комментарий исходника

```
Initializes the instance for the given resource.
@param TextureSize - The resource texture size to be used.
```

<a id="sym-1309031"></a>

## FPhysicsFieldInstance::ReleaseInstance

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 182 · prototype

```
void FPhysicsFieldInstance::ReleaseInstance()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346182)

Комментарий исходника

```
Release the resource of the instance.
```

<a id="sym-1309032"></a>

## FPhysicsFieldInstance::UpdateInstance

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 188 · prototype

```
void FPhysicsFieldInstance::UpdateInstance(const float TimeSeconds,const bool bIsDebugBuffer)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346184)

Комментарий исходника

```
Update the datas based on the new bounds and commands
@param FieldCommands - Field commands to be sampled
```

<a id="sym-1309033"></a>

## UPhysicsFieldComponent::UPhysicsFieldComponent

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 232 · prototype

```
UPhysicsFieldComponent::UPhysicsFieldComponent()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346186)

<a id="sym-1309034"></a>

## UPhysicsFieldComponent::OnRegister

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 235 · prototype

```
void UPhysicsFieldComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346191)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1309035"></a>

## UPhysicsFieldComponent::OnUnregister

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 236 · prototype

```
void UPhysicsFieldComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346192)

<a id="sym-1309036"></a>

## UPhysicsFieldComponent::TickComponent

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 237 · prototype

```
void UPhysicsFieldComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346194)

<a id="sym-1309037"></a>

## UPhysicsFieldComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 238 · prototype

```
void UPhysicsFieldComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346190)

<a id="sym-1309038"></a>

## UPhysicsFieldComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 239 · prototype

```
void UPhysicsFieldComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346187)

<a id="sym-1309039"></a>

## UPhysicsFieldComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 240 · prototype

```
void UPhysicsFieldComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346188)

<a id="sym-1309040"></a>

## UPhysicsFieldComponent::AddTransientCommand

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 244 · prototype

```
void UPhysicsFieldComponent::AddTransientCommand(const FFieldSystemCommand & FieldCommand,const bool bIsGPUField)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346196)

Комментарий исходника

```
Add the transient field command
```

<a id="sym-1309041"></a>

## UPhysicsFieldComponent::AddPersistentCommand

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 247 · prototype

```
void UPhysicsFieldComponent::AddPersistentCommand(const FFieldSystemCommand & FieldCommand,const bool bIsGPUField)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346197)

Комментарий исходника

```
Add the persistent field command
```

<a id="sym-1309042"></a>

## UPhysicsFieldComponent::AddConstructionCommand

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 250 · prototype

```
void UPhysicsFieldComponent::AddConstructionCommand(const FFieldSystemCommand & FieldCommand)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346198)

Комментарий исходника

```
Add the construction field command
```

<a id="sym-1309043"></a>

## UPhysicsFieldComponent::RemoveTransientCommand

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 253 · prototype

```
void UPhysicsFieldComponent::RemoveTransientCommand(const FFieldSystemCommand & FieldCommand,const bool bIsGPUField)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346199)

Комментарий исходника

```
Remove the transient field command
```

<a id="sym-1309044"></a>

## UPhysicsFieldComponent::RemovePersistentCommand

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 256 · prototype

```
void UPhysicsFieldComponent::RemovePersistentCommand(const FFieldSystemCommand & FieldCommand,const bool bIsGPUField)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346200)

Комментарий исходника

```
Remove the persistent field command
```

<a id="sym-1309045"></a>

## UPhysicsFieldComponent::FillTransientCommands

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 259 · prototype

```
void UPhysicsFieldComponent::FillTransientCommands(const bool bIsWorldField,const FBox & BoundingBox,const float TimeSeconds,TArray<FFieldSystemCommand> & OutputCommands) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346202)

Комментарий исходника

```
Fill the transient commands intersecting the bounding box from the physics field
```

<a id="sym-1309046"></a>

## UPhysicsFieldComponent::FillPersistentCommands

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 262 · prototype

```
void UPhysicsFieldComponent::FillPersistentCommands(const bool bIsWorldField,const FBox & BoundingBox,const float TimeSeconds,TArray<FFieldSystemCommand> & OutputCommands) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346203)

Комментарий исходника

```
Fill the persistent commands intersecting the bounding box from the physics field
```

<a id="sym-1309047"></a>

## UPhysicsFieldComponent::BuildCommandBounds

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 265 · prototype

```
void UPhysicsFieldComponent::BuildCommandBounds(FFieldSystemCommand & FieldCommand)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346195)

Комментарий исходника

```
Build the command bounds
```

<a id="sym-1309048"></a>

## GetFieldIndex

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 289 · prototype

```
void GetFieldIndex(const uint32 FieldType,int32 & FieldIndex,EFieldOutputType & FieldOutput)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346204)

Комментарий исходника

```
Compute the field indexand output given a field type
```

<a id="sym-1309049"></a>

## FPhysicsFieldSceneProxy::FPhysicsFieldSceneProxy

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 298 · prototype

```
FPhysicsFieldSceneProxy::FPhysicsFieldSceneProxy(class UPhysicsFieldComponent * PhysicsFieldComponent)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346205)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1309050"></a>

## FPhysicsFieldSceneProxy::~FPhysicsFieldSceneProxy

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 301 · prototype

```
FPhysicsFieldSceneProxy::~FPhysicsFieldSceneProxy()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346206)

Комментарий исходника

```
Destructor.
```

<a id="sym-1309051"></a>

## UPhysicsFieldStatics::EvalPhysicsVectorField

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 320 · prototype

```
FVector UPhysicsFieldStatics::EvalPhysicsVectorField(const UObject * WorldContextObject,const FVector & WorldPosition,const EFieldVectorType VectorType)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346215)

Комментарий исходника

```
Evaluate the world physics vector field from BP
```

<a id="sym-1309052"></a>

## UPhysicsFieldStatics::EvalPhysicsScalarField

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 324 · prototype

```
float UPhysicsFieldStatics::EvalPhysicsScalarField(const UObject * WorldContextObject,const FVector & WorldPosition,const EFieldScalarType ScalarType)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346216)

Комментарий исходника

```
Evaluate the world physics scalar field from BP
```

<a id="sym-1309053"></a>

## UPhysicsFieldStatics::EvalPhysicsIntegerField

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 328 · prototype

```
int32 UPhysicsFieldStatics::EvalPhysicsIntegerField(const UObject * WorldContextObject,const FVector & WorldPosition,const EFieldIntegerType IntegerType)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346217)

Комментарий исходника

```
Evaluate the world physics integer field from BP
```

<a id="sym-1309054"></a>

## EvaluateFieldVectorNodes

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 331 · prototype

```
void EvaluateFieldVectorNodes(TArray<FFieldSystemCommand> & FieldCommands,const EFieldPhysicsType FieldType,FFieldContext & FieldContext,TArray<FVector> & ResultsArray,TArray<FVector> & MaxArray)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346211)

<a id="sym-1309055"></a>

## EvaluateFieldScalarNodes

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 334 · prototype

```
void EvaluateFieldScalarNodes(TArray<FFieldSystemCommand> & FieldCommands,const EFieldPhysicsType FieldType,FFieldContext & FieldContext,TArray<float> & ResultsArray,TArray<float> & MaxArray)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346212)

<a id="sym-1309056"></a>

## EvaluateFieldIntegerNodes

Source/Runtime/Engine/Classes/PhysicsField/PhysicsFieldComponent.h, строка 337 · prototype

```
void EvaluateFieldIntegerNodes(TArray<FFieldSystemCommand> & FieldCommands,const EFieldPhysicsType FieldType,FFieldContext & FieldContext,TArray<int32> & ResultsArray,TArray<int32> & MaxArray)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346213)

<a id="sym-1309057"></a>

## USlateBrushAsset::PostLoad

Source/Runtime/Engine/Classes/Slate/SlateBrushAsset.h, строка 27 · prototype

```
void USlateBrushAsset::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352234)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1309058"></a>

## AAmbientSound::GetInternalSoundCueName

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 22 · prototype

```
FString AAmbientSound::GetInternalSoundCueName()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312551)

<a id="sym-1309059"></a>

## AAmbientSound::CheckForErrors

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 26 · prototype

```
void AAmbientSound::CheckForErrors()
```

Реализация для этой записи пока не установлена.

<a id="sym-1309060"></a>

## AAmbientSound::GetReferencedContentObjects

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 27 · prototype

```
bool AAmbientSound::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312549)

<a id="sym-1309061"></a>

## AAmbientSound::PostRegisterAllComponents

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 29 · prototype

```
void AAmbientSound::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312550)

<a id="sym-1309062"></a>

## AAmbientSound::FadeIn

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 34 · prototype

```
void AAmbientSound::FadeIn(float FadeInDuration,float FadeVolumeLevel=1.f)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312552)

Комментарий исходника

```
BEGIN DEPRECATED (use component functions now in level script)
```

<a id="sym-1309063"></a>

## AAmbientSound::FadeOut

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 36 · prototype

```
void AAmbientSound::FadeOut(float FadeOutDuration,float FadeVolumeLevel)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312553)

<a id="sym-1309064"></a>

## AAmbientSound::AdjustVolume

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 38 · prototype

```
void AAmbientSound::AdjustVolume(float AdjustVolumeDuration,float AdjustVolumeLevel)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312554)

<a id="sym-1309065"></a>

## AAmbientSound::Play

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 40 · prototype

```
void AAmbientSound::Play(float StartTime=0.f)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312555)

<a id="sym-1309066"></a>

## AAmbientSound::Stop

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 42 · prototype

```
void AAmbientSound::Stop()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312556)

<a id="sym-1309067"></a>

## AAmbientSound::GetAudioComponent

Source/Runtime/Engine/Classes/Sound/AmbientSound.h, строка 47 · function

```
class:UAudioComponent * AAmbientSound::GetAudioComponent() const
```

AST · строки 47–47

```
47 Возвращает AudioComponent
```

<a id="sym-1309068"></a>

## AudioBusUtils::ConvertIntToEAudioBusChannels

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 25 · function

```
EAudioBusChannels AudioBusUtils::ConvertIntToEAudioBusChannels(const int32 InValue)
```

AST · строки 25–52

```
27 Выбор ветви — switch (InValue)
29   Ветка 1
29     Возвращает EAudioBusChannels::Mono
30   Ветка 2
30     Возвращает EAudioBusChannels::Stereo
31   Ветка 4
31     Возвращает EAudioBusChannels::Quad
32   Ветка 6
32     Возвращает EAudioBusChannels::FivePointOne
33   Ветка 8
33     Возвращает EAudioBusChannels::SevenPointOne
34   Ветка default
39     Объявляет — static bool bLoggedOnce = false;
40     Если (!bLoggedOnce)
42       Записывает в bLoggedOnce значение true
43       Вызывает UE_LOGF(LogCore, Warning, "AudioBus channel count %d is not a supported configuration (1, 2, 4, 6, 8). Clamping to nearest supported format for visualization.", InValue)
45     Если (InValue <= 1)
45       Возвращает EAudioBusChannels::Mono
46     Иначе
46       Если (InValue <= 2)
46         Возвращает EAudioBusChannels::Stereo
47       Иначе
47         Если (InValue <= 4)
47           Возвращает EAudioBusChannels::Quad
48         Иначе
48           Если (InValue <= 6)
48             Возвращает EAudioBusChannels::FivePointOne
49           Иначе
49             Возвращает EAudioBusChannels::SevenPointOne
```

<a id="sym-1309069"></a>

## FAudioBusProxy::IMPL_AUDIOPROXY_CLASS

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 61 · prototype

```
FAudioBusProxy::IMPL_AUDIOPROXY_CLASS(FAudioBusProxy)
```

[Одноимённые определения макроса](macros.md#macro-684)

<a id="sym-1309070"></a>

## FAudioBusProxy::FAudioBusProxy

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 63 · prototype

```
FAudioBusProxy::FAudioBusProxy(UAudioBus * InAudioBus)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317154)

<a id="sym-1309071"></a>

## FAudioBusProxy::FAudioBusProxy

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 65 · prototype

```
FAudioBusProxy::FAudioBusProxy(const FAudioBusProxy & Other)
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309072"></a>

## FAudioBusProxy::~FAudioBusProxy

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 67 · prototype

```
FAudioBusProxy::~FAudioBusProxy()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309073"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 72 · function

```
uint32 GetTypeHash(const FAudioBusProxy & InProxy)
```

AST · строки 72–75

```
74 Возвращает InProxy.TypeHash
```

<a id="sym-1309074"></a>

## UAudioBus::BeginDestroy

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 98 · prototype

```
void UAudioBus::BeginDestroy()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317156)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-1309075"></a>

## UAudioBus::GetNumChannels

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 102 · function

```
int32 UAudioBus::GetNumChannels() const
```

AST · строки 102–102

```
102 Возвращает (int32)AudioBusChannels + 1
```

<a id="sym-1309076"></a>

## UAudioBus::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 106 · prototype

```
void UAudioBus::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317157)

<a id="sym-1309077"></a>

## UAudioBus::CreateProxyData

Source/Runtime/Engine/Classes/Sound/AudioBus.h, строка 111 · prototype

```
TSharedPtr<Audio::IProxyData> UAudioBus::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317159)

Комментарий исходника

```
~ Begin IAudioProxy Interface
```

<a id="sym-1309078"></a>

## Audio::FAudioFormatSettings::FAudioFormatSettings

Source/Runtime/Engine/Classes/Sound/AudioFormatSettings.h, строка 18 · prototype

```
Audio::FAudioFormatSettings::FAudioFormatSettings(FConfigCacheIni * InConfigSystem,const FString & InConfigFilename,const FString & IniPlatformName)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317887)

<a id="sym-1309079"></a>

## Audio::FAudioFormatSettings::~FAudioFormatSettings

Source/Runtime/Engine/Classes/Sound/AudioFormatSettings.h, строка 20 · prototype

```
Audio::FAudioFormatSettings::~FAudioFormatSettings()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309080"></a>

## Audio::FAudioFormatSettings::GetWaveFormat

Source/Runtime/Engine/Classes/Sound/AudioFormatSettings.h, строка 22 · prototype

```
FName Audio::FAudioFormatSettings::GetWaveFormat(const USoundWave * Wave) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317892)

<a id="sym-1309081"></a>

## Audio::FAudioFormatSettings::GetAllWaveFormats

Source/Runtime/Engine/Classes/Sound/AudioFormatSettings.h, строка 23 · prototype

```
void Audio::FAudioFormatSettings::GetAllWaveFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317893)

<a id="sym-1309082"></a>

## Audio::FAudioFormatSettings::GetWaveFormatModuleHints

Source/Runtime/Engine/Classes/Sound/AudioFormatSettings.h, строка 24 · prototype

```
void Audio::FAudioFormatSettings::GetWaveFormatModuleHints(TArray<FName> & OutHints) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317894)

<a id="sym-1309083"></a>

## Audio::FAudioFormatSettings::GetFallbackFormat

Source/Runtime/Engine/Classes/Sound/AudioFormatSettings.h, строка 26 · function

```
FName Audio::FAudioFormatSettings::GetFallbackFormat() const
```

AST · строки 26–26

```
26 Возвращает FallbackFormat
```

<a id="sym-1309084"></a>

## Audio::FAudioFormatSettings::ReadConfiguration

Source/Runtime/Engine/Classes/Sound/AudioFormatSettings.h, строка 29 · prototype

```
void Audio::FAudioFormatSettings::ReadConfiguration(FConfigCacheIni *,const FString & InConfigFilename)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317895)

<a id="sym-1309085"></a>

## Audio::FAudioFormatSettings::IsFormatAllowed

Source/Runtime/Engine/Classes/Sound/AudioFormatSettings.h, строка 34 · prototype

```
bool Audio::FAudioFormatSettings::IsFormatAllowed(const FPlatformWaveState & InWave) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317891)

<a id="sym-1309086"></a>

## Audio::FAudioFormatSettings::FindFormat

Source/Runtime/Engine/Classes/Sound/AudioFormatSettings.h, строка 35 · prototype

```
const IAudioFormat * Audio::FAudioFormatSettings::FindFormat(const FName & InFormatName) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317889)

<a id="sym-1309087"></a>

## FDecodeCacheSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/AudioPlatformSettings.h, строка 11 · prototype

```
FDecodeCacheSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309088"></a>

## FAudioQualitySettings::FAudioQualitySettings

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 92 · function

```
FAudioQualitySettings::FAudioQualitySettings()
```

AST · строки 92–95

```
93 Инициализирует — : MaxChannels(32)
94 Пустое тело функции.
```

<a id="sym-1309089"></a>

## FSoundDebugEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 101 · prototype

```
FSoundDebugEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309090"></a>

## UAudioSettings::PreEditChange

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 131 · prototype

```
void UAudioSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317911)

<a id="sym-1309091"></a>

## UAudioSettings::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 132 · prototype

```
void UAudioSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317912)

<a id="sym-1309092"></a>

## UAudioSettings::DECLARE_EVENT

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 135 · prototype

```
UAudioSettings::DECLARE_EVENT(UAudioSettings,FAudioSettingsChanged)
```

Явное объявление · строки 135–135

```
Объявляет событие. Аргументы объявления — (UAudioSettings,FAudioSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1309093"></a>

## UAudioSettings::LoadDefaultObjects

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 294 · prototype

```
void UAudioSettings::LoadDefaultObjects()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317917)

Комментарий исходника

```
Loads default object instances from soft object path properties
```

<a id="sym-1309094"></a>

## UAudioSettings::GetDefaultSoundClass

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 296 · prototype

```
USoundClass * UAudioSettings::GetDefaultSoundClass() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317920)

<a id="sym-1309095"></a>

## UAudioSettings::GetDefaultMediaSoundClass

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 297 · prototype

```
USoundClass * UAudioSettings::GetDefaultMediaSoundClass() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317919)

<a id="sym-1309096"></a>

## UAudioSettings::GetDefaultSoundConcurrency

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 298 · prototype

```
USoundConcurrency * UAudioSettings::GetDefaultSoundConcurrency() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317921)

<a id="sym-1309097"></a>

## UAudioSettings::RegisterParameterInterfaces

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 304 · prototype

```
void UAudioSettings::RegisterParameterInterfaces()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317918)

Комментарий исходника

```
Registers Parameter Interfaces defined by the engine module.
Called on engine start-up. Can be called when engine is not
initialized as well by consuming plugins (ex. on cook by plugins
requiring interface system to be loaded).
```

<a id="sym-1309098"></a>

## UAudioSettings::GetQualityLevelSettings

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 307 · prototype

```
const FAudioQualitySettings & UAudioSettings::GetQualityLevelSettings(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317914)

Комментарий исходника

```
Get the quality level settings at the provided level index
```

<a id="sym-1309099"></a>

## UAudioSettings::GetDefaultCompressionQuality

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 310 · prototype

```
int32 UAudioSettings::GetDefaultCompressionQuality() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317915)

<a id="sym-1309100"></a>

## UAudioSettings::FindQualityNameByIndex

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 313 · prototype

```
FString UAudioSettings::FindQualityNameByIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317923)

Комментарий исходника

```
Get the quality name level for a given index
```

<a id="sym-1309101"></a>

## UAudioSettings::GetQualityLevelSettingsNum

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 316 · prototype

```
int32 UAudioSettings::GetQualityLevelSettingsNum() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317916)

Комментарий исходника

```
Get the total number of quality level settings
```

<a id="sym-1309102"></a>

## UAudioSettings::GetHighestMaxChannels

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 319 · prototype

```
int32 UAudioSettings::GetHighestMaxChannels() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317922)

Комментарий исходника

```
Returns the highest value for MaxChannels among all quality levels
```

<a id="sym-1309103"></a>

## UAudioSettings::GetDecodeCacheSettings

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 322 · prototype

```
FDecodeCacheSettings UAudioSettings::GetDecodeCacheSettings() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317924)

Комментарий исходника

```
Convenience accessors for per-platform settings
```

<a id="sym-1309104"></a>

## UAudioSettings::OnAudioSettingsChanged

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 326 · function

```
FAudioSettingsChanged & UAudioSettings::OnAudioSettingsChanged()
```

Границы Ctags · строки 326–326

```
326 Возвращает AudioSettingsChanged
```

<a id="sym-1309105"></a>

## UAudioSettings::AddDefaultSettings

Source/Runtime/Engine/Classes/Sound/AudioSettings.h, строка 337 · prototype

```
void UAudioSettings::AddDefaultSettings()
```

[Разбор связанной реализации](symbols-1318.md#sym-1317910)

<a id="sym-1309106"></a>

## FAudioVolumeSubmixSendSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 40 · prototype

```
FAudioVolumeSubmixSendSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309107"></a>

## FAudioVolumeSubmixOverrideSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 57 · prototype

```
FAudioVolumeSubmixOverrideSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309108"></a>

## FInteriorSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 77 · prototype

```
FInteriorSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309109"></a>

## FInteriorSettings::FInteriorSettings

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 115 · prototype

```
FInteriorSettings::FInteriorSettings()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318094)

<a id="sym-1309110"></a>

## FInteriorSettings::operator ==

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 117 · prototype

```
bool FInteriorSettings::operator ==(const FInteriorSettings & Other) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318096)

<a id="sym-1309111"></a>

## FInteriorSettings::operator !=

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 118 · prototype

```
bool FInteriorSettings::operator !=(const FInteriorSettings & Other) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318097)

<a id="sym-1309112"></a>

## FInteriorSettings::PostSerialize

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 121 · prototype

```
void FInteriorSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318095)

<a id="sym-1309113"></a>

## FAudioVolumeProxy::FAudioVolumeProxy

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 138 · prototype

```
FAudioVolumeProxy::FAudioVolumeProxy(const AAudioVolume * AudioVolume)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318100)

<a id="sym-1309114"></a>

## AAudioVolume::GetPriority

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 186 · function

```
float AAudioVolume::GetPriority() const
```

AST · строки 186–186

```
186 Возвращает Priority
```

<a id="sym-1309115"></a>

## AAudioVolume::SetPriority

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 189 · prototype

```
void AAudioVolume::SetPriority(float NewPriority)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318118)

<a id="sym-1309116"></a>

## AAudioVolume::GetEnabled

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 191 · function

```
bool AAudioVolume::GetEnabled() const
```

AST · строки 191–191

```
191 Возвращает bEnabled
```

<a id="sym-1309117"></a>

## AAudioVolume::SetEnabled

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 194 · prototype

```
void AAudioVolume::SetEnabled(bool bNewEnabled)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318116)

<a id="sym-1309118"></a>

## AAudioVolume::GetReverbSettings

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 196 · function

```
const FReverbSettings & AAudioVolume::GetReverbSettings() const
```

Границы Ctags · строки 196–196

```
196 Возвращает Settings
```

<a id="sym-1309119"></a>

## AAudioVolume::SetReverbSettings

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 199 · prototype

```
void AAudioVolume::SetReverbSettings(const FReverbSettings & NewReverbSettings)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318123)

<a id="sym-1309120"></a>

## AAudioVolume::GetInteriorSettings

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 201 · function

```
const FInteriorSettings & AAudioVolume::GetInteriorSettings() const
```

Границы Ctags · строки 201–201

```
201 Возвращает AmbientZoneSettings
```

<a id="sym-1309121"></a>

## AAudioVolume::SetInteriorSettings

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 204 · prototype

```
void AAudioVolume::SetInteriorSettings(const FInteriorSettings & NewInteriorSettings)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318120)

<a id="sym-1309122"></a>

## AAudioVolume::GetSubmixSendSettings

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 206 · function

```
const TArray<FAudioVolumeSubmixSendSettings> & AAudioVolume::GetSubmixSendSettings() const
```

Границы Ctags · строки 206–206

```
206 Возвращает SubmixSendSettings
```

<a id="sym-1309123"></a>

## AAudioVolume::SetSubmixSendSettings

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 209 · prototype

```
void AAudioVolume::SetSubmixSendSettings(const TArray<FAudioVolumeSubmixSendSettings> & NewSubmixSendSettings)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318121)

<a id="sym-1309124"></a>

## AAudioVolume::GetSubmixOverrideSettings

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 211 · function

```
const TArray<FAudioVolumeSubmixOverrideSettings> & AAudioVolume::GetSubmixOverrideSettings() const
```

Границы Ctags · строки 211–211

```
211 Возвращает SubmixOverrideSettings
```

<a id="sym-1309125"></a>

## AAudioVolume::SetSubmixOverrideSettings

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 214 · prototype

```
void AAudioVolume::SetSubmixOverrideSettings(const TArray<FAudioVolumeSubmixOverrideSettings> & NewSubmixOverrideSettings)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318122)

<a id="sym-1309126"></a>

## AAudioVolume::OnRep_bEnabled

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 219 · prototype

```
void AAudioVolume::OnRep_bEnabled()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318117)

<a id="sym-1309127"></a>

## AAudioVolume::TransformUpdated

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 221 · prototype

```
void AAudioVolume::TransformUpdated(USceneComponent * RootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318115)

<a id="sym-1309128"></a>

## AAudioVolume::AddProxy

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 223 · prototype

```
void AAudioVolume::AddProxy() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318101)

<a id="sym-1309129"></a>

## AAudioVolume::RemoveProxy

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 224 · prototype

```
void AAudioVolume::RemoveProxy() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318105)

<a id="sym-1309130"></a>

## AAudioVolume::UpdateProxy

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 225 · prototype

```
void AAudioVolume::UpdateProxy() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318108)

<a id="sym-1309131"></a>

## AAudioVolume::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 231 · prototype

```
void AAudioVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318124)

<a id="sym-1309132"></a>

## AAudioVolume::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 233 · prototype

```
void AAudioVolume::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318099)

<a id="sym-1309133"></a>

## AAudioVolume::PostUnregisterAllComponents

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 237 · prototype

```
void AAudioVolume::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318112)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1309134"></a>

## AAudioVolume::PostRegisterAllComponents

Source/Runtime/Engine/Classes/Sound/AudioVolume.h, строка 238 · prototype

```
void AAudioVolume::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318113)

<a id="sym-1309135"></a>

## UDialogueSoundWaveProxy::IsPlayable

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 29 · prototype

```
bool UDialogueSoundWaveProxy::IsPlayable() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325396)

Комментарий исходника

```
Returns whether the sound base is set up in a playable manner
```

<a id="sym-1309136"></a>

## UDialogueSoundWaveProxy::GetAttenuationSettingsToApply

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 32 · prototype

```
const FSoundAttenuationSettings * UDialogueSoundWaveProxy::GetAttenuationSettingsToApply() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325397)

Комментарий исходника

```
Returns a pointer to the attenuation settings that are to be applied for this node
```

<a id="sym-1309137"></a>

## UDialogueSoundWaveProxy::GetMaxDistance

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 37 · prototype

```
float UDialogueSoundWaveProxy::GetMaxDistance() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325398)

Комментарий исходника

```
Returns the farthest distance at which the sound could be heard
```

<a id="sym-1309138"></a>

## UDialogueSoundWaveProxy::GetDuration

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 42 · prototype

```
float UDialogueSoundWaveProxy::GetDuration() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325399)

Комментарий исходника

```
Returns the length of the sound
```

<a id="sym-1309139"></a>

## UDialogueSoundWaveProxy::GetVolumeMultiplier

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 44 · prototype

```
float UDialogueSoundWaveProxy::GetVolumeMultiplier()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325400)

<a id="sym-1309140"></a>

## UDialogueSoundWaveProxy::GetPitchMultiplier

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 45 · prototype

```
float UDialogueSoundWaveProxy::GetPitchMultiplier()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325401)

<a id="sym-1309141"></a>

## UDialogueSoundWaveProxy::Parse

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 50 · prototype

```
void UDialogueSoundWaveProxy::Parse(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & AudioComponent,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325402)

Комментарий исходника

```
Parses the Sound to generate the WaveInstances to play
```

<a id="sym-1309142"></a>

## UDialogueSoundWaveProxy::GetSoundClass

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 52 · prototype

```
USoundClass * UDialogueSoundWaveProxy::GetSoundClass() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325403)

<a id="sym-1309143"></a>

## UDialogueSoundWaveProxy::GetCurveData

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 54 · prototype

```
class:UCurveTable * UDialogueSoundWaveProxy::GetCurveData() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325404)

<a id="sym-1309144"></a>

## UDialogueSoundWaveProxy::GetSubtitleText

Source/Runtime/Engine/Classes/Sound/DialogueSoundWaveProxy.h, строка 56 · function

```
const FText & UDialogueSoundWaveProxy::GetSubtitleText() const
```

Границы Ctags · строки 56–59

```
58 Возвращает SubtitleText
```

<a id="sym-1309145"></a>

## FDialogueContext::FDialogueContext

Source/Runtime/Engine/Classes/Sound/DialogueTypes.h, строка 47 · prototype

```
GENERATED_USTRUCT_BODY () FDialogueContext::FDialogueContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1309146"></a>

## FDialogueContext::GetContextHash

Source/Runtime/Engine/Classes/Sound/DialogueTypes.h, строка 58 · prototype

```
FString FDialogueContext::GetContextHash() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325364)

Комментарий исходника

```
Gets a generated hash created from the source and targets.
```

<a id="sym-1309147"></a>

## FDialogueWaveParameter::FDialogueWaveParameter

Source/Runtime/Engine/Classes/Sound/DialogueTypes.h, строка 69 · prototype

```
GENERATED_USTRUCT_BODY () FDialogueWaveParameter::FDialogueWaveParameter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1309148"></a>

## UDialogueVoice::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Sound/DialogueVoice.h, строка 33 · prototype

```
bool UDialogueVoice::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325368)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1309149"></a>

## UDialogueVoice::GetExporterName

Source/Runtime/Engine/Classes/Sound/DialogueVoice.h, строка 34 · prototype

```
FName UDialogueVoice::GetExporterName()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325369)

<a id="sym-1309150"></a>

## UDialogueVoice::GetDesc

Source/Runtime/Engine/Classes/Sound/DialogueVoice.h, строка 35 · prototype

```
FString UDialogueVoice::GetDesc()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325370)

<a id="sym-1309151"></a>

## UDialogueVoice::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Sound/DialogueVoice.h, строка 36 · prototype

```
void UDialogueVoice::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325372)

<a id="sym-1309152"></a>

## UDialogueVoice::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Sound/DialogueVoice.h, строка 38 · prototype

```
void UDialogueVoice::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325371)

<a id="sym-1309153"></a>

## UDialogueVoice::PostDuplicate

Source/Runtime/Engine/Classes/Sound/DialogueVoice.h, строка 40 · prototype

```
void UDialogueVoice::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325373)

<a id="sym-1309154"></a>

## FDialogueContextMapping::FDialogueContextMapping

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 50 · prototype

```
GENERATED_USTRUCT_BODY () FDialogueContextMapping::FDialogueContextMapping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1309155"></a>

## FDialogueContextMapping::GetLocalizationKey

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 73 · prototype

```
FString FDialogueContextMapping::GetLocalizationKey() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325393)

Комментарий исходника

```
Gets the localization key to use for this context mapping
```

<a id="sym-1309156"></a>

## FDialogueContextMapping::GetLocalizationKey

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 74 · prototype

```
FString FDialogueContextMapping::GetLocalizationKey(const FString & InOwnerDialogueWaveKey) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325394)

<a id="sym-1309157"></a>

## operator ==

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 77 · prototype

```
bool operator ==(const FDialogueContextMapping & LHS,const FDialogueContextMapping & RHS)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325390)

<a id="sym-1309158"></a>

## operator !=

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 78 · prototype

```
bool operator !=(const FDialogueContextMapping & LHS,const FDialogueContextMapping & RHS)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325391)

<a id="sym-1309159"></a>

## UDialogueWave::Serialize

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 118 · prototype

```
void UDialogueWave::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325406)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1309160"></a>

## UDialogueWave::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 119 · prototype

```
bool UDialogueWave::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325407)

<a id="sym-1309161"></a>

## UDialogueWave::GetDesc

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 120 · prototype

```
FString UDialogueWave::GetDesc()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325408)

<a id="sym-1309162"></a>

## UDialogueWave::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 121 · prototype

```
void UDialogueWave::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325410)

<a id="sym-1309163"></a>

## UDialogueWave::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 123 · prototype

```
void UDialogueWave::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325409)

<a id="sym-1309164"></a>

## UDialogueWave::PostDuplicate

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 125 · prototype

```
void UDialogueWave::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325411)

<a id="sym-1309165"></a>

## UDialogueWave::PostLoad

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 126 · prototype

```
void UDialogueWave::PostLoad()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325412)

<a id="sym-1309166"></a>

## UDialogueWave::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 129 · prototype

```
void UDialogueWave::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325413)

<a id="sym-1309167"></a>

## UDialogueWave::SupportsContext

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 135 · prototype

```
bool UDialogueWave::SupportsContext(const FDialogueContext & Context) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325414)

Комментарий исходника

```
~ Begin UDialogueWave Interface.
```

<a id="sym-1309168"></a>

## UDialogueWave::GetWaveFromContext

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 136 · prototype

```
USoundBase * UDialogueWave::GetWaveFromContext(const FDialogueContext & Context) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325415)

<a id="sym-1309169"></a>

## UDialogueWave::GetWaveFromContext

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 137 · prototype

```
USoundBase * UDialogueWave::GetWaveFromContext(const FDialogueContextMapping & ContextMapping) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325416)

<a id="sym-1309170"></a>

## UDialogueWave::GetLocalizedSpokenText

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 138 · prototype

```
FText UDialogueWave::GetLocalizedSpokenText() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325417)

<a id="sym-1309171"></a>

## UDialogueWave::GetLocalizedSpokenText

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 139 · prototype

```
FText UDialogueWave::GetLocalizedSpokenText(const FDialogueContext & Context) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325418)

<a id="sym-1309172"></a>

## UDialogueWave::GetLocalizedSpokenText

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 140 · prototype

```
FText UDialogueWave::GetLocalizedSpokenText(const FDialogueContextMapping & ContextMapping) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325419)

<a id="sym-1309173"></a>

## UDialogueWave::GetLocalizedSubtitle

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 141 · prototype

```
FText UDialogueWave::GetLocalizedSubtitle() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325420)

<a id="sym-1309174"></a>

## UDialogueWave::GetLocalizedSubtitle

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 142 · prototype

```
FText UDialogueWave::GetLocalizedSubtitle(const FDialogueContext & Context) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325421)

<a id="sym-1309175"></a>

## UDialogueWave::GetLocalizedSubtitle

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 143 · prototype

```
FText UDialogueWave::GetLocalizedSubtitle(const FDialogueContextMapping & ContextMapping) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325422)

<a id="sym-1309176"></a>

## UDialogueWave::GetContextLocalizationKey

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 144 · prototype

```
FString UDialogueWave::GetContextLocalizationKey(const FDialogueContext & Context) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325423)

<a id="sym-1309177"></a>

## UDialogueWave::GetContextLocalizationKey

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 145 · prototype

```
FString UDialogueWave::GetContextLocalizationKey(const FDialogueContextMapping & ContextMapping) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325424)

<a id="sym-1309178"></a>

## UDialogueWave::GetContextRecordedAudioFilename

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 146 · prototype

```
FString UDialogueWave::GetContextRecordedAudioFilename(const FDialogueContext & Context) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325425)

<a id="sym-1309179"></a>

## UDialogueWave::GetContextRecordedAudioFilename

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 147 · prototype

```
FString UDialogueWave::GetContextRecordedAudioFilename(const FDialogueContextMapping & ContextMapping) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325426)

<a id="sym-1309180"></a>

## UDialogueWave::BuildRecordedAudioFilename

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 148 · prototype

```
FString UDialogueWave::BuildRecordedAudioFilename(const FString & FormatString,const FGuid & DialogueGuid,const FString & DialogueName,const FString & ContextId,const int32 ContextIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325427)

<a id="sym-1309181"></a>

## UDialogueWave::UpdateContext

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 151 · prototype

```
void UDialogueWave::UpdateContext(FDialogueContextMapping & ContextMapping,USoundWave * SoundWave,UDialogueVoice * Speaker,const TArray<UDialogueVoice * > & Targets)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325428)

<a id="sym-1309182"></a>

## UDialogueWave::UpdateMappingProxy

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 155 · prototype

```
void UDialogueWave::UpdateMappingProxy(FDialogueContextMapping & ContextMapping)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325429)

<a id="sym-1309183"></a>

## UDialogueWave::CopySoundBasePropertiesToProxy

Source/Runtime/Engine/Classes/Sound/DialogueWave.h, строка 158 · prototype

```
void UDialogueWave::CopySoundBasePropertiesToProxy(const USoundBase * InSoundBase,USoundBase * Proxy)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325430)

<a id="sym-1309184"></a>

## Audio::ISoundWaveContainer::GetInterfaceId

Source/Runtime/Engine/Classes/Sound/ISoundWaveContainer.h, строка 12 · function

```
FName Audio::ISoundWaveContainer::GetInterfaceId()
```

AST · строки 12–16

```
14 Объявляет — static const FName Name(TEXT("ISoundWaveContainer"));
15 Возвращает Name
```

<a id="sym-1309185"></a>

## Audio::ISoundWaveContainer::~ISoundWaveContainer

Source/Runtime/Engine/Classes/Sound/ISoundWaveContainer.h, строка 18 · prototype

```
Audio::ISoundWaveContainer::~ISoundWaveContainer()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309186"></a>

## Audio::ISoundWaveContainer::GetContainedWaveProxies

Source/Runtime/Engine/Classes/Sound/ISoundWaveContainer.h, строка 20 · prototype

```
TArray<FSoundWaveProxyPtr> Audio::ISoundWaveContainer::GetContainedWaveProxies() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309187"></a>

## Audio::Quartz::PrivateDefs::TQuartzCommandQueue::TQuartzCommandQueue

Source/Runtime/Engine/Classes/Sound/QuartzCommandQueue.h, строка 34 · prototype

```
Audio::Quartz::PrivateDefs::TQuartzCommandQueue::TQuartzCommandQueue()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309188"></a>

## Audio::Quartz::PrivateDefs::TQuartzCommandQueue::~TQuartzCommandQueue

Source/Runtime/Engine/Classes/Sound/QuartzCommandQueue.h, строка 35 · prototype

```
Audio::Quartz::PrivateDefs::TQuartzCommandQueue::~TQuartzCommandQueue()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309189"></a>

## Audio::Quartz::PrivateDefs::TQuartzCommandQueue::PushLambda

Source/Runtime/Engine/Classes/Sound/QuartzCommandQueue.h, строка 43 · function

```
void Audio::Quartz::PrivateDefs::TQuartzCommandQueue::PushLambda(TFunction<void (TargetInterface &)> InLambda)
```

AST · строки 43–46

```
45 Вызывает Queue.ProduceItem(MakeUnique<TCommand<TargetInterface>>(MoveTempIfPossible(InLambda)))
```

<a id="sym-1309190"></a>

## Audio::Quartz::PrivateDefs::TQuartzCommandQueue::PumpCommandQueue

Source/Runtime/Engine/Classes/Sound/QuartzCommandQueue.h, строка 67 · function

```
void Audio::Quartz::PrivateDefs::TQuartzCommandQueue::PumpCommandQueue(IConsumerBase & InListener)
```

AST · строки 67–73

```
69 Вызывает Queue.ConsumeAllFifo([&InListener](TUniquePtr<ICommandBase> InCommand) { InListener.Accept(*InCommand); })
```

<a id="sym-1309191"></a>

## Audio::Quartz::PrivateDefs::TQuartzCommandQueue::PumpCommandQueue::__anonb70d05530102

Source/Runtime/Engine/Classes/Sound/QuartzCommandQueue.h, строка 70 · function

```
Audio::Quartz::PrivateDefs::TQuartzCommandQueue::PumpCommandQueue::__anonb70d05530102(TUniquePtr<ICommandBase> InCommand)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [&InListener]
71 Вызывает InListener.Accept(*InCommand)
```

<a id="sym-1309192"></a>

## Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitorInterface::Visit

Source/Runtime/Engine/Classes/Sound/QuartzCompileTimeVisitor.h, строка 90 · function

```
void Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitorInterface::Visit(Interface &)
```

Границы Ctags · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1309193"></a>

## Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitorInterface::Visit

Source/Runtime/Engine/Classes/Sound/QuartzCompileTimeVisitor.h, строка 102 · function

```
void Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitorInterface::Visit(First &)
```

Границы Ctags · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1309194"></a>

## Audio::Quartz::PrivateDefs::TVisitorPatternBase::IListenerBase::~IListenerBase

Source/Runtime/Engine/Classes/Sound/QuartzCompileTimeVisitor.h, строка 121 · prototype

```
Audio::Quartz::PrivateDefs::TVisitorPatternBase::IListenerBase::~IListenerBase()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309195"></a>

## Audio::Quartz::PrivateDefs::TVisitorPatternBase::IListenerBase::Accept

Source/Runtime/Engine/Classes/Sound/QuartzCompileTimeVisitor.h, строка 122 · prototype

```
void Audio::Quartz::PrivateDefs::TVisitorPatternBase::IListenerBase::Accept(IVisitorBase &)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309196"></a>

## Audio::Quartz::PrivateDefs::TVisitorPatternBase::TElementBase::Accept

Source/Runtime/Engine/Classes/Sound/QuartzCompileTimeVisitor.h, строка 140 · function

```
void Audio::Quartz::PrivateDefs::TVisitorPatternBase::TElementBase::Accept(IVisitorBase & InVisitor)
```

AST · строки 140–143

```
142 Операция — (..., (void)InVisitor.Visit(*static_cast<ListenerInterfaces*>(this)))
```

<a id="sym-1309197"></a>

## Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitWithLambda::TVisitWithLambda

Source/Runtime/Engine/Classes/Sound/QuartzCompileTimeVisitor.h, строка 160 · prototype

```
Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitWithLambda::TVisitWithLambda()
```

Явное объявление · строки 160–160

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1309198"></a>

## Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitWithLambda::TVisitWithLambda

Source/Runtime/Engine/Classes/Sound/QuartzCompileTimeVisitor.h, строка 162 · function

```
Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitWithLambda::TVisitWithLambda(TFunction<void (TargetInterface &)> InLambda)
```

AST · строки 162–164

```
163 Инициализирует — : Lambda (MoveTempIfPossible(InLambda))
164 Пустое тело функции.
```

<a id="sym-1309199"></a>

## Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitWithLambda::~TVisitWithLambda

Source/Runtime/Engine/Classes/Sound/QuartzCompileTimeVisitor.h, строка 166 · prototype

```
Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitWithLambda::~TVisitWithLambda()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309200"></a>

## Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitWithLambda::Visit

Source/Runtime/Engine/Classes/Sound/QuartzCompileTimeVisitor.h, строка 168 · function

```
void Audio::Quartz::PrivateDefs::TVisitorPatternBase::TVisitWithLambda::Visit(TargetInterface & InTarget)
```

AST · строки 168–174

```
170 Если (Lambda)
172   Вызывает Lambda(InTarget)
```

<a id="sym-1309201"></a>

## Audio::FQuartzQueueCommandData::FQuartzQueueCommandData

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 38 · function

```
Audio::FQuartzQueueCommandData::FQuartzQueueCommandData(const FAudioComponentCommandInfo & InAudioComponentCommandInfo,FName InClockName)
```

AST · строки 38–41

```
39 Инициализирует — : AudioComponentCommandInfo(InAudioComponentCommandInfo) , ClockName(InClockName)
41 Пустое тело функции.
```

<a id="sym-1309202"></a>

## Audio::Quartz::IMetronomeEventListener::~IMetronomeEventListener

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 50 · prototype

```
Audio::Quartz::IMetronomeEventListener::~IMetronomeEventListener()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309203"></a>

## Audio::Quartz::IMetronomeEventListener::OnMetronomeEvent

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 51 · prototype

```
void Audio::Quartz::IMetronomeEventListener::OnMetronomeEvent(const FQuartzMetronomeDelegateData &)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309204"></a>

## Audio::Quartz::ICommandListener::~ICommandListener

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 57 · prototype

```
Audio::Quartz::ICommandListener::~ICommandListener()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309205"></a>

## Audio::Quartz::ICommandListener::OnCommandEvent

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 58 · prototype

```
void Audio::Quartz::ICommandListener::OnCommandEvent(const FQuartzQuantizedCommandDelegateData &)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309206"></a>

## Audio::Quartz::IQueueCommandListener::~IQueueCommandListener

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 64 · prototype

```
Audio::Quartz::IQueueCommandListener::~IQueueCommandListener()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309207"></a>

## Audio::Quartz::IQueueCommandListener::OnQueueCommandEvent

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 65 · prototype

```
void Audio::Quartz::IQueueCommandListener::OnQueueCommandEvent(const FQuartzQueueCommandData &)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309208"></a>

## Audio::Quartz::IQuartzClock::~IQuartzClock

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 71 · prototype

```
Audio::Quartz::IQuartzClock::~IQuartzClock()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309209"></a>

## Audio::Quartz::IQuartzClock::Resume

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 74 · prototype

```
void Audio::Quartz::IQuartzClock::Resume()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309210"></a>

## Audio::Quartz::IQuartzClock::Pause

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 75 · prototype

```
void Audio::Quartz::IQuartzClock::Pause()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309211"></a>

## Audio::Quartz::IQuartzClock::Restart

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 76 · prototype

```
void Audio::Quartz::IQuartzClock::Restart(bool bPause=true)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309212"></a>

## Audio::Quartz::IQuartzClock::Stop

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 77 · prototype

```
void Audio::Quartz::IQuartzClock::Stop(bool CancelPendingEvents)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309213"></a>

## Audio::Quartz::IQuartzClock::SubscribeToTimeDivision

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 80 · prototype

```
void Audio::Quartz::IQuartzClock::SubscribeToTimeDivision(FQuartzGameThreadSubscriber InSubscriber,EQuartzCommandQuantization InQuantizationBoundary)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309214"></a>

## Audio::Quartz::IQuartzClock::SubscribeToAllTimeDivisions

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 81 · prototype

```
void Audio::Quartz::IQuartzClock::SubscribeToAllTimeDivisions(FQuartzGameThreadSubscriber InSubscriber)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309215"></a>

## Audio::Quartz::IQuartzClock::UnsubscribeFromTimeDivision

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 82 · prototype

```
void Audio::Quartz::IQuartzClock::UnsubscribeFromTimeDivision(FQuartzGameThreadSubscriber InSubscriber,EQuartzCommandQuantization InQuantizationBoundary)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309216"></a>

## Audio::Quartz::IQuartzClock::UnsubscribeFromAllTimeDivisions

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 83 · prototype

```
void Audio::Quartz::IQuartzClock::UnsubscribeFromAllTimeDivisions(FQuartzGameThreadSubscriber InSubscriber)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309217"></a>

## Audio::Quartz::IQuartzClock::AddQuantizedCommand

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 86 · prototype

```
void Audio::Quartz::IQuartzClock::AddQuantizedCommand(FQuartzQuantizedRequestData & InQuantizedRequestData)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309218"></a>

## Audio::Quartz::IQuartzClock::AddQuantizedCommand

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 87 · prototype

```
void Audio::Quartz::IQuartzClock::AddQuantizedCommand(FQuartzQuantizedCommandInitInfo & InQuantizationCommandInitInfo)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309219"></a>

## Audio::Quartz::IQuartzClock::AddQuantizedCommand

Source/Runtime/Engine/Classes/Sound/QuartzInterfaces.h, строка 88 · prototype

```
void Audio::Quartz::IQuartzClock::AddQuantizedCommand(FQuartzQuantizationBoundary InQuantizationBoundary,TSharedPtr<IQuartzQuantizedCommand> InNewEvent)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309220"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioQuartz)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1309221"></a>

## TimeSignatureQuantizationToCommandQuantization

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 14 · function

```
EQuartzCommandQuantization TimeSignatureQuantizationToCommandQuantization(const EQuartzTimeSignatureQuantization & BeatType)
```

AST · строки 14–36

```
16 Выбор ветви — switch (BeatType)
18   Ветка EQuartzTimeSignatureQuantization::HalfNote
19     Возвращает EQuartzCommandQuantization::HalfNote
21   Ветка EQuartzTimeSignatureQuantization::QuarterNote
22     Возвращает EQuartzCommandQuantization::QuarterNote
24   Ветка EQuartzTimeSignatureQuantization::EighthNote
25     Возвращает EQuartzCommandQuantization::EighthNote
27   Ветка EQuartzTimeSignatureQuantization::SixteenthNote
28     Возвращает EQuartzCommandQuantization::SixteenthNote
30   Ветка EQuartzTimeSignatureQuantization::ThirtySecondNote
31     Возвращает EQuartzCommandQuantization::ThirtySecondNote
33   Ветка default
34     Возвращает EQuartzCommandQuantization::Count
```

<a id="sym-1309222"></a>

## FQuartzTimeSignature::FQuartzTimeSignature

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 38 · function

```
FQuartzTimeSignature::FQuartzTimeSignature(const FQuartzTimeSignature & Other)
```

AST · строки 38–43

```
39 Инициализирует — : NumBeats(Other.NumBeats) , BeatType(Other.BeatType) , OptionalPulseOverride(Other.OptionalPulseOverride)
42 Пустое тело функции.
```

<a id="sym-1309223"></a>

## FQuartzTimeSignature::operator =

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 45 · function

```
FQuartzTimeSignature & FQuartzTimeSignature::operator =(const FQuartzTimeSignature & Other)
```

Границы Ctags · строки 45–52

```
47 Записывает в NumBeats значение Other.NumBeats
48 Записывает в BeatType значение Other.BeatType
49 Записывает в OptionalPulseOverride значение Other.OptionalPulseOverride
51 Возвращает *this
```

<a id="sym-1309224"></a>

## FQuartzTimeSignature::operator ==

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 54 · function

```
bool FQuartzTimeSignature::operator ==(const FQuartzTimeSignature & Other) const
```

AST · строки 54–79

```
56 Объявляет — bool Result = (NumBeats == Other.NumBeats);
57 Обновляет Result операцией &= с (BeatType == Other.BeatType)
58 Обновляет Result операцией &= с (OptionalPulseOverride.Num() == Other.OptionalPulseOverride.Num())
60 Объявляет — const int32 NumPulseEntries = OptionalPulseOverride.Num();
63 Если (Result && NumPulseEntries)
65   Цикл — for (int32 i = 0; i < NumPulseEntries; ++i)
67     Объявляет — const bool NumPulsesMatch = (OptionalPulseOverride[i].NumberOfPulses == Other.OptionalPulseOverride[i].NumberOfPulses);
68     Объявляет — const bool DurationsMatch = (OptionalPulseOverride[i].PulseDuration == Other.OptionalPulseOverride[i].PulseDuration);
70     Если (!(NumPulsesMatch && DurationsMatch))
72       Записывает в Result значение false
73       Выходит из ближайшего цикла или switch — break;
78 Возвращает Result
```

<a id="sym-1309225"></a>

## FQuartLatencyTracker::FQuartLatencyTracker

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 82 · function

```
FQuartLatencyTracker::FQuartLatencyTracker()
```

AST · строки 82–86

```
83 Инициализирует — : Min(TNumericLimits<float>::Max()) , Max(TNumericLimits<float>::Min())
85 Пустое тело функции.
```

<a id="sym-1309226"></a>

## FQuartLatencyTracker::PushLatencyTrackerResult

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 88 · function

```
void FQuartLatencyTracker::PushLatencyTrackerResult(const double & InResult)
```

AST · строки 88–98

```
90 Вызывает ResultQueue.Enqueue((float)InResult)
92 Если (!IsInGameThread())
94   Завершает вызов без значения
97 Вызывает DigestQueue()
```

<a id="sym-1309227"></a>

## FQuartLatencyTracker::GetLifetimeAverageLatency

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 100 · function

```
float FQuartLatencyTracker::GetLifetimeAverageLatency()
```

AST · строки 100–108

```
102 Если (IsInGameThread())
104   Вызывает DigestQueue()
107 Возвращает LifetimeAverage
```

<a id="sym-1309228"></a>

## FQuartLatencyTracker::GetMinLatency

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 110 · function

```
float FQuartLatencyTracker::GetMinLatency()
```

AST · строки 110–118

```
112 Если (IsInGameThread())
114   Вызывает DigestQueue()
117 Возвращает Min
```

<a id="sym-1309229"></a>

## FQuartLatencyTracker::GetMaxLatency

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 120 · function

```
float FQuartLatencyTracker::GetMaxLatency()
```

AST · строки 120–128

```
122 Если (IsInGameThread())
124   Вызывает DigestQueue()
127 Возвращает Max
```

<a id="sym-1309230"></a>

## FQuartLatencyTracker::PushSingleResult

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 130 · function

```
void FQuartLatencyTracker::PushSingleResult(const double & InResult)
```

AST · строки 130–143

```
132 Если (++NumEntries == 0)
134   Записывает в LifetimeAverage значение (float)InResult
136 Иначе
138   Записывает в LifetimeAverage значение (LifetimeAverage * (NumEntries - 1) + (float)InResult) / NumEntries
141 Записывает в Min значение FMath::Min(Min, (float)InResult)
142 Записывает в Max значение FMath::Max(Max, (float)InResult)
```

<a id="sym-1309231"></a>

## FQuartLatencyTracker::DigestQueue

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 145 · function

```
void FQuartLatencyTracker::DigestQueue()
```

AST · строки 145–154

```
147 Вызывает check(IsInGameThread())
149 Объявляет — float Result;
150 Цикл с условием — while (ResultQueue.Dequeue(Result))
152   Вызывает PushSingleResult(Result)
```

<a id="sym-1309232"></a>

## EnumToString

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 156 · function

```
FString EnumToString(EQuartzCommandQuantization inEnum)
```

AST · строки 156–205

```
158 Выбор ветви — switch (inEnum)
160   Ветка EQuartzCommandQuantization::Bar
161     Возвращает (TEXT("Bar"))
162   Ветка EQuartzCommandQuantization::Beat
163     Возвращает (TEXT("Beat"))
165   Ветка EQuartzCommandQuantization::ThirtySecondNote
166     Возвращает (TEXT("ThirtySecondNote"))
167   Ветка EQuartzCommandQuantization::SixteenthNote
168     Возвращает (TEXT("SixteenthNote"))
169   Ветка EQuartzCommandQuantization::EighthNote
170     Возвращает (TEXT("EighthNote"))
171   Ветка EQuartzCommandQuantization::QuarterNote
172     Возвращает (TEXT("QuarterNote"))
173   Ветка EQuartzCommandQuantization::HalfNote
174     Возвращает (TEXT("HalfNote"))
175   Ветка EQuartzCommandQuantization::WholeNote
176     Возвращает (TEXT("WholeNote"))
178   Ветка EQuartzCommandQuantization::DottedSixteenthNote
179     Возвращает (TEXT("DottedSixteenthNote"))
180   Ветка EQuartzCommandQuantization::DottedEighthNote
181     Возвращает (TEXT("DottedEighthNote"))
182   Ветка EQuartzCommandQuantization::DottedQuarterNote
183     Возвращает (TEXT("DottedQuarterNote"))
184   Ветка EQuartzCommandQuantization::DottedHalfNote
185     Возвращает (TEXT("DottedHalfNote"))
186   Ветка EQuartzCommandQuantization::DottedWholeNote
187     Возвращает (TEXT("WholeNote"))
189   Ветка EQuartzCommandQuantization::SixteenthNoteTriplet
190     Возвращает (TEXT("SixteenthNoteTriplet"))
191   Ветка EQuartzCommandQuantization::EighthNoteTriplet
192     Возвращает (TEXT("EighthNoteTriplet"))
193   Ветка EQuartzCommandQuantization::QuarterNoteTriplet
194     Возвращает (TEXT("QuarterNoteTriplet"))
195   Ветка EQuartzCommandQuantization::HalfNoteTriplet
196     Возвращает (TEXT("HalfNoteTriplet"))
198   Ветка EQuartzCommandQuantization::None
199     Возвращает (TEXT("None"))
201   Ветка default
202     Возвращает {}
```

<a id="sym-1309233"></a>

## EnumToString

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 207 · function

```
FString EnumToString(EQuarztQuantizationReference inEnum)
```

AST · строки 207–222

```
209 Выбор ветви — switch (inEnum)
211   Ветка EQuarztQuantizationReference::BarRelative
212     Возвращает (TEXT("BarRelative"))
213   Ветка EQuarztQuantizationReference::TransportRelative
214     Возвращает (TEXT("TransportRelative"))
215   Ветка EQuarztQuantizationReference::CurrentTimeRelative
216     Возвращает (TEXT("CurrentTimeRelative"))
218   Ветка default
219     Возвращает {}
```

<a id="sym-1309234"></a>

## FQuartzQuantizationBoundary::ToString

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 224 · function

```
FString FQuartzQuantizationBoundary::ToString() const
```

AST · строки 224–234

```
226 Объявляет — FString String;
228 Вызывает String .Append(*FString::Printf(TEXT("Quant:(%s) - "), *EnumToString(Quantization))) .Append(*FString::Printf(TEXT("Mult:(%f) - "), Multiplier)) .Append(*FString::Printf(TEXT("Ref:(%s)"), *EnumToString(CountingReferencePoint)))
233 Возвращает String
```

<a id="sym-1309235"></a>

## Audio::FQuartzClockTickRate::FQuartzClockTickRate

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 239 · function

```
Audio::FQuartzClockTickRate::FQuartzClockTickRate()
```

Передаёт управление SetBeatsPerMinute с аргументами 60.0. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает SetBeatsPerMinute(60.0)
```

<a id="sym-1309236"></a>

## Audio::FQuartzClockTickRate::SetFramesPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 244 · function

```
void Audio::FQuartzClockTickRate::SetFramesPerTick(int32 InNewFramesPerTick)
```

AST · строки 244–254

```
246 Если (InNewFramesPerTick < 1)
248   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Quartz Metronme requires at least 1 frame per tick, clamping request")
249   Записывает в InNewFramesPerTick значение 1
252 Записывает в FramesPerTick значение (double)InNewFramesPerTick
253 Вызывает RecalculateDurationsBasedOnFramesPerTick()
```

<a id="sym-1309237"></a>

## Audio::FQuartzClockTickRate::SetMillisecondsPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 256 · function

```
void Audio::FQuartzClockTickRate::SetMillisecondsPerTick(double InNewMillisecondsPerTick)
```

AST · строки 256–260

```
258 Записывает в FramesPerTick значение FMath::Max(1.0, (InNewMillisecondsPerTick * SampleRate) / 1000.0)
259 Вызывает RecalculateDurationsBasedOnFramesPerTick()
```

<a id="sym-1309238"></a>

## Audio::FQuartzClockTickRate::SetThirtySecondNotesPerMinute

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 262 · function

```
void Audio::FQuartzClockTickRate::SetThirtySecondNotesPerMinute(double InNewThirtySecondNotesPerMinute)
```

AST · строки 262–268

```
264 Вызывает check(InNewThirtySecondNotesPerMinute > 0)
266 Записывает в FramesPerTick значение FMath::Max(1.0, (60. * SampleRate ) / InNewThirtySecondNotesPerMinute)
267 Вызывает RecalculateDurationsBasedOnFramesPerTick()
```

<a id="sym-1309239"></a>

## Audio::FQuartzClockTickRate::SetBeatsPerMinute

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 270 · function

```
void Audio::FQuartzClockTickRate::SetBeatsPerMinute(double InNewBeatsPerMinute)
```

AST · строки 270–281

```
279 Записывает в FramesPerTick значение FMath::Max(1.0, (7.5 * SampleRate) / InNewBeatsPerMinute)
280 Вызывает RecalculateDurationsBasedOnFramesPerTick()
```

<a id="sym-1309240"></a>

## Audio::FQuartzClockTickRate::SetSampleRate

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 283 · function

```
void Audio::FQuartzClockTickRate::SetSampleRate(double InNewSampleRate)
```

AST · строки 283–291

```
285 Вызывает check(InNewSampleRate >= 0)
287 Записывает в FramesPerTick значение FMath::Max(1.0, (InNewSampleRate / SampleRate) * FramesPerTick)
288 Записывает в SampleRate значение InNewSampleRate
290 Вызывает RecalculateDurationsBasedOnFramesPerTick()
```

<a id="sym-1309241"></a>

## Audio::FQuartzClockTickRate::GetFramesPerDuration

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 293 · function

```
double Audio::FQuartzClockTickRate::GetFramesPerDuration(EQuartzCommandQuantization InDuration) const
```

AST · строки 293–362

```
295 Объявляет — const double FramesPerDotted16th = FramesPerTick * 3.0;
296 Объявляет — const double FramesPer16thTriplet = 4.0 * FramesPerTick / 3.0;
298 Выбор ветви — switch (InDuration)
300   Ветка EQuartzCommandQuantization::None
301     Возвращает 0
304   Ветка EQuartzCommandQuantization::Tick
305   Ветка EQuartzCommandQuantization::ThirtySecondNote
306     Возвращает FramesPerTick
308   Ветка EQuartzCommandQuantization::SixteenthNote
309     Возвращает FramesPerTick * 2.0
311   Ветка EQuartzCommandQuantization::EighthNote
312     Возвращает FramesPerTick * 4.0
314   Ветка EQuartzCommandQuantization::Beat
315   Ветка EQuartzCommandQuantization::QuarterNote
316     Возвращает FramesPerTick * 8.0
318   Ветка EQuartzCommandQuantization::HalfNote
319     Возвращает FramesPerTick * 16.0
321   Ветка EQuartzCommandQuantization::Bar
322   Ветка EQuartzCommandQuantization::WholeNote
323     Возвращает FramesPerTick * 32.0
326   Ветка EQuartzCommandQuantization::DottedSixteenthNote
327     Возвращает FramesPerDotted16th
329   Ветка EQuartzCommandQuantization::DottedEighthNote
330     Возвращает FramesPerDotted16th * 2.0
332   Ветка EQuartzCommandQuantization::DottedQuarterNote
333     Возвращает FramesPerDotted16th * 4.0
335   Ветка EQuartzCommandQuantization::DottedHalfNote
336     Возвращает FramesPerDotted16th * 8.0
338   Ветка EQuartzCommandQuantization::DottedWholeNote
339     Возвращает FramesPerDotted16th * 16.0
343   Ветка EQuartzCommandQuantization::SixteenthNoteTriplet
344     Возвращает FramesPer16thTriplet
346   Ветка EQuartzCommandQuantization::EighthNoteTriplet
347     Возвращает FramesPer16thTriplet * 2.0
349   Ветка EQuartzCommandQuantization::QuarterNoteTriplet
350     Возвращает FramesPer16thTriplet * 4.0
352   Ветка EQuartzCommandQuantization::HalfNoteTriplet
353     Возвращает FramesPer16thTriplet * 8.0
356   Ветка default
357     Вызывает checkf(false, TEXT("Unexpected EAudioMixerCommandQuantization: Need to update switch statement for new quantization enumeration?"))
358     Выходит из ближайшего цикла или switch — break;
361 Возвращает INVALID_DURATION
```

<a id="sym-1309242"></a>

## Audio::FQuartzClockTickRate::GetFramesPerDuration

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 364 · function

```
double Audio::FQuartzClockTickRate::GetFramesPerDuration(EQuartzTimeSignatureQuantization InDuration) const
```

AST · строки 364–389

```
366 Выбор ветви — switch (InDuration)
368   Ветка EQuartzTimeSignatureQuantization::HalfNote
369     Возвращает GetFramesPerDuration(EQuartzCommandQuantization::HalfNote)
371   Ветка EQuartzTimeSignatureQuantization::QuarterNote
372     Возвращает GetFramesPerDuration(EQuartzCommandQuantization::QuarterNote)
374   Ветка EQuartzTimeSignatureQuantization::EighthNote
375     Возвращает GetFramesPerDuration(EQuartzCommandQuantization::EighthNote)
377   Ветка EQuartzTimeSignatureQuantization::SixteenthNote
378     Возвращает GetFramesPerDuration(EQuartzCommandQuantization::SixteenthNote)
380   Ветка EQuartzTimeSignatureQuantization::ThirtySecondNote
381     Возвращает GetFramesPerDuration(EQuartzCommandQuantization::ThirtySecondNote)
383   Ветка default
384     Вызывает checkf(false, TEXT("Unexpected EQuartzTimeSignatureQuantization: Need to update switch statement for new quantization enumeration?"))
385     Выходит из ближайшего цикла или switch — break;
388 Возвращает INVALID_DURATION
```

<a id="sym-1309243"></a>

## Audio::FQuartzClockTickRate::IsValid

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 391 · function

```
bool Audio::FQuartzClockTickRate::IsValid(int32 InEventResolutionThreshold) const
```

AST · строки 391–403

```
393 Вызывает ensureMsgf(InEventResolutionThreshold > 0 , TEXT("Querying a the validity of an FQuartzClockTickRate object w/ a zero or negative threshold of (%i)") , InEventResolutionThreshold)
397 Если (FramesPerTick < InEventResolutionThreshold)
399   Возвращает false
402 Возвращает true
```

<a id="sym-1309244"></a>

## Audio::FQuartzClockTickRate::IsSameTickRate

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 405 · function

```
bool Audio::FQuartzClockTickRate::IsSameTickRate(const FQuartzClockTickRate & Other,bool bAccountForDifferentSampleRates) const
```

AST · строки 405–437

```
407 Если (!bAccountForDifferentSampleRates)
409   Объявляет — const bool Result = FramesPerTick == Other.FramesPerTick;
412   Вызывает checkSlow(!Result || (FMath::IsNearlyEqual(MillisecondsPerTick, Other.MillisecondsPerTick) && FMath::IsNearlyEqual(ThirtySecondNotesPerMinute, Other.ThirtySecondNotesPerMinute) && FMath::IsNearlyEqual(BeatsPerMinute, Other.BeatsPerMinute) && FMath::IsNearlyEqual(SampleRate, Other.SampleRate)))
418   Возвращает Result
420 Иначе
423   Объявляет — FQuartzClockTickRate TempTickRate = Other;
424   Вызывает TempTickRate.SetSampleRate(SampleRate)
426   Объявляет — const bool Result = FramesPerTick == TempTickRate.FramesPerTick;
429   Вызывает checkSlow(!Result || (FMath::IsNearlyEqual(MillisecondsPerTick, TempTickRate.MillisecondsPerTick) && FMath::IsNearlyEqual(ThirtySecondNotesPerMinute, TempTickRate.ThirtySecondNotesPerMinute) && FMath::IsNearlyEqual(BeatsPerMinute, TempTickRate.BeatsPerMinute) && FMath::IsNearlyEqual(SampleRate, TempTickRate.SampleRate)))
435   Возвращает Result
```

<a id="sym-1309245"></a>

## Audio::FQuartzClockTickRate::RecalculateDurationsBasedOnFramesPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 439 · function

```
void Audio::FQuartzClockTickRate::RecalculateDurationsBasedOnFramesPerTick()
```

AST · строки 439–448

```
441 Вызывает check(FramesPerTick > 0.0)
442 Вызывает check(SampleRate > 0.0)
444 Записывает в SecondsPerTick значение FramesPerTick / SampleRate
445 Записывает в MillisecondsPerTick значение SecondsPerTick * 1000.0
446 Записывает в ThirtySecondNotesPerMinute значение (60.0 * SampleRate) / FramesPerTick
447 Записывает в BeatsPerMinute значение ThirtySecondNotesPerMinute / 8.0
```

<a id="sym-1309246"></a>

## Audio::FQuartzClockTickRate::SetSecondsPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 451 · function

```
void Audio::FQuartzClockTickRate::SetSecondsPerTick(double InNewSecondsPerTick)
```

Передаёт управление SetMillisecondsPerTick с аргументами InNewSecondsPerTick * 1000.0. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает SetMillisecondsPerTick(InNewSecondsPerTick * 1000.0)
```

<a id="sym-1309247"></a>

## Audio::FQuartzQuantizedCommandInitInfo::FQuartzQuantizedCommandInitInfo

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 457 · function

```
Audio::FQuartzQuantizedCommandInitInfo::FQuartzQuantizedCommandInitInfo(const FQuartzQuantizedRequestData & RHS,float InSampleRate,int32 InSourceID)
```

AST · строки 457–472

```
462 Инициализирует — : ClockName(RHS.ClockName) , OtherClockName(RHS.OtherClockName) , QuantizedCommandPtr(RHS.QuantizedCommandPtr) , QuantizationBoundary(RHS.QuantizationBoundary) , GameThreadSubscribers(RHS.GameThreadSubscribers) , GameThreadDelegateID(RHS.GameThreadDelegateID) , OwningClockPointer(nullptr) , SampleRate(InSampleRate) , SourceID(InSourceID)
471 Пустое тело функции.
```

<a id="sym-1309248"></a>

## Audio::IQuartzQuantizedCommand::IQuartzQuantizedCommand

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 474 · prototype

```
Audio::IQuartzQuantizedCommand::IQuartzQuantizedCommand()
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309249"></a>

## Audio::IQuartzQuantizedCommand::~IQuartzQuantizedCommand

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 475 · prototype

```
Audio::IQuartzQuantizedCommand::~IQuartzQuantizedCommand()
```

Явное объявление · строки 475–475

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309250"></a>

## Audio::IQuartzQuantizedCommand::GetDeepCopyOfDerivedObject

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 477 · function

```
TSharedPtr<IQuartzQuantizedCommand> Audio::IQuartzQuantizedCommand::GetDeepCopyOfDerivedObject() const
```

AST · строки 477–482

```
480 Вызывает checkSlow(false)
481 Возвращает nullptr
```

<a id="sym-1309251"></a>

## Audio::IQuartzQuantizedCommand::AddSubscriber

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 484 · function

```
void Audio::IQuartzQuantizedCommand::AddSubscriber(FQuartzGameThreadSubscriber InSubscriber)
```

Передаёт управление GameThreadSubscribers.AddUnique с аргументами InSubscriber. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает GameThreadSubscribers.AddUnique(InSubscriber)
```

<a id="sym-1309252"></a>

## Audio::IQuartzQuantizedCommand::OnQueued

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 489 · function

```
void Audio::IQuartzQuantizedCommand::OnQueued(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

AST · строки 489–517

```
491 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzQuantizedCommand::OnQueued)
493 Если (Audio::FMixerDevice* MixerDevice = InCommandInitInfo.OwningClockPointer->GetMixerDevice())
495   Вызывает MixerDevice->QuantizedEventClockManager.PushLatencyTrackerResult(FQuartzCrossThreadMessage::RequestReceived())
498 Вызывает GameThreadSubscribers.Append(InCommandInitInfo.GameThreadSubscribers)
499 Записывает в GameThreadDelegateID значение InCommandInitInfo.GameThreadDelegateID
501 Если (GameThreadSubscribers.Num())
503   Объявляет — FQuartzQuantizedCommandDelegateData Data;
505   Записывает в Data.CommandType значение GetCommandType()
506   Записывает в Data.DelegateSubType значение EQuartzCommandDelegateSubType::CommandOnQueued
507   Записывает в Data.DelegateID значение GameThreadDelegateID
509   Перебор — for (auto& Subscriber : GameThreadSubscribers)
511     Вызывает Subscriber.PushEvent(Data)
515 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "OnQueued() called for quantized event type: [%ls]", *GetCommandName().ToString())
516 Вызывает OnQueuedCustom(InCommandInitInfo)
```

<a id="sym-1309253"></a>

## Audio::IQuartzQuantizedCommand::OnScheduled

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 519 · function

```
void Audio::IQuartzQuantizedCommand::OnScheduled(const FQuartzClockTickRate & InTickRate)
```

AST · строки 519–525

```
521 Перебор — for(auto& Subscriber : GameThreadSubscribers)
523   Вызывает Subscriber.FinalizeOffset(InTickRate)
```

<a id="sym-1309254"></a>

## Audio::IQuartzQuantizedCommand::Update

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 527 · function

```
void Audio::IQuartzQuantizedCommand::Update(int32 NumFramesUntilDeadline)
```

AST · строки 527–546

```
529 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzQuantizedCommand::Countdown)
531 Объявляет — FQuartzQuantizedCommandDelegateData Data;
532 Записывает в Data.CommandType значение GetCommandType()
533 Записывает в Data.DelegateSubType значение EQuartzCommandDelegateSubType::CommandOnAboutToStart
534 Записывает в Data.DelegateID значение GameThreadDelegateID
536 Перебор — for(auto& Subscriber : GameThreadSubscribers)
539   Объявляет — const int32 NumFramesOfAnticipation = Subscriber.GetOffsetAsAudioFrames();
540   Если (!Subscriber.HasBeenNotifiedOfAboutToStart() && (NumFramesOfAnticipation >= NumFramesUntilDeadline))
543     Вызывает Subscriber.PushEvent(Data)
```

<a id="sym-1309255"></a>

## Audio::IQuartzQuantizedCommand::FailedToQueue

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 548 · function

```
void Audio::IQuartzQuantizedCommand::FailedToQueue(FQuartzQuantizedRequestData & InGameThreadData)
```

AST · строки 548–570

```
550 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzQuantizedCommand::FailedToQueue)
552 Вызывает GameThreadSubscribers.Append(InGameThreadData.GameThreadSubscribers)
553 Записывает в GameThreadDelegateID значение InGameThreadData.GameThreadDelegateID
555 Если (GameThreadSubscribers.Num())
557   Объявляет — FQuartzQuantizedCommandDelegateData Data;
558   Записывает в Data.CommandType значение GetCommandType()
559   Записывает в Data.DelegateSubType значение EQuartzCommandDelegateSubType::CommandOnFailedToQueue
560   Записывает в Data.DelegateID значение GameThreadDelegateID
562   Перебор — for (auto& Subscriber : GameThreadSubscribers)
564     Вызывает Subscriber.PushEvent(Data)
568 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "FailedToQueue() called for quantized event type: [%ls]", *GetCommandName().ToString())
569 Вызывает FailedToQueueCustom()
```

<a id="sym-1309256"></a>

## Audio::IQuartzQuantizedCommand::AboutToStart

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 572 · function

```
void Audio::IQuartzQuantizedCommand::AboutToStart()
```

AST · строки 572–592

```
574 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzQuantizedCommand::AboutToStart)
576 Объявляет — FQuartzQuantizedCommandDelegateData Data;
577 Записывает в Data.CommandType значение GetCommandType()
578 Записывает в Data.DelegateSubType значение EQuartzCommandDelegateSubType::CommandOnAboutToStart
579 Записывает в Data.DelegateID значение GameThreadDelegateID
581 Перебор — for(auto& Subscriber : GameThreadSubscribers)
584   Если (!Subscriber.HasBeenNotifiedOfAboutToStart())
586     Вызывает Subscriber.PushEvent(Data)
590 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "AboutToStart() called for quantized event type: [%ls]", *GetCommandName().ToString())
591 Вызывает AboutToStartCustom()
```

<a id="sym-1309257"></a>

## Audio::IQuartzQuantizedCommand::OnFinalCallback

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 594 · function

```
void Audio::IQuartzQuantizedCommand::OnFinalCallback(int32 InNumFramesLeft)
```

AST · строки 594–613

```
596 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzQuantizedCommand::OnFinalCallback)
597 Если (GameThreadSubscribers.Num())
599   Объявляет — FQuartzQuantizedCommandDelegateData OnStartedData;
601   Записывает в OnStartedData.CommandType значение GetCommandType()
602   Записывает в OnStartedData.DelegateSubType значение EQuartzCommandDelegateSubType::CommandOnStarted
603   Записывает в OnStartedData.DelegateID значение GameThreadDelegateID
605   Перебор — for (auto& Subscriber : GameThreadSubscribers)
607     Вызывает Subscriber.PushEvent(OnStartedData)
611 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "OnFinalCallback() called for quantized event type: [%ls]", *GetCommandName().ToString())
612 Вызывает OnFinalCallbackCustom(InNumFramesLeft)
```

<a id="sym-1309258"></a>

## Audio::IQuartzQuantizedCommand::OnClockPaused

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 615 · function

```
void Audio::IQuartzQuantizedCommand::OnClockPaused()
```

AST · строки 615–620

```
617 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzQuantizedCommand::OnClockPaused)
618 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "OnClockPaused() called for quantized event type: [%ls]", *GetCommandName().ToString())
619 Вызывает OnClockPausedCustom()
```

<a id="sym-1309259"></a>

## Audio::IQuartzQuantizedCommand::OnClockStarted

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 622 · function

```
void Audio::IQuartzQuantizedCommand::OnClockStarted()
```

AST · строки 622–627

```
624 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzQuantizedCommand::OnClockStarted)
625 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "OnClockStarted() called for quantized event type: [%ls]", *GetCommandName().ToString())
626 Вызывает OnClockStartedCustom()
```

<a id="sym-1309260"></a>

## Audio::IQuartzQuantizedCommand::Cancel

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 629 · function

```
void Audio::IQuartzQuantizedCommand::Cancel()
```

AST · строки 629–645

```
631 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzQuantizedCommand::Cancel)
632 Объявляет — FQuartzQuantizedCommandDelegateData Data;
634 Записывает в Data.CommandType значение GetCommandType()
635 Записывает в Data.DelegateSubType значение EQuartzCommandDelegateSubType::CommandOnCanceled
636 Записывает в Data.DelegateID значение GameThreadDelegateID
638 Перебор — for (auto& Subscriber : GameThreadSubscribers)
640   Вызывает Subscriber.PushEvent(Data)
643 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "Cancel() called for quantized event type: [%ls]", *GetCommandName().ToString())
644 Вызывает CancelCustom()
```

<a id="sym-1309261"></a>

## Audio::FQuartzQuantizedCommandHandle::Cancel

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 648 · function

```
bool Audio::FQuartzQuantizedCommandHandle::Cancel()
```

AST · строки 648–660

```
650 Вызывает checkSlow(MixerDevice)
651 Вызывает checkSlow(MixerDevice->IsAudioRenderingThread())
653 Если (CommandPtr && !OwningClockName.IsNone())
655   Вызывает UE_LOGF(LogAudioQuartz, Verbose, "OnQueued() called for quantized event type: [%ls]", *CommandPtr->GetCommandName().ToString())
656   Возвращает MixerDevice->QuantizedEventClockManager.CancelCommandOnClock(OwningClockName, CommandPtr)
659 Возвращает false
```

<a id="sym-1309262"></a>

## Audio::FQuartzQuantizedCommandHandle::Reset

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 662 · function

```
void Audio::FQuartzQuantizedCommandHandle::Reset()
```

AST · строки 662–667

```
664 Записывает в MixerDevice значение nullptr
665 Вызывает CommandPtr.Reset()
666 Записывает в OwningClockName значение FName()
```

<a id="sym-1309263"></a>

## Audio::FQuartzLatencyTimer::FQuartzLatencyTimer

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 669 · function

```
Audio::FQuartzLatencyTimer::FQuartzLatencyTimer()
```

AST · строки 669–673

```
670 Инициализирует — : JourneyStartCycles(-1) , JourneyEndCycles(-1)
672 Пустое тело функции.
```

<a id="sym-1309264"></a>

## Audio::FQuartzLatencyTimer::StartTimer

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 675 · function

```
void Audio::FQuartzLatencyTimer::StartTimer()
```

AST · строки 675–678

```
677 Записывает в JourneyStartCycles значение FPlatformTime::Cycles64()
```

<a id="sym-1309265"></a>

## Audio::FQuartzLatencyTimer::ResetTimer

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 680 · function

```
void Audio::FQuartzLatencyTimer::ResetTimer()
```

AST · строки 680–684

```
682 Записывает в JourneyStartCycles значение -1
683 Записывает в JourneyEndCycles значение -1
```

<a id="sym-1309266"></a>

## Audio::FQuartzLatencyTimer::StopTimer

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 686 · function

```
void Audio::FQuartzLatencyTimer::StopTimer()
```

AST · строки 686–690

```
688 Записывает в JourneyEndCycles значение FPlatformTime::Cycles64()
```

<a id="sym-1309267"></a>

## Audio::FQuartzLatencyTimer::GetCurrentTimePassedMs

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 692 · function

```
double Audio::FQuartzLatencyTimer::GetCurrentTimePassedMs()
```

AST · строки 692–700

```
694 Если (!IsTimerRunning())
696   Возвращает 0.0
699 Возвращает FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - JourneyStartCycles)
```

<a id="sym-1309268"></a>

## Audio::FQuartzLatencyTimer::GetResultsMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 702 · function

```
double Audio::FQuartzLatencyTimer::GetResultsMilliseconds()
```

AST · строки 702–710

```
704 Если (HasTimerRun())
706   Возвращает FPlatformTime::ToMilliseconds64(JourneyEndCycles - JourneyStartCycles)
709 Возвращает 0.0
```

<a id="sym-1309269"></a>

## Audio::FQuartzLatencyTimer::HasTimerStarted

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 712 · function

```
bool Audio::FQuartzLatencyTimer::HasTimerStarted()
```

Результат определяет оператор > для левого операнда JourneyStartCycles и правого операнда 0.

AST · строки 712–715

```
714 Возвращает JourneyStartCycles > 0
```

<a id="sym-1309270"></a>

## Audio::FQuartzLatencyTimer::HasTimerStopped

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 717 · function

```
bool Audio::FQuartzLatencyTimer::HasTimerStopped()
```

Результат определяет оператор > для левого операнда JourneyEndCycles и правого операнда 0.

AST · строки 717–720

```
719 Возвращает JourneyEndCycles > 0
```

<a id="sym-1309271"></a>

## Audio::FQuartzLatencyTimer::IsTimerRunning

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 722 · function

```
bool Audio::FQuartzLatencyTimer::IsTimerRunning()
```

AST · строки 722–725

```
724 Возвращает HasTimerStarted() && !HasTimerStopped()
```

<a id="sym-1309272"></a>

## Audio::FQuartzLatencyTimer::HasTimerRun

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 727 · function

```
bool Audio::FQuartzLatencyTimer::HasTimerRun()
```

AST · строки 727–730

```
729 Возвращает HasTimerStarted() && HasTimerStopped()
```

<a id="sym-1309273"></a>

## Audio::FQuartzCrossThreadMessage::FQuartzCrossThreadMessage

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 732 · function

```
Audio::FQuartzCrossThreadMessage::FQuartzCrossThreadMessage(bool bAutoStartTimer)
```

AST · строки 732–738

```
734 Если (bAutoStartTimer)
736   Вызывает Timer.StartTimer()
```

<a id="sym-1309274"></a>

## Audio::FQuartzCrossThreadMessage::RequestSent

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 740 · function

```
void Audio::FQuartzCrossThreadMessage::RequestSent()
```

Передаёт управление Timer.StartTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 740–743

```
742 Вызывает Timer.StartTimer()
```

<a id="sym-1309275"></a>

## Audio::FQuartzCrossThreadMessage::RequestReceived

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 745 · function

```
double Audio::FQuartzCrossThreadMessage::RequestReceived() const
```

AST · строки 745–749

```
747 Вызывает Timer.StopTimer()
748 Возвращает GetResultsMilliseconds()
```

<a id="sym-1309276"></a>

## Audio::FQuartzCrossThreadMessage::GetResultsMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 751 · function

```
double Audio::FQuartzCrossThreadMessage::GetResultsMilliseconds() const
```

Возвращает результат Timer.GetResultsMilliseconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–754

```
753 Возвращает Timer.GetResultsMilliseconds()
```

<a id="sym-1309277"></a>

## Audio::FQuartzCrossThreadMessage::GetCurrentTimeMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 756 · function

```
double Audio::FQuartzCrossThreadMessage::GetCurrentTimeMilliseconds() const
```

Возвращает результат Timer.GetCurrentTimePassedMs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает Timer.GetCurrentTimePassedMs()
```

<a id="sym-1309278"></a>

## Audio::FQuartzOffset::operator ==

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 761 · function

```
bool Audio::FQuartzOffset::operator ==(const FQuartzOffset & Other) const
```

AST · строки 761–765

```
763 Возвращает OffsetInMilliseconds == Other.OffsetInMilliseconds && OffsetAsDuration == Other.OffsetAsDuration
```

<a id="sym-1309279"></a>

## Audio::FQuartzGameThreadSubscriber::operator ==

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 767 · function

```
bool Audio::FQuartzGameThreadSubscriber::operator ==(const FQuartzGameThreadSubscriber & Other) const
```

AST · строки 767–771

```
769 Возвращает Offset == Other.Offset && Queue == Other.Queue
```

<a id="sym-1309280"></a>

## Audio::FQuartzGameThreadSubscriber::PushEvent

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 773 · function

```
void Audio::FQuartzGameThreadSubscriber::PushEvent(const FQuartzQuantizedCommandDelegateData & Data)
```

AST · строки 773–788

```
775 Если (ensure(Queue.IsValid()))
777   Вызывает Queue->PushLambda<ICommandListener>([=](ICommandListener& InListener) { InListener.OnCommandEvent(Data); })
783   Если (!bHasBeenNotifiedOfAboutToStart)
785     Записывает в bHasBeenNotifiedOfAboutToStart значение (Data.DelegateSubType == EQuartzCommandDelegateSubType::CommandOnAboutToStart)
```

<a id="sym-1309281"></a>

## Audio::FQuartzGameThreadSubscriber::PushEvent::__anon283c338d0102

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 778 · function

```
Audio::FQuartzGameThreadSubscriber::PushEvent::__anon283c338d0102(ICommandListener& InListener)
```

Лямбда AST · строки 778–780

```
777 Захват лямбды — [=]
779 Вызывает InListener.OnCommandEvent(Data)
```

<a id="sym-1309282"></a>

## Audio::FQuartzGameThreadSubscriber::PushEvent

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 790 · function

```
void Audio::FQuartzGameThreadSubscriber::PushEvent(const FQuartzMetronomeDelegateData & Data)
```

AST · строки 790–799

```
792 Если (ensure(Queue.IsValid()))
794   Вызывает Queue->PushLambda<IMetronomeEventListener>([=](IMetronomeEventListener& InListener) { InListener.OnMetronomeEvent(Data); })
```

<a id="sym-1309283"></a>

## Audio::FQuartzGameThreadSubscriber::PushEvent::__anon283c338d0202

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 795 · function

```
Audio::FQuartzGameThreadSubscriber::PushEvent::__anon283c338d0202(IMetronomeEventListener& InListener)
```

Лямбда AST · строки 795–797

```
794 Захват лямбды — [=]
796 Вызывает InListener.OnMetronomeEvent(Data)
```

<a id="sym-1309284"></a>

## Audio::FQuartzGameThreadSubscriber::PushEvent

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 801 · function

```
void Audio::FQuartzGameThreadSubscriber::PushEvent(const FQuartzQueueCommandData & Data)
```

AST · строки 801–810

```
803 Если (ensure(Queue.IsValid()))
805   Вызывает Queue->PushLambda<IQueueCommandListener>([=](IQueueCommandListener& InListener) { InListener.OnQueueCommandEvent(Data); })
```

<a id="sym-1309285"></a>

## Audio::FQuartzGameThreadSubscriber::PushEvent::__anon283c338d0302

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 806 · function

```
Audio::FQuartzGameThreadSubscriber::PushEvent::__anon283c338d0302(IQueueCommandListener& InListener)
```

Лямбда AST · строки 806–808

```
805 Захват лямбды — [=]
807 Вызывает InListener.OnQueueCommandEvent(Data)
```

<a id="sym-1309286"></a>

## Audio::FQuartzGameThreadSubscriber::FinalizeOffset

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 812 · function

```
int32 Audio::FQuartzGameThreadSubscriber::FinalizeOffset(const FQuartzClockTickRate & TickRate)
```

AST · строки 812–816

```
814 Записывает в bOffsetConvertedToFrames значение true
815 Возвращает OffsetInAudioFrames = Offset.GetOffsetInAudioFrames(TickRate)
```

<a id="sym-1309287"></a>

## Audio::FQuartzGameThreadSubscriber::GetOffsetAsAudioFrames

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 818 · function

```
int32 Audio::FQuartzGameThreadSubscriber::GetOffsetAsAudioFrames() const
```

AST · строки 818–822

```
820 Вызывает ensureAlwaysMsgf(bOffsetConvertedToFrames, TEXT("FinalizeOffset must be called before calling GetOffsetAsAudioFrames()"))
821 Возвращает OffsetInAudioFrames
```

<a id="sym-1309288"></a>

## FQuartzTransportTimeStamp::IsZero

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 825 · function

```
bool FQuartzTransportTimeStamp::IsZero() const
```

AST · строки 825–828

```
827 Возвращает (!Bars) && (!Beat) && FMath::IsNearlyZero(BeatFraction)
```

<a id="sym-1309289"></a>

## FQuartzTransportTimeStamp::Reset

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.cpp, строка 830 · function

```
void FQuartzTransportTimeStamp::Reset()
```

AST · строки 830–835

```
832 Записывает в Bars значение 0
833 Записывает в Beat значение 0
834 Записывает в BeatFraction значение 0.f
```

<a id="sym-1309290"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioQuartz,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1309291"></a>

## TimeSignatureQuantizationToCommandQuantization

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 89 · prototype

```
EQuartzCommandQuantization TimeSignatureQuantizationToCommandQuantization(const EQuartzTimeSignatureQuantization & BeatType)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309221)

<a id="sym-1309292"></a>

## FQuartzTimeSignature::FQuartzTimeSignature

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 114 · function

```
FQuartzTimeSignature::FQuartzTimeSignature()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1309293"></a>

## FQuartzTimeSignature::FQuartzTimeSignature

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 130 · prototype

```
FQuartzTimeSignature::FQuartzTimeSignature(const FQuartzTimeSignature & Other)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309222)

Комментарий исходника

```
copy ctor
```

<a id="sym-1309294"></a>

## FQuartzTimeSignature::operator =

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 133 · prototype

```
FQuartzTimeSignature & FQuartzTimeSignature::operator =(const FQuartzTimeSignature & Other)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309223)

Комментарий исходника

```
assignment
```

<a id="sym-1309295"></a>

## FQuartzTimeSignature::operator ==

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 136 · prototype

```
bool FQuartzTimeSignature::operator ==(const FQuartzTimeSignature & Other) const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309224)

Комментарий исходника

```
comparison
```

<a id="sym-1309296"></a>

## FQuartzTransportTimeStamp::IsZero

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 161 · prototype

```
bool FQuartzTransportTimeStamp::IsZero() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309288)

<a id="sym-1309297"></a>

## FQuartzTransportTimeStamp::Reset

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 163 · prototype

```
void FQuartzTransportTimeStamp::Reset()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309289)

<a id="sym-1309298"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 218 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FOnQuartzMetronomeEvent,FName,ClockName,EQuartzCommandQuantization,QuantizationType,int32,NumBars,int32,Beat,float,BeatFraction)
```

Явное объявление · строки 218–218

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQuartzMetronomeEvent,FName,ClockName,EQuartzCommandQuantization,QuantizationType,int32,NumBars,int32,Beat,float,BeatFraction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1309299"></a>

## DECLARE_DYNAMIC_DELEGATE_FiveParams

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 219 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FiveParams(FOnQuartzMetronomeEventBP,FName,ClockName,EQuartzCommandQuantization,QuantizationType,int32,NumBars,int32,Beat,float,BeatFraction)
```

Явное объявление · строки 219–219

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQuartzMetronomeEventBP,FName,ClockName,EQuartzCommandQuantization,QuantizationType,int32,NumBars,int32,Beat,float,BeatFraction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:88  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1309300"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 221 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnQuartzCommandEvent,EQuartzCommandDelegateSubType,EventType,FName,Name)
```

Явное объявление · строки 221–221

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQuartzCommandEvent,EQuartzCommandDelegateSubType,EventType,FName,Name). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1309301"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 222 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnQuartzCommandEventBP,EQuartzCommandDelegateSubType,EventType,FName,Name)
```

Явное объявление · строки 222–222

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQuartzCommandEventBP,EQuartzCommandDelegateSubType,EventType,FName,Name). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1309302"></a>

## FQuartLatencyTracker::FQuartLatencyTracker

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 247 · prototype

```
FQuartLatencyTracker::FQuartLatencyTracker()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309225)

<a id="sym-1309303"></a>

## FQuartLatencyTracker::PushLatencyTrackerResult

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 249 · prototype

```
void FQuartLatencyTracker::PushLatencyTrackerResult(const double & InResult)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309226)

<a id="sym-1309304"></a>

## FQuartLatencyTracker::GetLifetimeAverageLatency

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 251 · prototype

```
float FQuartLatencyTracker::GetLifetimeAverageLatency()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309227)

<a id="sym-1309305"></a>

## FQuartLatencyTracker::GetMinLatency

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 253 · prototype

```
float FQuartLatencyTracker::GetMinLatency()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309228)

<a id="sym-1309306"></a>

## FQuartLatencyTracker::GetMaxLatency

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 255 · prototype

```
float FQuartLatencyTracker::GetMaxLatency()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309229)

<a id="sym-1309307"></a>

## FQuartLatencyTracker::PushSingleResult

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 258 · prototype

```
void FQuartLatencyTracker::PushSingleResult(const double & InResult)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309230)

<a id="sym-1309308"></a>

## FQuartLatencyTracker::DigestQueue

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 260 · prototype

```
void FQuartLatencyTracker::DigestQueue()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309231)

<a id="sym-1309309"></a>

## Audio::FQuartzClockTickRate::FQuartzClockTickRate

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 287 · prototype

```
Audio::FQuartzClockTickRate::FQuartzClockTickRate()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309235)

Комментарий исходника

```
ctor
```

<a id="sym-1309310"></a>

## Audio::FQuartzClockTickRate::SetFramesPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 290 · prototype

```
void Audio::FQuartzClockTickRate::SetFramesPerTick(int32 InNewFramesPerTick)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309236)

Комментарий исходника

```
Setters
```

<a id="sym-1309311"></a>

## Audio::FQuartzClockTickRate::SetMillisecondsPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 292 · prototype

```
void Audio::FQuartzClockTickRate::SetMillisecondsPerTick(double InNewMillisecondsPerTick)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309237)

<a id="sym-1309312"></a>

## Audio::FQuartzClockTickRate::SetSecondsPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 294 · prototype

```
void Audio::FQuartzClockTickRate::SetSecondsPerTick(double InNewSecondsPerTick)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309246)

<a id="sym-1309313"></a>

## Audio::FQuartzClockTickRate::SetThirtySecondNotesPerMinute

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 296 · prototype

```
void Audio::FQuartzClockTickRate::SetThirtySecondNotesPerMinute(double InNewThirtySecondNotesPerMinute)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309238)

<a id="sym-1309314"></a>

## Audio::FQuartzClockTickRate::SetBeatsPerMinute

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 298 · prototype

```
void Audio::FQuartzClockTickRate::SetBeatsPerMinute(double InNewBeatsPerMinute)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309239)

<a id="sym-1309315"></a>

## Audio::FQuartzClockTickRate::SetSampleRate

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 300 · prototype

```
void Audio::FQuartzClockTickRate::SetSampleRate(double InNewSampleRate)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309240)

<a id="sym-1309316"></a>

## Audio::FQuartzClockTickRate::GetFramesPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 303 · function

```
double Audio::FQuartzClockTickRate::GetFramesPerTick() const
```

AST · строки 303–303

```
303 Возвращает FramesPerTick
```

<a id="sym-1309317"></a>

## Audio::FQuartzClockTickRate::GetMillisecondsPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 305 · function

```
double Audio::FQuartzClockTickRate::GetMillisecondsPerTick() const
```

AST · строки 305–305

```
305 Возвращает MillisecondsPerTick
```

<a id="sym-1309318"></a>

## Audio::FQuartzClockTickRate::GetSecondsPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 307 · function

```
double Audio::FQuartzClockTickRate::GetSecondsPerTick() const
```

AST · строки 307–307

```
307 Возвращает SecondsPerTick
```

<a id="sym-1309319"></a>

## Audio::FQuartzClockTickRate::GetThirtySecondNotesPerMinute

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 309 · function

```
double Audio::FQuartzClockTickRate::GetThirtySecondNotesPerMinute() const
```

AST · строки 309–309

```
309 Возвращает ThirtySecondNotesPerMinute
```

<a id="sym-1309320"></a>

## Audio::FQuartzClockTickRate::GetBeatsPerMinute

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 311 · function

```
double Audio::FQuartzClockTickRate::GetBeatsPerMinute() const
```

AST · строки 311–311

```
311 Возвращает BeatsPerMinute
```

<a id="sym-1309321"></a>

## Audio::FQuartzClockTickRate::GetSampleRate

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 313 · function

```
double Audio::FQuartzClockTickRate::GetSampleRate() const
```

AST · строки 313–313

```
313 Возвращает SampleRate
```

<a id="sym-1309322"></a>

## Audio::FQuartzClockTickRate::GetFramesPerDuration

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 315 · prototype

```
double Audio::FQuartzClockTickRate::GetFramesPerDuration(EQuartzCommandQuantization InDuration) const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309241)

<a id="sym-1309323"></a>

## Audio::FQuartzClockTickRate::GetFramesPerDuration

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 317 · prototype

```
double Audio::FQuartzClockTickRate::GetFramesPerDuration(EQuartzTimeSignatureQuantization InDuration) const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309242)

<a id="sym-1309324"></a>

## Audio::FQuartzClockTickRate::IsValid

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 319 · prototype

```
bool Audio::FQuartzClockTickRate::IsValid(int32 InEventResolutionThreshold=1) const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309243)

<a id="sym-1309325"></a>

## Audio::FQuartzClockTickRate::IsSameTickRate

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 321 · prototype

```
bool Audio::FQuartzClockTickRate::IsSameTickRate(const FQuartzClockTickRate & Other,bool bAccountForDifferentSampleRates=true) const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309244)

<a id="sym-1309326"></a>

## Audio::FQuartzClockTickRate::RecalculateDurationsBasedOnFramesPerTick

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 335 · prototype

```
void Audio::FQuartzClockTickRate::RecalculateDurationsBasedOnFramesPerTick()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309245)

<a id="sym-1309327"></a>

## Audio::FQuartzLatencyTimer::FQuartzLatencyTimer

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 344 · prototype

```
Audio::FQuartzLatencyTimer::FQuartzLatencyTimer()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309263)

Комментарий исходника

```
ctor
```

<a id="sym-1309328"></a>

## Audio::FQuartzLatencyTimer::StartTimer

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 347 · prototype

```
void Audio::FQuartzLatencyTimer::StartTimer()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309264)

Комментарий исходника

```
record the start time
```

<a id="sym-1309329"></a>

## Audio::FQuartzLatencyTimer::ResetTimer

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 350 · prototype

```
void Audio::FQuartzLatencyTimer::ResetTimer()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309265)

Комментарий исходника

```
reset the start time
```

<a id="sym-1309330"></a>

## Audio::FQuartzLatencyTimer::StopTimer

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 353 · prototype

```
void Audio::FQuartzLatencyTimer::StopTimer()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309266)

Комментарий исходника

```
stop the timer
```

<a id="sym-1309331"></a>

## Audio::FQuartzLatencyTimer::GetCurrentTimePassedMs

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 356 · prototype

```
double Audio::FQuartzLatencyTimer::GetCurrentTimePassedMs()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309267)

Комментарий исходника

```
get the current value of a running timer
```

<a id="sym-1309332"></a>

## Audio::FQuartzLatencyTimer::GetResultsMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 359 · prototype

```
double Audio::FQuartzLatencyTimer::GetResultsMilliseconds()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309268)

Комментарий исходника

```
get the final time of a stopped timer
```

<a id="sym-1309333"></a>

## Audio::FQuartzLatencyTimer::HasTimerStarted

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 362 · prototype

```
bool Audio::FQuartzLatencyTimer::HasTimerStarted()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309269)

Комментарий исходника

```
returns true if the Timer was started (could be running or stopped)
```

<a id="sym-1309334"></a>

## Audio::FQuartzLatencyTimer::HasTimerStopped

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 365 · prototype

```
bool Audio::FQuartzLatencyTimer::HasTimerStopped()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309270)

Комментарий исходника

```
returns true if the timer has been run and stopped
```

<a id="sym-1309335"></a>

## Audio::FQuartzLatencyTimer::IsTimerRunning

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 368 · prototype

```
bool Audio::FQuartzLatencyTimer::IsTimerRunning()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309271)

Комментарий исходника

```
returns true if the timer is running
```

<a id="sym-1309336"></a>

## Audio::FQuartzLatencyTimer::HasTimerRun

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 371 · prototype

```
bool Audio::FQuartzLatencyTimer::HasTimerRun()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309272)

Комментарий исходника

```
returns true if the timer has completed (we can get the results)
```

<a id="sym-1309337"></a>

## Audio::FQuartzCrossThreadMessage::FQuartzCrossThreadMessage

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 383 · prototype

```
Audio::FQuartzCrossThreadMessage::FQuartzCrossThreadMessage(bool bAutoStartTimer=true)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309273)

<a id="sym-1309338"></a>

## Audio::FQuartzCrossThreadMessage::RequestSent

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 385 · prototype

```
void Audio::FQuartzCrossThreadMessage::RequestSent()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309274)

<a id="sym-1309339"></a>

## Audio::FQuartzCrossThreadMessage::RequestReceived

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 387 · prototype

```
double Audio::FQuartzCrossThreadMessage::RequestReceived() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309275)

<a id="sym-1309340"></a>

## Audio::FQuartzCrossThreadMessage::GetResultsMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 389 · prototype

```
double Audio::FQuartzCrossThreadMessage::GetResultsMilliseconds() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309276)

<a id="sym-1309341"></a>

## Audio::FQuartzCrossThreadMessage::GetCurrentTimeMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 391 · prototype

```
double Audio::FQuartzCrossThreadMessage::GetCurrentTimeMilliseconds() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309277)

<a id="sym-1309342"></a>

## Audio::FQuartzOffset::FQuartzOffset

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 401 · prototype

```
Audio::FQuartzOffset::FQuartzOffset(double InOffsetInMilliseconds=0.0)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309412)

Комментарий исходника

```
ctor
```

<a id="sym-1309343"></a>

## Audio::FQuartzOffset::FQuartzOffset

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 402 · prototype

```
Audio::FQuartzOffset::FQuartzOffset(EQuartzCommandQuantization InDuration,double InMultiplier)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309413)

<a id="sym-1309344"></a>

## Audio::FQuartzOffset::SetOffsetInMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 405 · prototype

```
void Audio::FQuartzOffset::SetOffsetInMilliseconds(double InMilliseconds)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309414)

Комментарий исходника

```
offset get/set
```

<a id="sym-1309345"></a>

## Audio::FQuartzOffset::SetOffsetMusical

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 407 · prototype

```
void Audio::FQuartzOffset::SetOffsetMusical(EQuartzCommandQuantization Duration,double Multiplier)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309415)

<a id="sym-1309346"></a>

## Audio::FQuartzOffset::IsSet

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 409 · function

```
bool Audio::FQuartzOffset::IsSet() const
```

AST · строки 409–409

```
409 Возвращает IsSetAsMilliseconds() || IsSetAsMusicalDuration()
```

<a id="sym-1309347"></a>

## Audio::FQuartzOffset::IsSetAsMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 411 · prototype

```
bool Audio::FQuartzOffset::IsSetAsMilliseconds() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309416)

<a id="sym-1309348"></a>

## Audio::FQuartzOffset::IsSetAsMusicalDuration

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 413 · prototype

```
bool Audio::FQuartzOffset::IsSetAsMusicalDuration() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309417)

<a id="sym-1309349"></a>

## Audio::FQuartzOffset::GetOffsetInAudioFrames

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 415 · prototype

```
int32 Audio::FQuartzOffset::GetOffsetInAudioFrames(const FQuartzClockTickRate & InTickRate)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309418)

<a id="sym-1309350"></a>

## Audio::FQuartzOffset::operator ==

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 417 · prototype

```
bool Audio::FQuartzOffset::operator ==(const FQuartzOffset & Other) const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309278)

<a id="sym-1309351"></a>

## Audio::FQuartzGameThreadSubscriber::FQuartzGameThreadSubscriber

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 439 · prototype

```
Audio::FQuartzGameThreadSubscriber::FQuartzGameThreadSubscriber()
```

Явное объявление · строки 439–439

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309352"></a>

## Audio::FQuartzGameThreadSubscriber::FQuartzGameThreadSubscriber

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 443 · function

```
Audio::FQuartzGameThreadSubscriber::FQuartzGameThreadSubscriber(const Quartz::FQuartzGameThreadCommandQueuePtr & InQueuePtr)
```

AST · строки 443–445

```
444 Инициализирует — : Queue(InQueuePtr)
445 Пустое тело функции.
```

<a id="sym-1309353"></a>

## Audio::FQuartzGameThreadSubscriber::FQuartzGameThreadSubscriber

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 449 · function

```
Audio::FQuartzGameThreadSubscriber::FQuartzGameThreadSubscriber(const Quartz::FQuartzGameThreadCommandQueuePtr & InQueuePtr,FQuartzOffset InOffset)
```

AST · строки 449–452

```
450 Инициализирует — : Offset(InOffset) , Queue(InQueuePtr)
452 Пустое тело функции.
```

<a id="sym-1309354"></a>

## Audio::FQuartzGameThreadSubscriber::SetOffset

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 455 · function

```
void Audio::FQuartzGameThreadSubscriber::SetOffset(FQuartzOffset InOffset)
```

AST · строки 455–455

```
455 Записывает в Offset значение MoveTemp(InOffset)
```

<a id="sym-1309355"></a>

## Audio::FQuartzGameThreadSubscriber::HasBeenNotifiedOfAboutToStart

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 457 · function

```
bool Audio::FQuartzGameThreadSubscriber::HasBeenNotifiedOfAboutToStart() const
```

AST · строки 457–457

```
457 Возвращает bHasBeenNotifiedOfAboutToStart
```

<a id="sym-1309356"></a>

## Audio::FQuartzGameThreadSubscriber::operator ==

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 460 · prototype

```
bool Audio::FQuartzGameThreadSubscriber::operator ==(const FQuartzGameThreadSubscriber & Other) const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309279)

Комментарий исходника

```
comparison
```

<a id="sym-1309357"></a>

## Audio::FQuartzGameThreadSubscriber::PushEvent

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 463 · prototype

```
void Audio::FQuartzGameThreadSubscriber::PushEvent(const FQuartzQuantizedCommandDelegateData & Data)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309280)

Комментарий исходника

```
notify
```

<a id="sym-1309358"></a>

## Audio::FQuartzGameThreadSubscriber::PushEvent

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 464 · prototype

```
void Audio::FQuartzGameThreadSubscriber::PushEvent(const FQuartzMetronomeDelegateData & Data)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309282)

<a id="sym-1309359"></a>

## Audio::FQuartzGameThreadSubscriber::PushEvent

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 465 · prototype

```
void Audio::FQuartzGameThreadSubscriber::PushEvent(const FQuartzQueueCommandData & Data)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309284)

<a id="sym-1309360"></a>

## Audio::FQuartzGameThreadSubscriber::operator Quartz::FQuartzGameThreadCommandQueuePtr

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 468 · function

```
Audio::FQuartzGameThreadSubscriber::operator Quartz::FQuartzGameThreadCommandQueuePtr() const
```

Границы Ctags · строки 468–468

```
468 Возвращает Queue
```

<a id="sym-1309361"></a>

## Audio::FQuartzGameThreadSubscriber::FinalizeOffset

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 471 · prototype

```
int32 Audio::FQuartzGameThreadSubscriber::FinalizeOffset(const FQuartzClockTickRate & TickRate)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309286)

Комментарий исходника

```
positive: anticipatory amount, negative:
```

<a id="sym-1309362"></a>

## Audio::FQuartzGameThreadSubscriber::GetOffsetAsAudioFrames

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 472 · prototype

```
int32 Audio::FQuartzGameThreadSubscriber::GetOffsetAsAudioFrames() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309287)

<a id="sym-1309363"></a>

## FQuartzQuantizationBoundary::FQuartzQuantizationBoundary

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 523 · function

```
FQuartzQuantizationBoundary::FQuartzQuantizationBoundary(EQuartzCommandQuantization InQuantization=EQuartzCommandQuantization::None,float InMultiplier=1.0f,EQuarztQuantizationReference InReferencePoint=EQuarztQuantizationReference::BarRelative,bool bInFireOnClockStart=true)
```

AST · строки 523–532

```
528 Инициализирует — : Quantization(InQuantization) , Multiplier(InMultiplier) , CountingReferencePoint(InReferencePoint) , bFireOnClockStart(bInFireOnClockStart)
532 Пустое тело функции.
```

<a id="sym-1309364"></a>

## FQuartzQuantizationBoundary::ToString

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 534 · prototype

```
FString FQuartzQuantizationBoundary::ToString() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309234)

<a id="sym-1309365"></a>

## Audio::FQuartzQuantizedCommandInitInfo::FQuartzQuantizedCommandInitInfo

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 558 · prototype

```
Audio::FQuartzQuantizedCommandInitInfo::FQuartzQuantizedCommandInitInfo()
```

Явное объявление · строки 558–558

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309366"></a>

## Audio::FQuartzQuantizedCommandInitInfo::FQuartzQuantizedCommandInitInfo

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 561 · prototype

```
Audio::FQuartzQuantizedCommandInitInfo::FQuartzQuantizedCommandInitInfo(const FQuartzQuantizedRequestData & RHS,float InSampleRate,int32 InSourceID=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309247)

Комментарий исходника

```
conversion ctor from FQuartzQuantizedRequestData
```

<a id="sym-1309367"></a>

## Audio::FQuartzQuantizedCommandInitInfo::SetOwningClockPtr

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 563 · function

```
void Audio::FQuartzQuantizedCommandInitInfo::SetOwningClockPtr(TSharedPtr<Audio::FQuartzClock> InClockPointer)
```

AST · строки 563–567

```
565 Записывает в OwningClockPointer значение InClockPointer
566 Вызывает ensure(OwningClockPointer)
```

<a id="sym-1309368"></a>

## Audio::IQuartzQuantizedCommand::IQuartzQuantizedCommand

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 592 · prototype

```
Audio::IQuartzQuantizedCommand::IQuartzQuantizedCommand()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309248)

Комментарий исходника

```
ctor
```

<a id="sym-1309369"></a>

## Audio::IQuartzQuantizedCommand::~IQuartzQuantizedCommand

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 595 · prototype

```
Audio::IQuartzQuantizedCommand::~IQuartzQuantizedCommand()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309249)

Комментарий исходника

```
dtor
```

<a id="sym-1309370"></a>

## Audio::IQuartzQuantizedCommand::GetDeepCopyOfDerivedObject

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 598 · prototype

```
TSharedPtr<IQuartzQuantizedCommand> Audio::IQuartzQuantizedCommand::GetDeepCopyOfDerivedObject() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309250)

Комментарий исходника

```
allocate a copy of the derived class
```

<a id="sym-1309371"></a>

## Audio::IQuartzQuantizedCommand::AddSubscriber

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 600 · prototype

```
void Audio::IQuartzQuantizedCommand::AddSubscriber(FQuartzGameThreadSubscriber InSubscriber)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309251)

<a id="sym-1309372"></a>

## Audio::IQuartzQuantizedCommand::OnQueued

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 603 · prototype

```
void Audio::IQuartzQuantizedCommand::OnQueued(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309252)

Комментарий исходника

```
Command has reached the AudioRenderThread
```

<a id="sym-1309373"></a>

## Audio::IQuartzQuantizedCommand::OnScheduled

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 606 · prototype

```
void Audio::IQuartzQuantizedCommand::OnScheduled(const FQuartzClockTickRate & InTickRate)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309253)

Комментарий исходника

```
scheduled (finalize subscriber offsets) - called by FQuartzClock
```

<a id="sym-1309374"></a>

## Audio::IQuartzQuantizedCommand::Update

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 610 · prototype

```
void Audio::IQuartzQuantizedCommand::Update(int32 NumFramesUntilDeadline)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309254)

Комментарий исходника

```
called during FQuartzClock::Tick() to let us call AboutToStart
at different times for different subscribers
```

<a id="sym-1309375"></a>

## Audio::IQuartzQuantizedCommand::FailedToQueue

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 613 · prototype

```
void Audio::IQuartzQuantizedCommand::FailedToQueue(FQuartzQuantizedRequestData & InGameThreadData)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309255)

Комментарий исходника

```
Perhaps the associated sound failed concurrency and will not be playing
```

<a id="sym-1309376"></a>

## Audio::IQuartzQuantizedCommand::AboutToStart

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 616 · prototype

```
void Audio::IQuartzQuantizedCommand::AboutToStart()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309256)

Комментарий исходника

```
Called 2x Assumed thread latency before OnFinalCallback()
```

<a id="sym-1309377"></a>

## Audio::IQuartzQuantizedCommand::OnFinalCallback

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 620 · prototype

```
void Audio::IQuartzQuantizedCommand::OnFinalCallback(int32 InNumFramesLeft)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309257)

Комментарий исходника

```
Called on the final callback of this event boundary.
InNumFramesLeft is the number of frames into the callback the exact quantized event should take place
```

<a id="sym-1309378"></a>

## Audio::IQuartzQuantizedCommand::OnClockPaused

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 623 · prototype

```
void Audio::IQuartzQuantizedCommand::OnClockPaused()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309258)

Комментарий исходника

```
Called if the owning clock gets stopped
```

<a id="sym-1309379"></a>

## Audio::IQuartzQuantizedCommand::OnClockStarted

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 626 · prototype

```
void Audio::IQuartzQuantizedCommand::OnClockStarted()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309259)

Комментарий исходника

```
Called if the owning clock gets started
```

<a id="sym-1309380"></a>

## Audio::IQuartzQuantizedCommand::Cancel

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 629 · prototype

```
void Audio::IQuartzQuantizedCommand::Cancel()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309260)

Комментарий исходника

```
Called if the event is cancelled before OnFinalCallback() is called
```

<a id="sym-1309381"></a>

## Audio::IQuartzQuantizedCommand::OverrideFramesUntilExec

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 633 · function

```
int32 Audio::IQuartzQuantizedCommand::OverrideFramesUntilExec(int32 NumFramesUntilExec)
```

AST · строки 633–633

```
633 Возвращает NumFramesUntilExec
```

<a id="sym-1309382"></a>

## Audio::IQuartzQuantizedCommand::IsClockAltering

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 636 · function

```
bool Audio::IQuartzQuantizedCommand::IsClockAltering()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 636–636

```
636 Возвращает false
```

<a id="sym-1309383"></a>

## Audio::IQuartzQuantizedCommand::ShouldDeadlineIgnoresBpmChanges

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 637 · function

```
bool Audio::IQuartzQuantizedCommand::ShouldDeadlineIgnoresBpmChanges()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 637–637

```
637 Возвращает false
```

<a id="sym-1309384"></a>

## Audio::IQuartzQuantizedCommand::RequiresAudioDevice

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 638 · function

```
bool Audio::IQuartzQuantizedCommand::RequiresAudioDevice() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 638–638

```
638 Возвращает false
```

<a id="sym-1309385"></a>

## Audio::IQuartzQuantizedCommand::GetCommandName

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 640 · prototype

```
FName Audio::IQuartzQuantizedCommand::GetCommandName() const
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309386"></a>

## Audio::IQuartzQuantizedCommand::GetCommandType

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 641 · prototype

```
EQuartzCommandType Audio::IQuartzQuantizedCommand::GetCommandType() const
```

Явное объявление · строки 641–641

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309387"></a>

## Audio::IQuartzQuantizedCommand::OnQueuedCustom

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 646 · function

```
void Audio::IQuartzQuantizedCommand::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

AST · строки 646–646

```
646 Пустое тело функции.
```

<a id="sym-1309388"></a>

## Audio::IQuartzQuantizedCommand::FailedToQueueCustom

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 647 · function

```
void Audio::IQuartzQuantizedCommand::FailedToQueueCustom()
```

AST · строки 647–647

```
647 Пустое тело функции.
```

<a id="sym-1309389"></a>

## Audio::IQuartzQuantizedCommand::AboutToStartCustom

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 648 · function

```
void Audio::IQuartzQuantizedCommand::AboutToStartCustom()
```

AST · строки 648–648

```
648 Пустое тело функции.
```

<a id="sym-1309390"></a>

## Audio::IQuartzQuantizedCommand::OnFinalCallbackCustom

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 649 · function

```
void Audio::IQuartzQuantizedCommand::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

AST · строки 649–649

```
649 Пустое тело функции.
```

<a id="sym-1309391"></a>

## Audio::IQuartzQuantizedCommand::OnClockPausedCustom

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 650 · function

```
void Audio::IQuartzQuantizedCommand::OnClockPausedCustom()
```

AST · строки 650–650

```
650 Пустое тело функции.
```

<a id="sym-1309392"></a>

## Audio::IQuartzQuantizedCommand::OnClockStartedCustom

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 651 · function

```
void Audio::IQuartzQuantizedCommand::OnClockStartedCustom()
```

AST · строки 651–651

```
651 Пустое тело функции.
```

<a id="sym-1309393"></a>

## Audio::IQuartzQuantizedCommand::CancelCustom

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 652 · function

```
void Audio::IQuartzQuantizedCommand::CancelCustom()
```

AST · строки 652–652

```
652 Пустое тело функции.
```

<a id="sym-1309394"></a>

## Audio::FQuartzQuantizedCommandHandle::Cancel

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 668 · prototype

```
bool Audio::FQuartzQuantizedCommandHandle::Cancel()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309261)

Комментарий исходника

```
Attempts to cancel the command. Returns true if the cancellation was successful.
```

<a id="sym-1309395"></a>

## Audio::FQuartzQuantizedCommandHandle::Reset

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 671 · prototype

```
void Audio::FQuartzQuantizedCommandHandle::Reset()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309262)

Комментарий исходника

```
Resets the handle to initial state.
```

<a id="sym-1309396"></a>

## FAudioComponentCommandInfo::FAudioComponentCommandInfo

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 677 · function

```
FAudioComponentCommandInfo::FAudioComponentCommandInfo()
```

AST · строки 677–677

```
677 Пустое тело функции.
```

<a id="sym-1309397"></a>

## FAudioComponentCommandInfo::FAudioComponentCommandInfo

Source/Runtime/Engine/Classes/Sound/QuartzQuantizationUtilities.h, строка 679 · function

```
FAudioComponentCommandInfo::FAudioComponentCommandInfo(Audio::FQuartzGameThreadSubscriber InSubscriber,FQuartzQuantizationBoundary InAnticaptoryBoundary)
```

AST · строки 679–685

```
680 Инициализирует — : Subscriber(InSubscriber) , AnticipatoryBoundary(InAnticaptoryBoundary)
683 Объявляет — static uint32 CommandIDs = 0;
684 Записывает в CommandID значение CommandIDs++
```

<a id="sym-1309398"></a>

## FQuartzTickableObject::FQuartzTickableObject

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 17 · function

```
FQuartzTickableObject::FQuartzTickableObject()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1309399"></a>

## FQuartzTickableObject::~FQuartzTickableObject

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 20 · function

```
FQuartzTickableObject::~FQuartzTickableObject()
```

Передаёт управление QuartzUnsubscribe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает QuartzUnsubscribe()
```

<a id="sym-1309400"></a>

## FQuartzTickableObject::Init

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 25 · function

```
FQuartzTickableObject * FQuartzTickableObject::Init(UWorld * InWorldPtr)
```

AST · строки 25–42

```
27 Если (!ensure(InWorldPtr))
30   Возвращает this
33 Если (!CommandQueuePtr.IsValid())
35   Записывает в CommandQueuePtr значение MakeShared<FQuartzSubscriberCommandQueue>()
38 Объявляет — UQuartzSubsystem* QuartzSubsystemPtr = UQuartzSubsystem::Get(InWorldPtr);
39 Вызывает QuartzSubscriptionToken.Subscribe(this, QuartzSubsystemPtr)
41 Возвращает this
```

<a id="sym-1309401"></a>

## FQuartzTickableObject::QuartzUnsubscribe

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 44 · function

```
void FQuartzTickableObject::QuartzUnsubscribe()
```

Передаёт управление QuartzSubscriptionToken.Unsubscribe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает QuartzSubscriptionToken.Unsubscribe()
```

<a id="sym-1309402"></a>

## FQuartzTickableObject::AddCommandDelegate

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 49 · function

```
int32 FQuartzTickableObject::AddCommandDelegate(const FOnQuartzCommandEventBP & InDelegate)
```

AST · строки 49–66

```
51 Объявляет — const int32 Num = QuantizedCommandDelegates.Num();
52 Объявляет — int32 SlotId = 0;
54 Цикл — for (; SlotId < Num; ++SlotId)
56   Если (!QuantizedCommandDelegates[SlotId].MulticastDelegate.IsBound())
58     Вызывает QuantizedCommandDelegates[SlotId].MulticastDelegate.AddUnique(InDelegate)
59     Возвращает SlotId
64 Вызывает QuantizedCommandDelegates.AddDefaulted_GetRef().MulticastDelegate.AddUnique(InDelegate)
65 Возвращает SlotId
```

<a id="sym-1309403"></a>

## FQuartzTickableObject::OnCommandEvent

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 68 · function

```
void FQuartzTickableObject::OnCommandEvent(const Audio::FQuartzQuantizedCommandDelegateData & Data)
```

AST · строки 68–110

```
70 Вызывает checkSlow(Data.DelegateSubType < EQuartzCommandDelegateSubType::Count)
72 Если (const TSharedPtr<FQuartzTickableObjectsManager> ObjManagerPtr = QuartzSubscriptionToken.GetTickableObjectManager())
74   Вызывает ObjManagerPtr->PushLatencyTrackerResult(Data.RequestReceived())
78 Если (Data.DelegateID >= 0 && Data.DelegateID < QuantizedCommandDelegates.Num() && QuantizedCommandDelegates[Data.DelegateID].MulticastDelegate.IsBound())
81   Объявляет — FCommandDelegateGameThreadData& GameThreadEntry = QuantizedCommandDelegates[Data.DelegateID];
83   Вызывает GameThreadEntry.MulticastDelegate.Broadcast(Data.DelegateSubType, "Quartz Event")
90   Если (Data.DelegateSubType == EQuartzCommandDelegateSubType::CommandOnQueued)
92     Вызывает GameThreadEntry.RefCount.Increment()
96   Объявляет — bool bShouldDecrement = Data.DelegateSubType == EQuartzCommandDelegateSubType::CommandOnCanceled;
97   Обновляет bShouldDecrement операцией |= с (DecrementSlotIndexOnStartedCvar && Data.DelegateSubType == EQuartzCommandDelegateSubType::CommandOnStarted)
100   Если (bShouldDecrement && (GameThreadEntry.RefCount.Decrement() <= 0))
103     Вызывает GameThreadEntry.MulticastDelegate.Clear()
104     Вызывает GameThreadEntry.RefCount.Reset()
109 Вызывает ProcessCommand(Data)
```

<a id="sym-1309404"></a>

## FQuartzTickableObject::OnMetronomeEvent

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 112 · function

```
void FQuartzTickableObject::OnMetronomeEvent(const Audio::FQuartzMetronomeDelegateData & Data)
```

AST · строки 112–124

```
114 Если (const TSharedPtr<FQuartzTickableObjectsManager> ObjManagerPtr = QuartzSubscriptionToken.GetTickableObjectManager())
116   Вызывает ObjManagerPtr->PushLatencyTrackerResult(Data.RequestReceived())
119 Вызывает MetronomeDelegates[static_cast<int32>(Data.Quantization)].MulticastDelegate .Broadcast(Data.ClockName, Data.Quantization, Data.Bar, Data.Beat, Data.BeatFraction)
123 Вызывает ProcessCommand(Data)
```

<a id="sym-1309405"></a>

## FQuartzTickableObject::OnQueueCommandEvent

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 126 · function

```
void FQuartzTickableObject::OnQueueCommandEvent(const Audio::FQuartzQueueCommandData & Data)
```

Передаёт управление ProcessCommand с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 126–130

```
129 Вызывает ProcessCommand(Data)
```

<a id="sym-1309406"></a>

## FQuartzTickableObject::SetNotificationAnticipationAmountMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 132 · function

```
void FQuartzTickableObject::SetNotificationAnticipationAmountMilliseconds(const double Milliseconds)
```

Передаёт управление NotificationOffset.SetOffsetInMilliseconds с аргументами Milliseconds. Сам вызов записан как отдельная инструкция.

AST · строки 132–136

```
135 Вызывает NotificationOffset.SetOffsetInMilliseconds(Milliseconds)
```

<a id="sym-1309407"></a>

## FQuartzTickableObject::SetNotificationAnticipationAmountMusicalDuration

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 138 · function

```
void FQuartzTickableObject::SetNotificationAnticipationAmountMusicalDuration(const EQuartzCommandQuantization Duration,const double Multiplier)
```

Передаёт управление NotificationOffset.SetOffsetMusical с аргументами Duration, Multiplier. Сам вызов записан как отдельная инструкция.

AST · строки 138–142

```
141 Вызывает NotificationOffset.SetOffsetMusical(Duration, Multiplier)
```

<a id="sym-1309408"></a>

## FQuartzTickableObject::GetQuartzSubscriber

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 144 · function

```
Audio::FQuartzGameThreadSubscriber FQuartzTickableObject::GetQuartzSubscriber()
```

AST · строки 144–152

```
146 Если (!CommandQueuePtr.IsValid())
148   Записывает в CommandQueuePtr значение MakeShared<FQuartzSubscriberCommandQueue, ESPMode::ThreadSafe>()
151 Возвращает { CommandQueuePtr, NotificationOffset }
```

<a id="sym-1309409"></a>

## FQuartzTickableObject::QuartzTick

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 154 · function

```
void FQuartzTickableObject::QuartzTick(float DeltaTime)
```

AST · строки 154–162

```
156 Вызывает CommandQueuePtr->PumpCommandQueue(*this)
158 Если (ShouldUnsubscribe())
160   Вызывает QuartzUnsubscribe()
```

<a id="sym-1309410"></a>

## FQuartzTickableObject::QuartzIsTickable

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 164 · function

```
bool FQuartzTickableObject::QuartzIsTickable() const
```

Возвращает результат CommandQueuePtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает CommandQueuePtr.IsValid()
```

<a id="sym-1309411"></a>

## FQuartzTickableObject::AddMetronomeBpDelegate

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 169 · function

```
void FQuartzTickableObject::AddMetronomeBpDelegate(EQuartzCommandQuantization InQuantizationBoundary,const FOnQuartzMetronomeEventBP & OnQuantizationEvent)
```

AST · строки 169–172

```
171 Вызывает MetronomeDelegates[static_cast<int32>(InQuantizationBoundary)].MulticastDelegate.AddUnique(OnQuantizationEvent)
```

<a id="sym-1309412"></a>

## Audio::FQuartzOffset::FQuartzOffset

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 177 · function

```
Audio::FQuartzOffset::FQuartzOffset(double InOffsetInMilliseconds)
```

AST · строки 177–180

```
178 Инициализирует — : OffsetInMilliseconds(MoveTemp(InOffsetInMilliseconds))
179 Пустое тело функции.
```

<a id="sym-1309413"></a>

## Audio::FQuartzOffset::FQuartzOffset

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 182 · function

```
Audio::FQuartzOffset::FQuartzOffset(EQuartzCommandQuantization InDuration,double InMultiplier)
```

AST · строки 182–185

```
183 Инициализирует — : OffsetAsDuration(TPair<EQuartzCommandQuantization, double>(MoveTemp(InDuration), MoveTemp(InMultiplier)))
184 Пустое тело функции.
```

<a id="sym-1309414"></a>

## Audio::FQuartzOffset::SetOffsetInMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 187 · function

```
void Audio::FQuartzOffset::SetOffsetInMilliseconds(double InMilliseconds)
```

AST · строки 187–191

```
189 Вызывает OffsetAsDuration.Reset()
190 Вызывает OffsetInMilliseconds.Emplace(InMilliseconds)
```

<a id="sym-1309415"></a>

## Audio::FQuartzOffset::SetOffsetMusical

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 193 · function

```
void Audio::FQuartzOffset::SetOffsetMusical(EQuartzCommandQuantization Duration,double Multiplier)
```

AST · строки 193–197

```
195 Вызывает OffsetInMilliseconds.Reset()
196 Вызывает OffsetAsDuration.Emplace(TPair<EQuartzCommandQuantization, float>(Duration, Multiplier))
```

<a id="sym-1309416"></a>

## Audio::FQuartzOffset::IsSetAsMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 199 · function

```
bool Audio::FQuartzOffset::IsSetAsMilliseconds() const
```

Возвращает результат OffsetInMilliseconds.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает OffsetInMilliseconds.IsSet()
```

<a id="sym-1309417"></a>

## Audio::FQuartzOffset::IsSetAsMusicalDuration

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 204 · function

```
bool Audio::FQuartzOffset::IsSetAsMusicalDuration() const
```

Возвращает результат OffsetAsDuration.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает OffsetAsDuration.IsSet()
```

<a id="sym-1309418"></a>

## Audio::FQuartzOffset::GetOffsetInAudioFrames

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.cpp, строка 209 · function

```
int32 Audio::FQuartzOffset::GetOffsetInAudioFrames(const FQuartzClockTickRate & InTickRate)
```

AST · строки 209–235

```
212 Вызывает check(!(OffsetInMilliseconds.IsSet() && OffsetAsDuration.IsSet()))
214 Если (OffsetInMilliseconds.IsSet())
216   Объявляет — const double OffsetInSeconds = OffsetInMilliseconds.GetValue() * 1000.0;
217   Объявляет — const int32 OffsetInFrames = OffsetInSeconds * InTickRate.GetSampleRate();
219   Возвращает OffsetInFrames
221 Иначе
221   Если (OffsetAsDuration.IsSet())
223     Объявляет — auto [QuantizationType, Multiplier] = OffsetAsDuration.GetValue();
225     Если (QuantizationType == EQuartzCommandQuantization::None)
227       Возвращает 0
230     Возвращает static_cast<int32>(Multiplier * InTickRate.GetFramesPerDuration(QuantizationType))
233 Вызывает ensure(false)
234 Возвращает 0
```

<a id="sym-1309419"></a>

## FQuartzTickableObject::FQuartzTickableObject

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 52 · prototype

```
UE_API FQuartzTickableObject::FQuartzTickableObject()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309398)

Комментарий исходника

```
ctor
```

<a id="sym-1309420"></a>

## FQuartzTickableObject::FQuartzTickableObject

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 54 · prototype

```
FQuartzTickableObject::FQuartzTickableObject(const FQuartzTickableObject & Other)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309421"></a>

## FQuartzTickableObject::operator =

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 55 · prototype

```
FQuartzTickableObject & FQuartzTickableObject::operator =(const FQuartzTickableObject &)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1309422"></a>

## FQuartzTickableObject::~FQuartzTickableObject

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 58 · prototype

```
UE_API FQuartzTickableObject::~FQuartzTickableObject()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309399)

Комментарий исходника

```
dtor
```

<a id="sym-1309423"></a>

## FQuartzTickableObject::Init

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 60 · prototype

```
UE_API FQuartzTickableObject * FQuartzTickableObject::Init(UWorld * InWorldPtr)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309400)

<a id="sym-1309424"></a>

## FQuartzTickableObject::QuartzTick

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 63 · prototype

```
UE_API void FQuartzTickableObject::QuartzTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309409)

Комментарий исходника

```
called by the associated QuartzSubsystem
```

<a id="sym-1309425"></a>

## FQuartzTickableObject::QuartzIsTickable

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 65 · prototype

```
UE_API bool FQuartzTickableObject::QuartzIsTickable() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309410)

<a id="sym-1309426"></a>

## FQuartzTickableObject::AddMetronomeBpDelegate

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 67 · prototype

```
UE_API void FQuartzTickableObject::AddMetronomeBpDelegate(EQuartzCommandQuantization InQuantizationBoundary,const FOnQuartzMetronomeEventBP & OnQuantizationEvent)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309411)

<a id="sym-1309427"></a>

## FQuartzTickableObject::IsInitialized

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 69 · function

```
bool FQuartzTickableObject::IsInitialized() const
```

Возвращает результат QuartzSubscriptionToken.IsSubscribed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает QuartzSubscriptionToken.IsSubscribed()
```

<a id="sym-1309428"></a>

## FQuartzTickableObject::GetQuartzSubscriber

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 71 · prototype

```
UE_API Audio::FQuartzGameThreadSubscriber FQuartzTickableObject::GetQuartzSubscriber()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309408)

<a id="sym-1309429"></a>

## FQuartzTickableObject::AddCommandDelegate

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 73 · prototype

```
UE_API int32 FQuartzTickableObject::AddCommandDelegate(const FOnQuartzCommandEventBP & InDelegate)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309402)

<a id="sym-1309430"></a>

## FQuartzTickableObject::ExecCommand

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 76 · function

```
void FQuartzTickableObject::ExecCommand(const Audio::FQuartzQuantizedCommandDelegateData & Data)
```

Передаёт управление OnCommandEvent с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 76–76

```
76 Вызывает OnCommandEvent(Data)
```

<a id="sym-1309431"></a>

## FQuartzTickableObject::ExecCommand

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 79 · function

```
void FQuartzTickableObject::ExecCommand(const Audio::FQuartzMetronomeDelegateData & Data)
```

Передаёт управление OnMetronomeEvent с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает OnMetronomeEvent(Data)
```

<a id="sym-1309432"></a>

## FQuartzTickableObject::ExecCommand

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 82 · function

```
void FQuartzTickableObject::ExecCommand(const Audio::FQuartzQueueCommandData & Data)
```

Передаёт управление OnQueueCommandEvent с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает OnQueueCommandEvent(Data)
```

<a id="sym-1309433"></a>

## FQuartzTickableObject::OnCommandEvent

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 85 · prototype

```
UE_API void FQuartzTickableObject::OnCommandEvent(const Audio::FQuartzQuantizedCommandDelegateData & Data)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309403)

Комментарий исходника

```
required by TQuartzShareableCommandQueue template
```

<a id="sym-1309434"></a>

## FQuartzTickableObject::OnMetronomeEvent

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 86 · prototype

```
UE_API void FQuartzTickableObject::OnMetronomeEvent(const Audio::FQuartzMetronomeDelegateData & Data)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309404)

<a id="sym-1309435"></a>

## FQuartzTickableObject::OnQueueCommandEvent

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 87 · prototype

```
UE_API void FQuartzTickableObject::OnQueueCommandEvent(const Audio::FQuartzQueueCommandData & Data)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309405)

<a id="sym-1309436"></a>

## FQuartzTickableObject::ProcessCommand

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 90 · function

```
void FQuartzTickableObject::ProcessCommand(const Audio::FQuartzQuantizedCommandDelegateData & Data)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1309437"></a>

## FQuartzTickableObject::ProcessCommand

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 91 · function

```
void FQuartzTickableObject::ProcessCommand(const Audio::FQuartzMetronomeDelegateData & Data)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1309438"></a>

## FQuartzTickableObject::ProcessCommand

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 92 · function

```
void FQuartzTickableObject::ProcessCommand(const Audio::FQuartzQueueCommandData & Data)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1309439"></a>

## FQuartzTickableObject::GetQuartzOffset

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 95 · function

```
const Audio::FQuartzOffset & FQuartzTickableObject::GetQuartzOffset() const
```

Границы Ctags · строки 95–95

```
95 Возвращает NotificationOffset
```

<a id="sym-1309440"></a>

## FQuartzTickableObject::SetNotificationAnticipationAmountMilliseconds

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 98 · prototype

```
UE_API void FQuartzTickableObject::SetNotificationAnticipationAmountMilliseconds(const double Milliseconds)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309406)

<a id="sym-1309441"></a>

## FQuartzTickableObject::SetNotificationAnticipationAmountMusicalDuration

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 99 · prototype

```
UE_API void FQuartzTickableObject::SetNotificationAnticipationAmountMusicalDuration(const EQuartzCommandQuantization Duration,const double Multiplier)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309407)

<a id="sym-1309442"></a>

## FQuartzTickableObject::QuartzUnsubscribe

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 101 · prototype

```
UE_API void FQuartzTickableObject::QuartzUnsubscribe()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309401)

<a id="sym-1309443"></a>

## FQuartzTickableObject::ShouldUnsubscribe

Source/Runtime/Engine/Classes/Sound/QuartzSubscription.h, строка 102 · function

```
bool FQuartzTickableObject::ShouldUnsubscribe()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–102

```
102 Возвращает false
```

<a id="sym-1309444"></a>

## FQuartzSubscriptionToken::FQuartzSubscriptionToken

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.cpp, строка 8 · function

```
FQuartzSubscriptionToken::FQuartzSubscriptionToken()
```

AST · строки 8–10

```
9 Инициализирует — : SubscribingObject(nullptr)
10 Пустое тело функции.
```

<a id="sym-1309445"></a>

## FQuartzSubscriptionToken::~FQuartzSubscriptionToken

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.cpp, строка 12 · function

```
FQuartzSubscriptionToken::~FQuartzSubscriptionToken()
```

Передаёт управление Unsubscribe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Unsubscribe()
```

<a id="sym-1309446"></a>

## FQuartzSubscriptionToken::Subscribe

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.cpp, строка 17 · function

```
void FQuartzSubscriptionToken::Subscribe(FQuartzTickableObject * Subscriber,UQuartzSubsystem * QuartzSubsystem)
```

AST · строки 17–53

```
19 Если (IsSubscribed())
21   Завершает вызов без значения
24 Если (ensure(Subscriber))
26   Записывает в SubscribingObject значение Subscriber
28 Иначе
30   Вызывает UE_LOGF(LogAudioQuartz, Error, "Invalid subscribing object.")
31   Завершает вызов без значения
34 Если (ensure(QuartzSubsystem))
36   Записывает в TickableObjectManagerPtr значение QuartzSubsystem->GetTickableObjectManager()
38 Иначе
40   Вызывает UE_LOGF(LogAudioQuartz, Error, "Unable to obtain Tickable Object Manager.")
41   Завершает вызов без значения
44 Объявляет — TSharedPtr<FQuartzTickableObjectsManager> ObjManagerPtr = GetTickableObjectManager();
45 Если (ObjManagerPtr.IsValid())
47   Вызывает ObjManagerPtr->SubscribeToQuartzTick(SubscribingObject)
49 Иначе
51   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Unable to subscribe to Quartz tick. Tickable Object Manager pointer is not valid.")
```

<a id="sym-1309447"></a>

## FQuartzSubscriptionToken::Unsubscribe

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.cpp, строка 55 · function

```
void FQuartzSubscriptionToken::Unsubscribe()
```

AST · строки 55–65

```
57 Объявляет — const TSharedPtr<FQuartzTickableObjectsManager> ObjManagerPtr = GetTickableObjectManager();
58 Если (ObjManagerPtr.IsValid())
60   Вызывает ObjManagerPtr->UnsubscribeFromQuartzTick(SubscribingObject)
63 Записывает в SubscribingObject значение nullptr
64 Записывает в TickableObjectManagerPtr значение nullptr
```

<a id="sym-1309448"></a>

## FQuartzSubscriptionToken::GetTickableObjectManager

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.cpp, строка 67 · function

```
TSharedPtr<FQuartzTickableObjectsManager> FQuartzSubscriptionToken::GetTickableObjectManager()
```

AST · строки 67–71

```
69 Объявляет — TSharedPtr<FQuartzTickableObjectsManager> ObjManagerPtr = TickableObjectManagerPtr.Pin();
70 Возвращает ObjManagerPtr
```

<a id="sym-1309449"></a>

## FQuartzSubscriptionToken::IsSubscribed

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.cpp, строка 73 · function

```
bool FQuartzSubscriptionToken::IsSubscribed() const
```

Возвращает результат TickableObjectManagerPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает TickableObjectManagerPtr.IsValid()
```

<a id="sym-1309450"></a>

## FQuartzSubscriptionToken::FQuartzSubscriptionToken

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.h, строка 13 · prototype

```
FQuartzSubscriptionToken::FQuartzSubscriptionToken()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309444)

<a id="sym-1309451"></a>

## FQuartzSubscriptionToken::~FQuartzSubscriptionToken

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.h, строка 14 · prototype

```
FQuartzSubscriptionToken::~FQuartzSubscriptionToken()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309445)

<a id="sym-1309452"></a>

## FQuartzSubscriptionToken::Subscribe

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.h, строка 16 · prototype

```
void FQuartzSubscriptionToken::Subscribe(FQuartzTickableObject * Subscriber,UQuartzSubsystem * QuartzSubsystem)
```

[Разбор связанной реализации](symbols-1310.md#sym-1309446)

<a id="sym-1309453"></a>

## FQuartzSubscriptionToken::Unsubscribe

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.h, строка 17 · prototype

```
void FQuartzSubscriptionToken::Unsubscribe()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309447)

<a id="sym-1309454"></a>

## FQuartzSubscriptionToken::GetTickableObjectManager

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.h, строка 19 · prototype

```
TSharedPtr<FQuartzTickableObjectsManager> FQuartzSubscriptionToken::GetTickableObjectManager()
```

[Разбор связанной реализации](symbols-1310.md#sym-1309448)

<a id="sym-1309455"></a>

## FQuartzSubscriptionToken::IsSubscribed

Source/Runtime/Engine/Classes/Sound/QuartzSubscriptionToken.h, строка 20 · prototype

```
bool FQuartzSubscriptionToken::IsSubscribed() const
```

[Разбор связанной реализации](symbols-1310.md#sym-1309449)

<a id="sym-1309456"></a>

## UReverbEffect::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/ReverbEffect.h, строка 83 · prototype

```
void UReverbEffect::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349093)

<a id="sym-1309457"></a>

## FReverbSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/ReverbSettings.h, строка 50 · prototype

```
FReverbSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309458"></a>

## FReverbSettings::FReverbSettings

Source/Runtime/Engine/Classes/Sound/ReverbSettings.h, строка 78 · function

```
FReverbSettings::FReverbSettings()
```

AST · строки 78–88

```
79 Инициализирует — : bApplyReverb(true) #if WITH_EDITORONLY_DATA , ReverbType_DEPRECATED(REVERB_Default) #endif , ReverbEffect(nullptr) , ReverbPluginEffect(nullptr) , Volume(0.5f) , FadeTime(2.0f)
87 Пустое тело функции.
```

<a id="sym-1309459"></a>

## FReverbSettings::operator ==

Source/Runtime/Engine/Classes/Sound/ReverbSettings.h, строка 90 · prototype

```
bool FReverbSettings::operator ==(const FReverbSettings & Other) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349094)

<a id="sym-1309460"></a>

## FReverbSettings::operator !=

Source/Runtime/Engine/Classes/Sound/ReverbSettings.h, строка 91 · function

```
bool FReverbSettings::operator !=(const FReverbSettings & Other) const
```

AST · строки 91–91

```
91 Возвращает !(*this == Other)
```

<a id="sym-1309461"></a>

## FReverbSettings::PostSerialize

Source/Runtime/Engine/Classes/Sound/ReverbSettings.h, строка 94 · prototype

```
void FReverbSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349095)

<a id="sym-1309462"></a>

## Audio::FSoundWavePCMLoader::FSoundWavePCMLoader

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 29 · prototype

```
Audio::FSoundWavePCMLoader::FSoundWavePCMLoader()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349134)

<a id="sym-1309463"></a>

## Audio::FSoundWavePCMLoader::LoadSoundWave

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 32 · prototype

```
void Audio::FSoundWavePCMLoader::LoadSoundWave(USoundWave * InSoundWave,TFunction<void (const USoundWave * SoundWave,const Audio::FSampleBuffer & OutSampleBuffer)> OnLoaded,bool bSynchrounous=false)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349135)

Комментарий исходника

```
Loads a USoundWave, call on game thread. Unless called with bSynchnous set to true, this class will require Update() to be called on the game thread.
```

<a id="sym-1309464"></a>

## Audio::FSoundWavePCMLoader::Update

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 36 · prototype

```
void Audio::FSoundWavePCMLoader::Update()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349136)

Комментарий исходника

```
Update the loading state, should be called on the game thread.
```

<a id="sym-1309465"></a>

## Audio::FSoundWavePCMLoader::AddReferencedObjects

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 39 · prototype

```
void Audio::FSoundWavePCMLoader::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349137)

Комментарий исходника

```
~ GCObject Interface
```

<a id="sym-1309466"></a>

## Audio::FSoundWavePCMLoader::GetReferencerName

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 40 · prototype

```
FString Audio::FSoundWavePCMLoader::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349138)

<a id="sym-1309467"></a>

## Audio::FSoundWavePCMLoader::FLoadingSoundWaveInfo::FLoadingSoundWaveInfo

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 69 · function

```
Audio::FSoundWavePCMLoader::FLoadingSoundWaveInfo::FLoadingSoundWaveInfo()
```

AST · строки 69–73

```
70 Инициализирует — : SoundWave(nullptr) , Status(LoadStatus::None)
72 Пустое тело функции.
```

<a id="sym-1309468"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::FAsyncSoundWavePCMWriteWorker

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 120 · prototype

```
Audio::FAsyncSoundWavePCMWriteWorker::FAsyncSoundWavePCMWriteWorker(FSoundWavePCMWriter * InWriter,ESoundWavePCMWriteTaskType InTaskType,TFunction<void (const USoundWave *)> OnSuccess)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349163)

<a id="sym-1309469"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::~FAsyncSoundWavePCMWriteWorker

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 121 · prototype

```
Audio::FAsyncSoundWavePCMWriteWorker::~FAsyncSoundWavePCMWriteWorker()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349164)

<a id="sym-1309470"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::DoWork

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 126 · prototype

```
void Audio::FAsyncSoundWavePCMWriteWorker::DoWork()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349165)

Комментарий исходника

```
Performs write operations async.
```

<a id="sym-1309471"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::CanAbandon

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 128 · function

```
bool Audio::FAsyncSoundWavePCMWriteWorker::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–131

```
130 Возвращает true
```

<a id="sym-1309472"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::Abandon

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 133 · prototype

```
void Audio::FAsyncSoundWavePCMWriteWorker::Abandon()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349167)

<a id="sym-1309473"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::GetStatId

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 135 · function

```
TStatId Audio::FAsyncSoundWavePCMWriteWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncSoundWavePCMWriteWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncSoundWavePCMWriteWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1309474"></a>

## Audio::FSoundWavePCMWriter::FSoundWavePCMWriter

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 159 · prototype

```
Audio::FSoundWavePCMWriter::FSoundWavePCMWriter(int32 InChunkSize=WriterDefaultChunkSize)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349139)

<a id="sym-1309475"></a>

## Audio::FSoundWavePCMWriter::~FSoundWavePCMWriter

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 160 · prototype

```
Audio::FSoundWavePCMWriter::~FSoundWavePCMWriter()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349140)

<a id="sym-1309476"></a>

## Audio::FSoundWavePCMWriter::__anon12bf6d7c0102

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 165 · function

```
Audio::FSoundWavePCMWriter::__anon12bf6d7c0102(const USoundWave* ResultingWave)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Пустое тело функции.
```

<a id="sym-1309477"></a>

## Audio::FSoundWavePCMWriter::BeginGeneratingSoundWaveFromBuffer

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 165 · prototype

```
bool Audio::FSoundWavePCMWriter::BeginGeneratingSoundWaveFromBuffer(const TSampleBuffer<> & InSampleBuffer,USoundWave * InSoundWave=nullptr,TFunction<void (const USoundWave *)> OnSuccess=[](const USoundWave * ResultingWave){})
```

[Разбор связанной реализации](symbols-1350.md#sym-1349141)

Комментарий исходника

```
This kicks off an operation to write InSampleBuffer to SoundWaveToSaveTo.
If InSoundWave is not nullptr, the audio will be written directly into
Returns true on a successful start, false otherwise.
```

<a id="sym-1309478"></a>

## Audio::FSoundWavePCMWriter::__anon12bf6d7c0202

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 172 · function

```
Audio::FSoundWavePCMWriter::__anon12bf6d7c0202(const USoundWave* ResultingWave)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — []
172 Пустое тело функции.
```

<a id="sym-1309479"></a>

## Audio::FSoundWavePCMWriter::BeginWriteToSoundWave

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 172 · prototype

```
bool Audio::FSoundWavePCMWriter::BeginWriteToSoundWave(const FString & FileName,const TSampleBuffer<> & InSampleBuffer,FString InPath,TFunction<void (const USoundWave *)> OnSuccess=[](const USoundWave * ResultingWave){},TObjectPtr<USoundWave> InSoundWaveTransformationTarget=nullptr)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349142)

Комментарий исходника

```
This kicks off an operation to write InSampleBuffer to a USoundWave asset
at the specified file path relative to the project directory.
This function should only be used in the editor.
If a USoundWave asset already exists
InSoundWaveTransformationTarget is used to overwrite SoundWave data with its own transformations. (ex. marker data)
```

<a id="sym-1309480"></a>

## Audio::FSoundWavePCMWriter::__anon12bf6d7c0302

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 177 · function

```
Audio::FSoundWavePCMWriter::__anon12bf6d7c0302()
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — []
177 Пустое тело функции.
```

<a id="sym-1309481"></a>

## Audio::FSoundWavePCMWriter::BeginWriteToWavFile

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 177 · prototype

```
bool Audio::FSoundWavePCMWriter::BeginWriteToWavFile(const TSampleBuffer<> & InSampleBuffer,const FString & FileName,const FString & FilePath,TFunction<void ()> OnSuccess=[](){})
```

[Разбор связанной реализации](symbols-1350.md#sym-1349145)

Комментарий исходника

```
This writes out the InSampleBuffer as a wav file at the path specified by FilePath and FileName.
If FilePath is a relative path, it will be relative to the /Saved/BouncedWavFiles folder, otherwise specified absolute path will be used.
FileName should not contain the extension. This can be used in non-editor builds.
```

<a id="sym-1309482"></a>

## Audio::FSoundWavePCMWriter::SynchronouslyWriteSoundWave

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 182 · prototype

```
USoundWave * Audio::FSoundWavePCMWriter::SynchronouslyWriteSoundWave(const TSampleBuffer<> & InSampleBuffer,const FString * FileName=nullptr,const FString * FilePath=nullptr,TObjectPtr<USoundWave> InSoundWaveTransformationTarget=nullptr)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349149)

Комментарий исходника

```
This is a blocking call that will return the SoundWave generated from InSampleBuffer.
Optionally, if you're using the editor, you can also write the resulting soundwave out to the content browser using the FileName and FilePath parameters.
InSoundWaveTransformationTarget is used to overwrite SoundWave data with its own transformations. (ex. marker data)
```

<a id="sym-1309483"></a>

## Audio::FSoundWavePCMWriter::SynchronouslyWriteToWavFile

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 187 · prototype

```
bool Audio::FSoundWavePCMWriter::SynchronouslyWriteToWavFile(const TSampleBuffer<> & InSampleBuffer,const FString & FileName,const FString & FilePath,FString * OutFilePathName=nullptr)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349147)

Комментарий исходника

```
This blocking call writes out the InSampleBuffer as a wav file at the path specified by FilePath and FileName.
If FilePath is a relative path, it will be relative to the /Saved/BouncedWavFiles folder, otherwise specified absolute path will be used.
FileName should not contain the extension. This can be used in non-editor builds.
```

<a id="sym-1309484"></a>

## Audio::FSoundWavePCMWriter::CheckStatus

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 192 · prototype

```
float Audio::FSoundWavePCMWriter::CheckStatus(ESoundWavePCMWriterState * OutCurrentState=nullptr)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349152)

Комментарий исходника

```
Call this on the game thread to continue the write operation. Optionally provide a pointer
to an ESoundWavePCMWriterState which will be written to with the current state of the write operation.
Returns a float value from 0 to 1 indicating how complete the write operation is.
```

<a id="sym-1309485"></a>

## Audio::FSoundWavePCMWriter::CancelWrite

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 195 · prototype

```
void Audio::FSoundWavePCMWriter::CancelWrite()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349153)

Комментарий исходника

```
Aborts the current write operation.
```

<a id="sym-1309486"></a>

## Audio::FSoundWavePCMWriter::IsDone

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 198 · prototype

```
bool Audio::FSoundWavePCMWriter::IsDone()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349154)

Комментарий исходника

```
Whether we have finished the write operation, by either succeeding, failing, or being cancelled.
```

<a id="sym-1309487"></a>

## Audio::FSoundWavePCMWriter::Reset

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 201 · prototype

```
void Audio::FSoundWavePCMWriter::Reset()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349155)

Комментарий исходника

```
Clean up all resources used.
```

<a id="sym-1309488"></a>

## Audio::FSoundWavePCMWriter::GetFinishedSoundWave

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 204 · prototype

```
USoundWave * Audio::FSoundWavePCMWriter::GetFinishedSoundWave()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349156)

Комментарий исходника

```
Used to grab the a handle to the soundwave.
```

<a id="sym-1309489"></a>

## Audio::FSoundWavePCMWriter::SaveFinishedSoundWaveToPath

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 209 · prototype

```
void Audio::FSoundWavePCMWriter::SaveFinishedSoundWaveToPath(const FString & FileName,FString InPath=FPaths::EngineContentDir ())
```

[Разбор связанной реализации](symbols-1350.md#sym-1349157)

Комментарий исходника

```
This function can be used after generating a USoundWave by calling BeginGeneratingSoundWaveFromBuffer
to save the generated soundwave to an asset.
This is handy if you'd like to preview or edit the USoundWave before saving it to disk.
```

<a id="sym-1309490"></a>

## Audio::FSoundWavePCMWriter::ApplyBufferToSoundWave

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 241 · prototype

```
void Audio::FSoundWavePCMWriter::ApplyBufferToSoundWave()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349158)

Комментарий исходника

```
This is used to emplace CurrentBuffer in CurrentSoundWave.
```

<a id="sym-1309491"></a>

## Audio::FSoundWavePCMWriter::SerializeSoundWaveToAsset

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 244 · prototype

```
void Audio::FSoundWavePCMWriter::SerializeSoundWaveToAsset()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349159)

Комментарий исходника

```
This is used to save CurrentSoundWave within CurrentPackage.
```

<a id="sym-1309492"></a>

## Audio::FSoundWavePCMWriter::SerializeBufferToWavFile

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 247 · prototype

```
void Audio::FSoundWavePCMWriter::SerializeBufferToWavFile()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349161)

Комментарий исходника

```
This is used to write a WavFile in disk.
```

<a id="sym-1309493"></a>

## Audio::FSoundWavePCMWriter::CreateDirectoryIfNeeded

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 250 · prototype

```
bool Audio::FSoundWavePCMWriter::CreateDirectoryIfNeeded(FString & DirectoryPath)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349162)

Комментарий исходника

```
This checks to see if a directory exists and, if it does not, recursively adds the directory.
```

<a id="sym-1309494"></a>

## Audio::FSoundWavePCMWriter::PrepWavFileOutput

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 253 · prototype

```
bool Audio::FSoundWavePCMWriter::PrepWavFileOutput(const TSampleBuffer<> & InSampleBuffer,const FString & FileName,const FString & FilePath)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349144)

Комментарий исходника

```
Do some shared prep steps for WAV file export
```

<a id="sym-1309495"></a>

## Audio::FAudioRecordingData::~FAudioRecordingData

Source/Runtime/Engine/Classes/Sound/SampleBufferIO.h, строка 266 · prototype

```
Audio::FAudioRecordingData::~FAudioRecordingData()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309496"></a>

## FSoundAttenuationPluginSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 81 · prototype

```
FSoundAttenuationPluginSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309497"></a>

## FSoundAttenuationPluginSettings::AddStructReferencedObjects

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 99 · prototype

```
void FSoundAttenuationPluginSettings::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352309)

<a id="sym-1309498"></a>

## FAttenuationSubmixSendSettings::FAttenuationSubmixSendSettings

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 131 · prototype

```
FAttenuationSubmixSendSettings::FAttenuationSubmixSendSettings()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352311)

<a id="sym-1309499"></a>

## FSoundAttenuationSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 150 · prototype

```
FSoundAttenuationSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309500"></a>

## FSoundAttenuationSettings::FSoundAttenuationSettings

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 419 · prototype

```
FSoundAttenuationSettings::FSoundAttenuationSettings()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352299)

<a id="sym-1309501"></a>

## FSoundAttenuationSettings::~FSoundAttenuationSettings

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 420 · prototype

```
FSoundAttenuationSettings::~FSoundAttenuationSettings()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352300)

<a id="sym-1309502"></a>

## FSoundAttenuationSettings::FSoundAttenuationSettings

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 421 · prototype

```
FSoundAttenuationSettings::FSoundAttenuationSettings(const FSoundAttenuationSettings &)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352301)

<a id="sym-1309503"></a>

## FSoundAttenuationSettings::operator ==

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 423 · prototype

```
bool FSoundAttenuationSettings::operator ==(const FSoundAttenuationSettings & Other) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352306)

<a id="sym-1309504"></a>

## FSoundAttenuationSettings::PostSerialize

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 425 · prototype

```
void FSoundAttenuationSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352302)

<a id="sym-1309505"></a>

## FSoundAttenuationSettings::CollectAttenuationShapesForVisualization

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 428 · prototype

```
void FSoundAttenuationSettings::CollectAttenuationShapesForVisualization(TMultiMap<EAttenuationShape::Type,FBaseAttenuationSettings::AttenuationShapeDetails> & ShapeDetailsMap) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1309506"></a>

## FSoundAttenuationSettings::GetFocusPriorityScale

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 429 · prototype

```
float FSoundAttenuationSettings::GetFocusPriorityScale(const struct FGlobalFocusSettings & FocusSettings,float FocusFactor) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352303)

<a id="sym-1309507"></a>

## FSoundAttenuationSettings::GetFocusAttenuation

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 430 · prototype

```
float FSoundAttenuationSettings::GetFocusAttenuation(const struct FGlobalFocusSettings & FocusSettings,float FocusFactor) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352304)

<a id="sym-1309508"></a>

## FSoundAttenuationSettings::GetFocusDistanceScale

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 431 · prototype

```
float FSoundAttenuationSettings::GetFocusDistanceScale(const struct FGlobalFocusSettings & FocusSettings,float FocusFactor) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352305)

<a id="sym-1309509"></a>

## FSoundAttenuationSettings::AddStructReferencedObjects

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 433 · prototype

```
void FSoundAttenuationSettings::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352308)

<a id="sym-1309510"></a>

## Audio::AttenuationInterface::GetInterface

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 472 · prototype

```
Audio::FParameterInterfacePtr Audio::AttenuationInterface::GetInterface()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352312)

<a id="sym-1309511"></a>

## Audio::SpatializationInterface::GetInterface

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 485 · prototype

```
Audio::FParameterInterfacePtr Audio::SpatializationInterface::GetInterface()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352314)

<a id="sym-1309512"></a>

## Audio::SourceOrientationInterface::GetInterface

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 498 · prototype

```
Audio::FParameterInterfacePtr Audio::SourceOrientationInterface::GetInterface()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352316)

<a id="sym-1309513"></a>

## Audio::ListenerOrientationInterface::GetInterface

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 511 · prototype

```
Audio::FParameterInterfacePtr Audio::ListenerOrientationInterface::GetInterface()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352318)

<a id="sym-1309514"></a>

## Audio::SourceLocationInterface::GetInterface

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 525 · prototype

```
Audio::FParameterInterfacePtr Audio::SourceLocationInterface::GetInterface()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352320)

<a id="sym-1309515"></a>

## Audio::ListenerLocationInterface::GetInterface

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 539 · prototype

```
Audio::FParameterInterfacePtr Audio::ListenerLocationInterface::GetInterface()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352322)

<a id="sym-1309516"></a>

## Audio::SourceOcclusionInterface::GetInterface

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 551 · prototype

```
Audio::FParameterInterfacePtr Audio::SourceOcclusionInterface::GetInterface()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352324)

<a id="sym-1309517"></a>

## Audio::WorldTimeInterface::GetInterface

Source/Runtime/Engine/Classes/Sound/SoundAttenuation.h, строка 565 · prototype

```
Audio::FParameterInterfacePtr Audio::WorldTimeInterface::GetInterface()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352326)

<a id="sym-1309518"></a>

## USoundBase::AllowPropertyParsing

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 258 · prototype

```
void USoundBase::AllowPropertyParsing(const FProperty & TargetProperty)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352366)

Комментарий исходника

```
//~ Begin IAudioPropertiesSheetAssetUserInterface
```

<a id="sym-1309519"></a>

## USoundBase::IgnorePropertyParsing

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 259 · prototype

```
void USoundBase::IgnorePropertyParsing(const FProperty & PropertyToIgnore)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352367)

<a id="sym-1309520"></a>

## USoundBase::ShouldParseProperty

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 260 · prototype

```
bool USoundBase::ShouldParseProperty(const FProperty & TargetProperty) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352368)

<a id="sym-1309521"></a>

## USoundBase::InjectPropertySheet

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 269 · prototype

```
void USoundBase::InjectPropertySheet()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352369)

Комментарий исходника

```
Property Sheets support
```

<a id="sym-1309522"></a>

## USoundBase::BindToPropertySheetChanges

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 270 · prototype

```
void USoundBase::BindToPropertySheetChanges()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352370)

<a id="sym-1309523"></a>

## USoundBase::UnbindFromPropertySheetChanges

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 271 · prototype

```
void USoundBase::UnbindFromPropertySheetChanges()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352371)

<a id="sym-1309524"></a>

## USoundBase::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 281 · prototype

```
void USoundBase::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352352)

<a id="sym-1309525"></a>

## USoundBase::CanBeClusterRoot

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 283 · prototype

```
bool USoundBase::CanBeClusterRoot() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352353)

<a id="sym-1309526"></a>

## USoundBase::CanBeInCluster

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 284 · prototype

```
bool USoundBase::CanBeInCluster() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352354)

<a id="sym-1309527"></a>

## USoundBase::PreSave

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 285 · prototype

```
void USoundBase::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352355)

<a id="sym-1309528"></a>

## USoundBase::Serialize

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 286 · prototype

```
void USoundBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352356)

<a id="sym-1309529"></a>

## USoundBase::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 289 · prototype

```
void USoundBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352350)

<a id="sym-1309530"></a>

## USoundBase::PreEditChange

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 290 · prototype

```
void USoundBase::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352351)

<a id="sym-1309531"></a>

## USoundBase::IsPlayable

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 296 · prototype

```
bool USoundBase::IsPlayable() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352329)

Комментарий исходника

```
Returns whether the sound base is set up in a playable manner
```

<a id="sym-1309532"></a>

## USoundBase::SupportsSubtitles

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 299 · prototype

```
bool USoundBase::SupportsSubtitles() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352330)

Комментарий исходника

```
Returns whether sound supports subtitles.
```

<a id="sym-1309533"></a>

## USoundBase::HasAttenuationNode

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 302 · prototype

```
bool USoundBase::HasAttenuationNode() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352331)

Комментарий исходника

```
Returns whether or not this sound base has an attenuation node.
```

<a id="sym-1309534"></a>

## USoundBase::GetAttenuationSettingsToApply

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 305 · prototype

```
const FSoundAttenuationSettings * USoundBase::GetAttenuationSettingsToApply() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352332)

Комментарий исходника

```
Returns a pointer to the attenuation settings that are to be applied for this node
```

<a id="sym-1309535"></a>

## USoundBase::GetMaxDistance

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 310 · prototype

```
float USoundBase::GetMaxDistance() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352333)

Комментарий исходника

```
Returns the farthest distance at which the sound could be heard
```

<a id="sym-1309536"></a>

## USoundBase::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 315 · prototype

```
float USoundBase::GetDuration() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352334)

Комментарий исходника

```
Returns the length of the sound
```

<a id="sym-1309537"></a>

## USoundBase::HasDelayNode

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 318 · prototype

```
bool USoundBase::HasDelayNode() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352335)

Комментарий исходника

```
Returns whether or not this sound has a delay node, which means it's possible for the sound to not generate audio for a while.
```

<a id="sym-1309538"></a>

## USoundBase::HasConcatenatorNode

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 321 · prototype

```
bool USoundBase::HasConcatenatorNode() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352336)

Комментарий исходника

```
Returns whether or not this sound has a sequencer node, which means it's possible for the owning active sound to persist even though it's not generating audio.
```

<a id="sym-1309539"></a>

## USoundBase::IsPlayWhenSilent

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 324 · prototype

```
bool USoundBase::IsPlayWhenSilent() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352337)

Комментарий исходника

```
Returns true if any of the sounds in the sound have "play when silent" enabled.
```

<a id="sym-1309540"></a>

## USoundBase::GetVolumeMultiplier

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 326 · prototype

```
float USoundBase::GetVolumeMultiplier()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352338)

<a id="sym-1309541"></a>

## USoundBase::GetPitchMultiplier

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 327 · prototype

```
float USoundBase::GetPitchMultiplier()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352339)

<a id="sym-1309542"></a>

## USoundBase::GetSubtitlePriority

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 330 · function

```
float USoundBase::GetSubtitlePriority() const
```

AST · строки 330–330

```
330 Возвращает DEFAULT_SUBTITLE_PRIORITY
```

<a id="sym-1309543"></a>

## USoundBase::ShouldApplyInteriorVolumes

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 333 · prototype

```
bool USoundBase::ShouldApplyInteriorVolumes()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352342)

Комментарий исходника

```
Returns whether or not any part of this sound wants interior volumes applied to it
```

<a id="sym-1309544"></a>

## USoundBase::GetCurveData

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 338 · function

```
class:UCurveTable * USoundBase::GetCurveData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 338–338

```
338 Возвращает nullptr
```

<a id="sym-1309545"></a>

## USoundBase::IsLooping

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 341 · prototype

```
bool USoundBase::IsLooping() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352341)

Комментарий исходника

```
Returns whether or not this sound is looping. TODO: Deprecate this to only use IsOneshot() in a MetaSound world.
```

<a id="sym-1309546"></a>

## USoundBase::IsOneShot

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 344 · prototype

```
bool USoundBase::IsOneShot() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352340)

Комментарий исходника

```
Query if it's one shot. One shot is defined as a sound which is intended to have a fixed duration.
```

<a id="sym-1309547"></a>

## USoundBase::IsProcedurallyGenerated

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 347 · function

```
bool USoundBase::IsProcedurallyGenerated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 347–347

```
347 Возвращает false
```

<a id="sym-1309548"></a>

## USoundBase::Parse

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 350 · function

```
void USoundBase::Parse(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 350–350

```
350 Пустое тело функции.
```

<a id="sym-1309549"></a>

## USoundBase::GetSoundClass

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 353 · prototype

```
USoundClass * USoundBase::GetSoundClass() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352343)

Комментарий исходника

```
Returns the SoundClass used for this sound.
```

<a id="sym-1309550"></a>

## USoundBase::GetSoundSubmix

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 356 · prototype

```
USoundSubmixBase * USoundBase::GetSoundSubmix() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352344)

Комментарий исходника

```
Returns the SoundSubmix used for this sound.
```

<a id="sym-1309551"></a>

## USoundBase::GetSoundSubmixSends

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 359 · prototype

```
void USoundBase::GetSoundSubmixSends(TArray<FSoundSubmixSendInfo> & OutSends) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352345)

Комментарий исходника

```
Returns the sound submix sends for this sound.
```

<a id="sym-1309552"></a>

## USoundBase::GetSoundSourceBusSends

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 362 · prototype

```
void USoundBase::GetSoundSourceBusSends(EBusSendType BusSendType,TArray<FSoundSourceBusSendInfo> & OutSends) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352346)

Комментарий исходника

```
Returns the sound source sends for this sound.
```

<a id="sym-1309553"></a>

## USoundBase::GetConcurrencyHandles

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 365 · prototype

```
void USoundBase::GetConcurrencyHandles(TArray<FConcurrencyHandle> & OutConcurrencyHandles) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352347)

Комментарий исходника

```
Returns an array of FSoundConcurrencySettings handles.
```

<a id="sym-1309554"></a>

## USoundBase::GetPriority

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 368 · prototype

```
float USoundBase::GetPriority() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352348)

Комментарий исходника

```
Returns the priority to use when evaluating concurrency.
```

<a id="sym-1309555"></a>

## USoundBase::GetSoundWavesWithCookedAnalysisData

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 370 · prototype

```
bool USoundBase::GetSoundWavesWithCookedAnalysisData(TArray<USoundWave * > & OutSoundWaves)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352349)

Комментарий исходника

```
Returns whether the sound has cooked analysis data (e.g. FFT or envelope following data) and returns sound waves which have cooked data.
```

<a id="sym-1309556"></a>

## USoundBase::HasCookedFFTData

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 373 · function

```
bool USoundBase::HasCookedFFTData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 373–373

```
373 Возвращает false
```

<a id="sym-1309557"></a>

## USoundBase::HasCookedAmplitudeEnvelopeData

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 374 · function

```
bool USoundBase::HasCookedAmplitudeEnvelopeData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 374–374

```
374 Возвращает false
```

<a id="sym-1309558"></a>

## USoundBase::AddAssetUserData

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 377 · prototype

```
void USoundBase::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352357)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1309559"></a>

## USoundBase::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 378 · prototype

```
void USoundBase::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352359)

<a id="sym-1309560"></a>

## USoundBase::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 379 · prototype

```
UAssetUserData * USoundBase::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352358)

<a id="sym-1309561"></a>

## USoundBase::GetAssetUserDataArray

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 380 · prototype

```
const TArray<UAssetUserData * > * USoundBase::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352360)

<a id="sym-1309562"></a>

## USoundBase::InitParameters

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 384 · prototype

```
void USoundBase::InitParameters(TArray<FAudioParameter> & ParametersToInit,FName InFeatureName=NAME_None)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352362)

Комментарий исходника

```
Called from the Game Thread prior to attempting to pass parameters to the ParameterTransmitter.
```

<a id="sym-1309563"></a>

## USoundBase::InitResources

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 387 · function

```
void USoundBase::InitResources()
```

AST · строки 387–387

```
387 Пустое тело функции.
```

<a id="sym-1309564"></a>

## USoundBase::ImplementsParameterInterface

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 390 · function

```
bool USoundBase::ImplementsParameterInterface(Audio::FParameterInterfacePtr InParameterInterface) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 390–390

```
390 Возвращает false
```

<a id="sym-1309565"></a>

## USoundBase::CreateSoundGenerator

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 393 · function

```
ISoundGeneratorPtr USoundBase::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 393–393

```
393 Возвращает nullptr
```

<a id="sym-1309566"></a>

## USoundBase::CreateSoundGenerator

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 396 · function

```
ISoundGeneratorPtr USoundBase::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams,TArray<FAudioParameter> && InDefaultParameters)
```

Возвращает результат CreateSoundGenerator с аргументами InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает CreateSoundGenerator(InParams)
```

<a id="sym-1309567"></a>

## USoundBase::CreateParameterTransmitter

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 399 · prototype

```
TSharedPtr<Audio::IParameterTransmitter> USoundBase::CreateParameterTransmitter(Audio::FParameterTransmitterInitParams && InParams) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352361)

Комментарий исходника

```
Creates a parameter transmitter for communicating with active sound instances.
```

<a id="sym-1309568"></a>

## USoundBase::IsParameterValid

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 402 · prototype

```
bool USoundBase::IsParameterValid(const FAudioParameter & InParameter) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352363)

Комментарий исходника

```
Returns whether parameter is valid input for the given sound
```

<a id="sym-1309569"></a>

## USoundBase::GetAllDefaultParameters

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 405 · function

```
bool USoundBase::GetAllDefaultParameters(TArray<FAudioParameter> & OutParameters) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 405–405

```
405 Возвращает false
```

<a id="sym-1309570"></a>

## USoundBase::EnableSubmixSendsOnPreview

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 408 · function

```
bool USoundBase::EnableSubmixSendsOnPreview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 408–408

```
408 Возвращает false
```

<a id="sym-1309571"></a>

## USoundBase::IsAttenuationSettingsEditable

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 412 · function

```
bool USoundBase::IsAttenuationSettingsEditable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 412–412

```
412 Возвращает true
```

<a id="sym-1309572"></a>

## USoundBase::SetTimecodeOffset

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 415 · prototype

```
void USoundBase::SetTimecodeOffset(const FSoundTimecodeOffset & InTimecodeOffset)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352364)

<a id="sym-1309573"></a>

## USoundBase::GetTimecodeOffset

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 416 · prototype

```
TOptional<FSoundTimecodeOffset> USoundBase::GetTimecodeOffset() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352365)

<a id="sym-1309574"></a>

## USoundBase::ComputeMaxDistance

Source/Runtime/Engine/Classes/Sound/SoundBase.h, строка 421 · prototype

```
float USoundBase::ComputeMaxDistance() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352372)

<a id="sym-1309575"></a>

## FSoundClassEditorData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 29 · prototype

```
FSoundClassEditorData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309576"></a>

## FSoundClassEditorData::FSoundClassEditorData

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 36 · function

```
FSoundClassEditorData::FSoundClassEditorData()
```

AST · строки 36–40

```
37 Инициализирует — : NodePosX(0) , NodePosY(0)
39 Пустое тело функции.
```

<a id="sym-1309577"></a>

## operator <<

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 43 · function

```
FArchive & operator <<(FArchive & Ar,FSoundClassEditorData & MySoundClassEditorData)
```

Границы Ctags · строки 43–46

```
45 Возвращает Ar << MySoundClassEditorData.NodePosX << MySoundClassEditorData.NodePosY
```

<a id="sym-1309578"></a>

## FSoundClassProperties::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 56 · prototype

```
FSoundClassProperties::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309579"></a>

## FSoundClassProperties::FSoundClassProperties

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 148 · prototype

```
FSoundClassProperties::FSoundClassProperties()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352373)

<a id="sym-1309580"></a>

## FSoundClassDynamicProperties::FSoundClassDynamicProperties

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 157 · function

```
FSoundClassDynamicProperties::FSoundClassDynamicProperties()
```

AST · строки 157–160

```
158 Инициализирует — : AttenuationScaleParam(1.0f)
159 Пустое тело функции.
```

<a id="sym-1309581"></a>

## FPassiveSoundMixModifier::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 169 · prototype

```
FPassiveSoundMixModifier::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309582"></a>

## FPassiveSoundMixModifier::FPassiveSoundMixModifier

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 183 · function

```
FPassiveSoundMixModifier::FPassiveSoundMixModifier()
```

AST · строки 183–188

```
184 Инициализирует — : SoundMix(NULL) , MinVolumeThreshold(0.f) , MaxVolumeThreshold(10.f)
187 Пустое тело функции.
```

<a id="sym-1309583"></a>

## ISoundClassAudioEditor::~ISoundClassAudioEditor

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 199 · prototype

```
ISoundClassAudioEditor::~ISoundClassAudioEditor()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309584"></a>

## ISoundClassAudioEditor::RefreshGraphLinks

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 202 · prototype

```
void ISoundClassAudioEditor::RefreshGraphLinks(UEdGraph * SoundClassGraph)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309585"></a>

## USoundClass::Serialize

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 239 · prototype

```
void USoundClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352380)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1309586"></a>

## USoundClass::GetDesc

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 240 · prototype

```
FString USoundClass::GetDesc(void)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352382)

<a id="sym-1309587"></a>

## USoundClass::BeginDestroy

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 241 · prototype

```
void USoundClass::BeginDestroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352381)

<a id="sym-1309588"></a>

## USoundClass::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 242 · prototype

```
void USoundClass::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352375)

<a id="sym-1309589"></a>

## USoundClass::PreEditChange

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 244 · prototype

```
void USoundClass::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352376)

<a id="sym-1309590"></a>

## USoundClass::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 245 · prototype

```
void USoundClass::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352377)

<a id="sym-1309591"></a>

## USoundClass::Interpolate

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 253 · prototype

```
void USoundClass::Interpolate(float InterpValue,FSoundClassProperties & Current,const FSoundClassProperties & Start,const FSoundClassProperties & End)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352379)

Комментарий исходника

```
Get the parameters for the sound mix.
```

<a id="sym-1309592"></a>

## USoundClass::AddAssetUserData

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 256 · prototype

```
void USoundClass::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352383)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1309593"></a>

## USoundClass::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 257 · prototype

```
void USoundClass::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352385)

<a id="sym-1309594"></a>

## USoundClass::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 258 · prototype

```
UAssetUserData * USoundClass::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352384)

<a id="sym-1309595"></a>

## USoundClass::GetAssetUserDataArray

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 259 · prototype

```
const TArray<UAssetUserData * > * USoundClass::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352386)

<a id="sym-1309596"></a>

## USoundClass::RecurseCheckChild

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 267 · prototype

```
bool USoundClass::RecurseCheckChild(USoundClass * ChildSoundClass)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352387)

Комментарий исходника

```
@return true if the child sound class exists in the tree
```

<a id="sym-1309597"></a>

## USoundClass::SetParentClass

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 274 · prototype

```
void USoundClass::SetParentClass(USoundClass * InParentClass)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352388)

Комментарий исходника

```
Set the parent class of this SoundClass, removing it as a child from its previous owner

@param	InParentClass	The New Parent Class of this
```

<a id="sym-1309598"></a>

## USoundClass::AddReferencedObjects

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 282 · prototype

```
void USoundClass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352389)

Комментарий исходника

```
Add Referenced objects

@param	InThis SoundClass we are adding references from.
@param	Collector Reference Collector
```

<a id="sym-1309599"></a>

## USoundClass::RefreshAllGraphs

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 289 · prototype

```
void USoundClass::RefreshAllGraphs(bool bIgnoreThis)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352390)

Комментарий исходника

```
Refresh all EdGraph representations of SoundClasses

@param	bIgnoreThis	Whether to ignore this SoundClass if it's already up to date
```

<a id="sym-1309600"></a>

## USoundClass::SetSoundClassAudioEditor

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 292 · prototype

```
void USoundClass::SetSoundClassAudioEditor(TSharedPtr<ISoundClassAudioEditor> InSoundClassAudioEditor)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352391)

Комментарий исходника

```
Sets the sound cue graph editor implementation.
```

<a id="sym-1309601"></a>

## USoundClass::GetSoundClassAudioEditor

Source/Runtime/Engine/Classes/Sound/SoundClass.h, строка 295 · prototype

```
TSharedPtr<ISoundClassAudioEditor> USoundClass::GetSoundClassAudioEditor()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352392)

Комментарий исходника

```
Gets the sound cue graph editor implementation.
```

<a id="sym-1309602"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioConcurrency,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1309603"></a>

## FSoundConcurrencySettings::FSoundConcurrencySettings

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 172 · prototype

```
FSoundConcurrencySettings::FSoundConcurrencySettings()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352397)

<a id="sym-1309604"></a>

## FSoundConcurrencySettings::GetMaxCount

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 177 · prototype

```
int32 FSoundConcurrencySettings::GetMaxCount() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352398)

Комментарий исходника

```
Returns the MaxCount as a per-platform integer value.
```

<a id="sym-1309605"></a>

## FSoundConcurrencySettings::SetMaxCount

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 183 · prototype

```
bool FSoundConcurrencySettings::SetMaxCount(int32 InMaxCount)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352399)

Комментарий исходника

```
Applies the given integer value as the group's MaxCount if passed valid MaxCount (greater than 0) and MaxCount platform scaling is enabled.
Returns true if successfully set, false if not.
```

<a id="sym-1309606"></a>

## FSoundConcurrencySettings::SetEnableMaxCountPlatformScaling

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 189 · prototype

```
void FSoundConcurrencySettings::SetEnableMaxCountPlatformScaling(bool bEnabled)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352400)

Комментарий исходника

```
Enables or disables MaxCount platform scaling.
```

<a id="sym-1309607"></a>

## FSoundConcurrencySettings::IsMaxCountPlatformScalingEnabled

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 194 · prototype

```
bool FSoundConcurrencySettings::IsMaxCountPlatformScalingEnabled() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352401)

Комментарий исходника

```
Returns whether or not platform scaling is enabled for MaxCount.
```

<a id="sym-1309608"></a>

## FSoundConcurrencySettings::SetPlatformMaxCount

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 199 · prototype

```
bool FSoundConcurrencySettings::SetPlatformMaxCount(FPerPlatformInt InMaxCount)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352402)

Комментарий исходника

```
If MaxCount platform scaling is enabled, applying the given per-platform integer value as the MaxCount.
```

<a id="sym-1309609"></a>

## FSoundConcurrencySettings::GetVolumeScale

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 205 · prototype

```
float FSoundConcurrencySettings::GetVolumeScale() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352404)

Комментарий исходника

```
Retrieves the volume scale
```

<a id="sym-1309610"></a>

## FSoundConcurrencySettings::IsEvictionSupported

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 211 · prototype

```
bool FSoundConcurrencySettings::IsEvictionSupported() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352405)

Комментарий исходника

```
Whether or not ResolutionRule supports eviction, wherein eviction is the ability to keep a sound
from playing prior to start and culling is the requirement of a sound to initialize and actively parse
prior to being removed from a concurrency group.
```

<a id="sym-1309611"></a>

## USoundConcurrency::SetMaxCount

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 229 · prototype

```
bool USoundConcurrency::SetMaxCount(int32 InMaxCount)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352396)

Комментарий исходника

```
Applies the given integer value as the group's MaxCount if passed valid MaxCount (greater than 0) and MaxCount platform scaling is enabled.
Returns true if successfully set, false if not.
```

<a id="sym-1309612"></a>

## FConcurrencyHandle::FConcurrencyHandle

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 249 · prototype

```
FConcurrencyHandle::FConcurrencyHandle(const FSoundConcurrencySettings & InSettings)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352406)

Комментарий исходника

```
Constructs a handle from concurrency override settings
```

<a id="sym-1309613"></a>

## FConcurrencyHandle::FConcurrencyHandle

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 252 · prototype

```
FConcurrencyHandle::FConcurrencyHandle(const USoundConcurrency & Concurrency)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352407)

Комментарий исходника

```
Constructs a handle to a concurrency asset
```

<a id="sym-1309614"></a>

## FConcurrencyHandle::GetMode

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 254 · prototype

```
EConcurrencyMode FConcurrencyHandle::GetMode(const FActiveSound & ActiveSound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352408)

<a id="sym-1309615"></a>

## FConcurrencySoundData::FConcurrencySoundData

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 270 · function

```
FConcurrencySoundData::FConcurrencySoundData()
```

AST · строки 270–277

```
271 Инициализирует — : Generation(0) , LerpTime(0.0f) , Elapsed(0.0f) , DbTargetVolume(0.0f) , DbStartVolume(0.0f)
276 Пустое тело функции.
```

<a id="sym-1309616"></a>

## FConcurrencySoundData::Update

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 279 · prototype

```
void FConcurrencySoundData::Update(float InElapsed)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352409)

<a id="sym-1309617"></a>

## FConcurrencySoundData::GetLerpTime

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 281 · prototype

```
float FConcurrencySoundData::GetLerpTime() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352410)

<a id="sym-1309618"></a>

## FConcurrencySoundData::GetVolume

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 282 · prototype

```
float FConcurrencySoundData::GetVolume(bool bInDecibels=false) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352411)

<a id="sym-1309619"></a>

## FConcurrencySoundData::GetTargetVolume

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 283 · prototype

```
float FConcurrencySoundData::GetTargetVolume(bool bInDecibels=false) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352412)

<a id="sym-1309620"></a>

## FConcurrencySoundData::SetTarget

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 285 · prototype

```
void FConcurrencySoundData::SetTarget(float InTargetVolume,float InLerpTime)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352413)

<a id="sym-1309621"></a>

## FConcurrencyGroup::FConcurrencyGroup

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 304 · prototype

```
FConcurrencyGroup::FConcurrencyGroup(FConcurrencyGroupID GroupID,const FConcurrencyHandle & ConcurrencyHandle)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352414)

Комментарий исходника

```
Constructor for the max concurrency active sound entry.
```

<a id="sym-1309622"></a>

## FConcurrencyGroup::GenerateNewID

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 306 · prototype

```
FConcurrencyGroupID FConcurrencyGroup::GenerateNewID()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352415)

<a id="sym-1309623"></a>

## FConcurrencyGroup::GetActiveSounds

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 309 · prototype

```
const TArray<FActiveSound * > & FConcurrencyGroup::GetActiveSounds() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352416)

Комментарий исходника

```
Returns the active sounds array.
```

<a id="sym-1309624"></a>

## FConcurrencyGroup::GetGroupID

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 312 · prototype

```
FConcurrencyGroupID FConcurrencyGroup::GetGroupID() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352417)

Комментарий исходника

```
Returns the id of the concurrency group
```

<a id="sym-1309625"></a>

## FConcurrencyGroup::GetNextGeneration

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 315 · prototype

```
const int32 FConcurrencyGroup::GetNextGeneration() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352418)

Комментарий исходника

```
Returns the current generation (effectively, the number of concurrency sound instances active)
```

<a id="sym-1309626"></a>

## FConcurrencyGroup::GetSettings

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 318 · prototype

```
const FSoundConcurrencySettings & FConcurrencyGroup::GetSettings() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352419)

Комментарий исходника

```
Returns the settings associated with the group
```

<a id="sym-1309627"></a>

## FConcurrencyGroup::GetObjectID

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 321 · prototype

```
FConcurrencyObjectID FConcurrencyGroup::GetObjectID() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352420)

Комментарий исходника

```
Returns the parent object ID
```

<a id="sym-1309628"></a>

## FConcurrencyGroup::IsEmpty

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 324 · prototype

```
bool FConcurrencyGroup::IsEmpty() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352421)

Комментарий исходника

```
Determines if the group is full.
```

<a id="sym-1309629"></a>

## FConcurrencyGroup::IsFull

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 327 · prototype

```
bool FConcurrencyGroup::IsFull() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352422)

Комментарий исходника

```
Determines if the group is full.
```

<a id="sym-1309630"></a>

## FConcurrencyGroup::AddActiveSound

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 330 · prototype

```
void FConcurrencyGroup::AddActiveSound(FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352423)

Комментарий исходника

```
Adds an active sound to the active sound array.
```

<a id="sym-1309631"></a>

## FConcurrencyGroup::RemoveActiveSound

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 333 · prototype

```
void FConcurrencyGroup::RemoveActiveSound(FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352424)

Комментарий исходника

```
Removes an active sound from the active sound array.
```

<a id="sym-1309632"></a>

## FConcurrencyGroup::UpdateGeneration

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 336 · prototype

```
void FConcurrencyGroup::UpdateGeneration(FActiveSound * NewActiveSound=nullptr)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352425)

Комментарий исходника

```
Updates volume based on distance generation if set as VolumeScaleMode
```

<a id="sym-1309633"></a>

## FConcurrencyGroup::CullSoundsDueToMaxConcurrency

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 339 · prototype

```
void FConcurrencyGroup::CullSoundsDueToMaxConcurrency()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352428)

Комментарий исходника

```
Sorts the active sound if concurrency settings require culling post playback
```

<a id="sym-1309634"></a>

## FConcurrencyGroup::SetLastTimePlayed

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 342 · function

```
void FConcurrencyGroup::SetLastTimePlayed(float InLastTimePlayed)
```

Выполняет присваивание LastTimePlayed из InLastTimePlayed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–342

```
342 Записывает в LastTimePlayed значение InLastTimePlayed
```

<a id="sym-1309635"></a>

## FConcurrencyGroup::CanPlaySoundNow

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 345 · prototype

```
bool FConcurrencyGroup::CanPlaySoundNow(float InCurrentTime) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352431)

Комментарий исходника

```
Whether or not a sound would be rate limited if it tried to play right now.
```

<a id="sym-1309636"></a>

## FSoundInstanceEntry::FSoundInstanceEntry

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 355 · function

```
FSoundInstanceEntry::FSoundInstanceEntry(FSoundObjectID SoundObjectID,FConcurrencyGroupID GroupID)
```

Передаёт управление SoundInstanceToConcurrencyGroup.Add с аргументами SoundObjectID, GroupID. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает SoundInstanceToConcurrencyGroup.Add(SoundObjectID, GroupID)
```

<a id="sym-1309637"></a>

## FOwnerConcurrencyMapEntry::FOwnerConcurrencyMapEntry

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 368 · function

```
FOwnerConcurrencyMapEntry::FOwnerConcurrencyMapEntry(FConcurrencyObjectID ConcurrencyObjectID,FConcurrencyGroupID GroupID)
```

Передаёт управление ConcurrencyObjectToConcurrencyGroup.Add с аргументами ConcurrencyObjectID, GroupID. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает ConcurrencyObjectToConcurrencyGroup.Add(ConcurrencyObjectID, GroupID)
```

<a id="sym-1309638"></a>

## FSoundConcurrencyManager::FSoundConcurrencyManager

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 387 · prototype

```
FSoundConcurrencyManager::FSoundConcurrencyManager(FAudioDevice * InAudioDevice)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352432)

<a id="sym-1309639"></a>

## FSoundConcurrencyManager::~FSoundConcurrencyManager

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 388 · prototype

```
FSoundConcurrencyManager::~FSoundConcurrencyManager()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352433)

<a id="sym-1309640"></a>

## FSoundConcurrencyManager::CreateNewActiveSound

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 391 · prototype

```
FActiveSound * FSoundConcurrencyManager::CreateNewActiveSound(const FActiveSound & NewActiveSound,bool bIsRetriggering)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352435)

Комментарий исходника

```
Returns a newly allocated active sound given the input active sound struct. Will return nullptr if the active sound concurrency evaluation doesn't allow for it.
```

<a id="sym-1309641"></a>

## FSoundConcurrencyManager::RemoveActiveSound

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 394 · prototype

```
void FSoundConcurrencyManager::RemoveActiveSound(FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352443)

Комментарий исходника

```
Removes the active sound from concurrency tracking when active sound is stopped.
```

<a id="sym-1309642"></a>

## FSoundConcurrencyManager::StopDueToVoiceStealing

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 397 · prototype

```
void FSoundConcurrencyManager::StopDueToVoiceStealing(FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352444)

Комментарий исходника

```
Stops sound, applying concurrency rules for how to stop.
```

<a id="sym-1309643"></a>

## FSoundConcurrencyManager::UpdateVolumeScaleGenerations

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 400 · prototype

```
void FSoundConcurrencyManager::UpdateVolumeScaleGenerations()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352445)

Комментарий исходника

```
Updates generations for concurrency groups set to scale active sound volumes by distance or priority
```

<a id="sym-1309644"></a>

## FSoundConcurrencyManager::UpdateSoundsToCull

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 403 · prototype

```
void FSoundConcurrencyManager::UpdateSoundsToCull()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352446)

Комментарий исходника

```
Culls any active sounds due to max concurrency sound resolution rule constraints being met
```

<a id="sym-1309645"></a>

## FSoundConcurrencyManager::CanPlaySound

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 409 · prototype

```
FConcurrencyGroup * FSoundConcurrencyManager::CanPlaySound(const FActiveSound & NewActiveSound,const FConcurrencyGroupID GroupID,TArray<FActiveSound * > & OutSoundsToEvict,bool bIsRetriggering)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352437)

Комментарий исходника

```
Evaluates whether or not the sound can play given the concurrency group's rules. Appends permissible
sounds to evict in order for sound to play (if required) and returns the desired concurrency group.
```

<a id="sym-1309646"></a>

## FSoundConcurrencyManager::CreateNewConcurrencyGroup

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 412 · prototype

```
FConcurrencyGroup & FSoundConcurrencyManager::CreateNewConcurrencyGroup(const FConcurrencyHandle & ConcurrencyHandle)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352436)

Комментарий исходника

```
Creates a new concurrency group and returns pointer to said group
```

<a id="sym-1309647"></a>

## FSoundConcurrencyManager::CreateNewGroupsFromHandles

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 415 · prototype

```
void FSoundConcurrencyManager::CreateNewGroupsFromHandles(const FActiveSound & NewActiveSound,const TArray<FConcurrencyHandle> & ConcurrencyHandles,TArray<FConcurrencyGroup * > & OutGroupsToApply)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352434)

Комментарий исходника

```
Creates new concurrency groups from handle array
```

<a id="sym-1309648"></a>

## FSoundConcurrencyManager::CreateAndEvictActiveSounds

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 422 · prototype

```
FActiveSound * FSoundConcurrencyManager::CreateAndEvictActiveSounds(const FActiveSound & NewActiveSound,const TArray<FConcurrencyGroup * > & GroupsToApply,const TArray<FActiveSound * > & SoundsToEvict)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352442)

Комментарий исходника

```
Creates an active sound to play, assigning it to the provided concurrency groups, and evicting required sounds
```

<a id="sym-1309649"></a>

## FSoundConcurrencyManager::GetEvictableSound

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 425 · prototype

```
FActiveSound * FSoundConcurrencyManager::GetEvictableSound(const FActiveSound & NewActiveSound,const FConcurrencyGroup & ConcurrencyGroup,bool bIsRetriggering)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352438)

Комментарий исходника

```
Finds an active sound able to be evicted based on the provided concurrency settings.
```

<a id="sym-1309650"></a>

## FSoundConcurrencyManager::GetEvictableSoundStopFarthest

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 428 · prototype

```
FActiveSound * FSoundConcurrencyManager::GetEvictableSoundStopFarthest(const FActiveSound & NewActiveSound,const FConcurrencyGroup & ConcurrencyGroup,bool bIsRetriggering) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352440)

Комментарий исходника

```
Helper functions for finding evictable sounds for the given concurrency rule
```

<a id="sym-1309651"></a>

## FSoundConcurrencyManager::GetEvictableSoundStopOldest

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 429 · prototype

```
FActiveSound * FSoundConcurrencyManager::GetEvictableSoundStopOldest(const FActiveSound & NewActiveSound,const FConcurrencyGroup & ConcurrencyGroup,bool bIsRetriggering) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352439)

<a id="sym-1309652"></a>

## FSoundConcurrencyManager::EvaluateConcurrency

Source/Runtime/Engine/Classes/Sound/SoundConcurrency.h, строка 432 · prototype

```
FActiveSound * FSoundConcurrencyManager::EvaluateConcurrency(const FActiveSound & NewActiveSound,TArray<FConcurrencyHandle> & ConcurrencyHandles,bool bIsRetriggering)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352441)

Комментарий исходника

```
Handles concurrency evaluation that happens per USoundConcurrencyObject
```

<a id="sym-1309653"></a>

## FSoundNodeEditorData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 34 · prototype

```
FSoundNodeEditorData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309654"></a>

## FSoundNodeEditorData::FSoundNodeEditorData

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 41 · function

```
FSoundNodeEditorData::FSoundNodeEditorData()
```

AST · строки 41–45

```
42 Инициализирует — : NodePosX(0) , NodePosY(0)
44 Пустое тело функции.
```

<a id="sym-1309655"></a>

## operator <<

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 48 · function

```
FArchive & operator <<(FArchive & Ar,FSoundNodeEditorData & MySoundNodeEditorData)
```

Границы Ctags · строки 48–51

```
50 Возвращает Ar << MySoundNodeEditorData.NodePosX << MySoundNodeEditorData.NodePosY
```

<a id="sym-1309656"></a>

## ISoundCueAudioEditor::~ISoundCueAudioEditor

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 61 · prototype

```
ISoundCueAudioEditor::~ISoundCueAudioEditor()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309657"></a>

## ISoundCueAudioEditor::CreateNewSoundCueGraph

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 64 · prototype

```
UEdGraph * ISoundCueAudioEditor::CreateNewSoundCueGraph(USoundCue * InSoundCue)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309658"></a>

## ISoundCueAudioEditor::SetupSoundNode

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 67 · prototype

```
void ISoundCueAudioEditor::SetupSoundNode(UEdGraph * SoundCueGraph,USoundNode * SoundNode,bool bSelectNewNode)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309659"></a>

## ISoundCueAudioEditor::LinkGraphNodesFromSoundNodes

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 70 · prototype

```
void ISoundCueAudioEditor::LinkGraphNodesFromSoundNodes(USoundCue * SoundCue)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309660"></a>

## ISoundCueAudioEditor::CompileSoundNodesFromGraphNodes

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 73 · prototype

```
void ISoundCueAudioEditor::CompileSoundNodesFromGraphNodes(USoundCue * SoundCue)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309661"></a>

## ISoundCueAudioEditor::RemoveNullNodes

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 76 · prototype

```
void ISoundCueAudioEditor::RemoveNullNodes(USoundCue * SoundCue)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309662"></a>

## ISoundCueAudioEditor::CreateInputPin

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 79 · prototype

```
void ISoundCueAudioEditor::CreateInputPin(UEdGraphNode * SoundCueNode)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309663"></a>

## ISoundCueAudioEditor::RenameNodePins

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 82 · prototype

```
void ISoundCueAudioEditor::RenameNodePins(USoundNode * SoundNode)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309664"></a>

## USoundCue::GetDesc

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 157 · prototype

```
FString USoundCue::GetDesc()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352475)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1309665"></a>

## USoundCue::PostInitProperties

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 159 · prototype

```
void USoundCue::PostInitProperties()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352448)

<a id="sym-1309666"></a>

## USoundCue::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 160 · prototype

```
void USoundCue::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352466)

<a id="sym-1309667"></a>

## USoundCue::AddReferencedObjects

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 161 · prototype

```
void USoundCue::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352449)

<a id="sym-1309668"></a>

## USoundCue::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 163 · prototype

```
void USoundCue::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352456)

<a id="sym-1309669"></a>

## USoundCue::Serialize

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 164 · prototype

```
void USoundCue::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352455)

<a id="sym-1309670"></a>

## USoundCue::CanBeClusterRoot

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 165 · prototype

```
bool USoundCue::CanBeClusterRoot() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352457)

<a id="sym-1309671"></a>

## USoundCue::CanBeInCluster

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 166 · prototype

```
bool USoundCue::CanBeInCluster() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352458)

<a id="sym-1309672"></a>

## USoundCue::BeginDestroy

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 167 · prototype

```
void USoundCue::BeginDestroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352474)

<a id="sym-1309673"></a>

## USoundCue::IsPlayable

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 171 · prototype

```
bool USoundCue::IsPlayable() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352480)

Комментарий исходника

```
~ Begin USoundBase Interface.
```

<a id="sym-1309674"></a>

## USoundCue::IsPlayWhenSilent

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 172 · prototype

```
bool USoundCue::IsPlayWhenSilent() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352481)

<a id="sym-1309675"></a>

## USoundCue::ShouldApplyInteriorVolumes

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 173 · prototype

```
bool USoundCue::ShouldApplyInteriorVolumes()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352479)

<a id="sym-1309676"></a>

## USoundCue::Parse

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 174 · prototype

```
void USoundCue::Parse(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352482)

<a id="sym-1309677"></a>

## USoundCue::GetVolumeMultiplier

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 175 · prototype

```
float USoundCue::GetVolumeMultiplier()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352484)

<a id="sym-1309678"></a>

## USoundCue::GetPitchMultiplier

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 176 · prototype

```
float USoundCue::GetPitchMultiplier()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352485)

<a id="sym-1309679"></a>

## USoundCue::GetMaxDistance

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 177 · prototype

```
float USoundCue::GetMaxDistance() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352477)

<a id="sym-1309680"></a>

## USoundCue::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 178 · prototype

```
float USoundCue::GetDuration() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352478)

<a id="sym-1309681"></a>

## USoundCue::GetAttenuationSettingsToApply

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 179 · prototype

```
const FSoundAttenuationSettings * USoundCue::GetAttenuationSettingsToApply() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352486)

<a id="sym-1309682"></a>

## USoundCue::GetSubtitlePriority

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 180 · prototype

```
float USoundCue::GetSubtitlePriority() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352488)

<a id="sym-1309683"></a>

## USoundCue::GetSoundWavesWithCookedAnalysisData

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 181 · prototype

```
bool USoundCue::GetSoundWavesWithCookedAnalysisData(TArray<USoundWave * > & OutSoundWaves)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352489)

<a id="sym-1309684"></a>

## USoundCue::HasCookedFFTData

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 182 · prototype

```
bool USoundCue::HasCookedFFTData() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352490)

<a id="sym-1309685"></a>

## USoundCue::HasCookedAmplitudeEnvelopeData

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 183 · prototype

```
bool USoundCue::HasCookedAmplitudeEnvelopeData() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352491)

<a id="sym-1309686"></a>

## USoundCue::CreateParameterTransmitter

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 184 · prototype

```
TSharedPtr<Audio::IParameterTransmitter> USoundCue::CreateParameterTransmitter(Audio::FParameterTransmitterInitParams && InParams) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352492)

<a id="sym-1309687"></a>

## USoundCue::IsAttenuationSettingsEditable

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 185 · function

```
bool USoundCue::IsAttenuationSettingsEditable() const
```

Возвращает результат применения оператора ! к bOverrideAttenuation.

AST · строки 185–185

```
185 Возвращает !bOverrideAttenuation
```

<a id="sym-1309688"></a>

## USoundCue::ConstructSoundNode

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 190 · function

```
T * USoundCue::ConstructSoundNode(TSubclassOf<USoundNode> SoundNodeClass=T::StaticClass (),bool bSelectNewNode=true)
```

AST · строки 190–199

```
193 Объявляет — T* SoundNode = NewObject<T>(this, SoundNodeClass, NAME_None, RF_Transactional);
194 Ветка препроцессора — #if WITH_EDITOR
195   Вызывает AllNodes.Add(SoundNode)
196   Вызывает SetupSoundNode(SoundNode, bSelectNewNode)
198 Возвращает SoundNode
```

<a id="sym-1309689"></a>

## USoundCue::GetResourceSizeForFormat

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 206 · prototype

```
int32 USoundCue::GetResourceSizeForFormat(FName Format)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352476)

Комментарий исходника

```
@param		Format		Format to check

@return		Sum of the size of waves referenced by this cue for the given platform.
```

<a id="sym-1309690"></a>

## USoundCue::RecursiveFindAllNodes

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 211 · prototype

```
void USoundCue::RecursiveFindAllNodes(USoundNode * Node,TArray<USoundNode * > & OutNodes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352469)

Комментарий исходника

```
Recursively finds all Nodes in the Tree
```

<a id="sym-1309691"></a>

## USoundCue::RecursiveFindNode

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 217 · function

```
void USoundCue::RecursiveFindNode(USoundNode * Node,TArray<T * > & OutNodes)
```

AST · строки 217–234

```
219 Если (Node)
222   Если (T* FoundNode = Cast<T>(Node))
224     Вызывает OutNodes.AddUnique(FoundNode)
228   Объявляет — const int32 MaxChildNodes = Node->GetMaxChildNodes();
229   Цикл — for (int32 ChildIndex = 0; ChildIndex < Node->ChildNodes.Num() && ChildIndex < MaxChildNodes; ++ChildIndex)
231     Вызывает RecursiveFindNode<T>(Node->ChildNodes[ChildIndex], OutNodes)
```

<a id="sym-1309692"></a>

## USoundCue::RecursiveFindNode

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 237 · function

```
void USoundCue::RecursiveFindNode(const USoundNode * Node,TArray<const T * > & OutNodes) const
```

AST · строки 237–254

```
239 Если (Node)
242   Если (const T* FoundNode = Cast<T>(Node))
244     Вызывает OutNodes.AddUnique(FoundNode)
248   Объявляет — const int32 MaxChildNodes = Node->GetMaxChildNodes();
249   Цикл — for (int32 ChildIndex = 0; ChildIndex < Node->ChildNodes.Num() && ChildIndex < MaxChildNodes; ++ChildIndex)
251     Вызывает RecursiveFindNode<T>(Node->ChildNodes[ChildIndex], OutNodes)
```

<a id="sym-1309693"></a>

## USoundCue::FindPathToNode

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 257 · prototype

```
bool USoundCue::FindPathToNode(const UPTRINT NodeHashToFind,TArray<USoundNode * > & OutPath) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352471)

Комментарий исходника

```
Find the path through the sound cue to a node identified by its hash
```

<a id="sym-1309694"></a>

## USoundCue::StaticAudioQualityChanged

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 260 · prototype

```
void USoundCue::StaticAudioQualityChanged(int32 NewQualityLevel)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352472)

Комментарий исходника

```
Call when the audio quality has been changed
```

<a id="sym-1309695"></a>

## USoundCue::GetCachedQualityLevel

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 262 · function

```
int32 USoundCue::GetCachedQualityLevel()
```

AST · строки 262–262

```
262 Возвращает CachedQualityLevel
```

<a id="sym-1309696"></a>

## USoundCue::GetCookedQualityIndex

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 265 · function

```
int32 USoundCue::GetCookedQualityIndex() const
```

AST · строки 265–265

```
265 Возвращает CookedQualityIndex
```

<a id="sym-1309697"></a>

## USoundCue::CacheAggregateValues

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 268 · prototype

```
void USoundCue::CacheAggregateValues()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352450)

Комментарий исходника

```
Call to cache any values which need to be computed from the sound cue graph. e.g. MaxDistance, Duration, etc.
```

<a id="sym-1309698"></a>

## USoundCue::PrimeSoundCue

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 271 · prototype

```
void USoundCue::PrimeSoundCue()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352451)

Комментарий исходника

```
Call this when stream caching is enabled to prime all SoundWave assets referenced by this Sound Cue.
```

<a id="sym-1309699"></a>

## USoundCue::RetainSoundCue

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 274 · prototype

```
void USoundCue::RetainSoundCue()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352452)

Комментарий исходника

```
Call this when stream caching is enabled to retain all soundwave assets referenced by this sound cue.
```

<a id="sym-1309700"></a>

## USoundCue::ReleaseRetainedAudio

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 275 · prototype

```
void USoundCue::ReleaseRetainedAudio()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352453)

<a id="sym-1309701"></a>

## USoundCue::CacheLoadingBehavior

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 278 · prototype

```
void USoundCue::CacheLoadingBehavior(ESoundWaveLoadingBehavior InBehavior)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352454)

Комментарий исходника

```
Call this when stream caching is enabled to update sound waves of loading behavior they are inheriting via SoundCue
```

<a id="sym-1309702"></a>

## USoundCue::RecursiveFindPathToNode

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 281 · prototype

```
bool USoundCue::RecursiveFindPathToNode(USoundNode * CurrentNode,const UPTRINT CurrentHash,const UPTRINT NodeHashToFind,TArray<USoundNode * > & OutPath) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352470)

<a id="sym-1309703"></a>

## USoundCue::ComputeMaxDistance

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 282 · prototype

```
float USoundCue::ComputeMaxDistance() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352464)

<a id="sym-1309704"></a>

## USoundCue::AudioQualityChanged

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 285 · prototype

```
void USoundCue::AudioQualityChanged()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352473)

<a id="sym-1309705"></a>

## USoundCue::OnPostEngineInit

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 286 · prototype

```
void USoundCue::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352459)

<a id="sym-1309706"></a>

## USoundCue::EvaluateNodes

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 287 · prototype

```
void USoundCue::EvaluateNodes(bool bAddToRoot)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352460)

<a id="sym-1309707"></a>

## USoundCue::CacheQualityLevel

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 295 · prototype

```
void USoundCue::CacheQualityLevel()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352463)

Комментарий исходника

```
This is used to cache the quality level if it has not been cached yet.
```

<a id="sym-1309708"></a>

## USoundCue::RecursiveFindAttenuation

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 297 · prototype

```
void USoundCue::RecursiveFindAttenuation(USoundNode * Node,TArray<USoundNodeAttenuation * > & OutNodes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352467)

<a id="sym-1309709"></a>

## USoundCue::RecursiveFindAttenuation

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 298 · prototype

```
void USoundCue::RecursiveFindAttenuation(const USoundNode * Node,TArray<const USoundNodeAttenuation * > & OutNodes) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352468)

<a id="sym-1309710"></a>

## USoundCue::EvaluateMaxAttenuation

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 308 · prototype

```
float USoundCue::EvaluateMaxAttenuation(const FTransform & Origin,FVector Location,float DistanceScale=1.f) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352487)

Комментарий исходника

```
For SoundCues, use this instead of GetAttenuationSettingsToApply() -> Evaluate

In cases where a SoundCue has multiple Attenuation nodes within it, 
this function evaluates them all and returns the maximum value

@return float representing the max evaluated attenuation curve value based on distance from Origin to Location (will be 1.0 if no attenuation is set)
```

<a id="sym-1309711"></a>

## USoundCue::CreateGraph

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 312 · prototype

```
void USoundCue::CreateGraph()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352494)

Комментарий исходника

```
Create the basic sound graph
```

<a id="sym-1309712"></a>

## USoundCue::ClearGraph

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 315 · prototype

```
void USoundCue::ClearGraph()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352495)

Комментарий исходника

```
Clears all nodes from the graph (for old editor's buffer soundcue)
```

<a id="sym-1309713"></a>

## USoundCue::SetupSoundNode

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 318 · prototype

```
void USoundCue::SetupSoundNode(USoundNode * InSoundNode,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352496)

Комментарий исходника

```
Set up EdGraph parts of a SoundNode
```

<a id="sym-1309714"></a>

## USoundCue::LinkGraphNodesFromSoundNodes

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 321 · prototype

```
void USoundCue::LinkGraphNodesFromSoundNodes()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352497)

Комментарий исходника

```
Use the SoundCue's children to link EdGraph Nodes together
```

<a id="sym-1309715"></a>

## USoundCue::CompileSoundNodesFromGraphNodes

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 324 · prototype

```
void USoundCue::CompileSoundNodesFromGraphNodes()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352498)

Комментарий исходника

```
Use the EdGraph representation to compile the SoundCue
```

<a id="sym-1309716"></a>

## USoundCue::GetGraph

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 327 · prototype

```
UEdGraph * USoundCue::GetGraph()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352493)

Комментарий исходника

```
Get the EdGraph of SoundNodes
```

<a id="sym-1309717"></a>

## USoundCue::ResetGraph

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 330 · prototype

```
void USoundCue::ResetGraph()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352500)

Комментарий исходника

```
Resets all graph data and nodes
```

<a id="sym-1309718"></a>

## USoundCue::SetSoundCueAudioEditor

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 333 · prototype

```
void USoundCue::SetSoundCueAudioEditor(TSharedPtr<ISoundCueAudioEditor> InSoundCueGraphEditor)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352499)

Комментарий исходника

```
Sets the sound cue graph editor implementation.*
```

<a id="sym-1309719"></a>

## USoundCue::GetSoundCueAudioEditor

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 336 · prototype

```
TSharedPtr<ISoundCueAudioEditor> USoundCue::GetSoundCueAudioEditor()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352501)

Комментарий исходника

```
Gets the sound cue graph editor implementation.
```

<a id="sym-1309720"></a>

## USoundCue::RecursivelySetExcludeBranchCulling

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 341 · prototype

```
void USoundCue::RecursivelySetExcludeBranchCulling(USoundNode * CurrentNode)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352465)

Комментарий исходника

```
Recursively sets the branch culling exclusion on random nodes in this sound cue.
```

<a id="sym-1309721"></a>

## FSoundCueParameterTransmitter::FSoundCueParameterTransmitter

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 354 · prototype

```
FSoundCueParameterTransmitter::FSoundCueParameterTransmitter(Audio::FParameterTransmitterInitParams && InParams)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352502)

<a id="sym-1309722"></a>

## FSoundCueParameterTransmitter::~FSoundCueParameterTransmitter

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 356 · prototype

```
FSoundCueParameterTransmitter::~FSoundCueParameterTransmitter()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352503)

<a id="sym-1309723"></a>

## FSoundCueParameterTransmitter::GetReferencedObjects

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 359 · prototype

```
TArray<const TObjectPtr<UObject> * > FSoundCueParameterTransmitter::GetReferencedObjects() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352504)

<a id="sym-1309724"></a>

## FSoundCueParameterTransmitter::AddReferencedObjects

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 361 · prototype

```
void FSoundCueParameterTransmitter::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352505)

<a id="sym-1309725"></a>

## FSoundCueParameterTransmitter::SetParameters

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 363 · prototype

```
bool FSoundCueParameterTransmitter::SetParameters(TArray<FAudioParameter> && InParameters)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352506)

<a id="sym-1309726"></a>

## FSoundCueParameterTransmitter::CreateChildTransmitter

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 365 · prototype

```
void FSoundCueParameterTransmitter::CreateChildTransmitter(UPTRINT InWaveInstanceHash,USoundBase & InSound,Audio::FParameterTransmitterInitParams InTransmitterInitParams)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352508)

<a id="sym-1309727"></a>

## FSoundCueParameterTransmitter::RemoveChildTransmitter

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 367 · prototype

```
void FSoundCueParameterTransmitter::RemoveChildTransmitter(UPTRINT InWaveInstanceHash)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352509)

<a id="sym-1309728"></a>

## FSoundCueParameterTransmitter::ReleaseAccumulatedParameterUpdates

Source/Runtime/Engine/Classes/Sound/SoundCue.h, строка 372 · prototype

```
TArray<FAudioParameter> FSoundCueParameterTransmitter::ReleaseAccumulatedParameterUpdates()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352510)

Комментарий исходника

```
The SoundCueParameter keeps a running track of parameter changes from SetParameters(...). 
When this method is called, the accumulated parameters are returned and the internal
tracking of accumulated parameters is reset.
```

<a id="sym-1309729"></a>

## FSoundEffectBase::~FSoundEffectBase

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 74 · prototype

```
FSoundEffectBase::~FSoundEffectBase()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309730"></a>

## FSoundEffectBase::OnPresetChanged

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 77 · function

```
void FSoundEffectBase::OnPresetChanged()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1309731"></a>

## FSoundEffectBase::IsActive

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 80 · prototype

```
bool FSoundEffectBase::IsActive() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352512)

Комментарий исходника

```
Returns if the submix is active or bypassing audio.
```

<a id="sym-1309732"></a>

## FSoundEffectBase::SetEnabled

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 83 · prototype

```
void FSoundEffectBase::SetEnabled(const bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352513)

Комментарий исходника

```
Enables the submix effect.
```

<a id="sym-1309733"></a>

## FSoundEffectBase::Update

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 86 · prototype

```
bool FSoundEffectBase::Update()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352517)

Комментарий исходника

```
Updates preset on audio render thread. Returns true if update processed a preset update, false if not.
```

<a id="sym-1309734"></a>

## FSoundEffectBase::GetPreset

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 88 · prototype

```
USoundEffectPreset * FSoundEffectBase::GetPreset()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352514)

<a id="sym-1309735"></a>

## FSoundEffectBase::GetPresetPtr

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 89 · prototype

```
TWeakObjectPtr<USoundEffectPreset> & FSoundEffectBase::GetPresetPtr()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352515)

<a id="sym-1309736"></a>

## FSoundEffectBase::IsPreset

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 92 · prototype

```
bool FSoundEffectBase::IsPreset(USoundEffectPreset * InPreset) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352518)

Комментарий исходника

```
Queries if the given preset object is the uobject preset for this preset instance, i.e. the preset which spawned this effect instance.
```

<a id="sym-1309737"></a>

## FSoundEffectBase::EffectCommand

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 95 · prototype

```
void FSoundEffectBase::EffectCommand(TUniqueFunction<void ()> Command)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352519)

Комментарий исходника

```
Enqueues a lambda command on a thread safe queue which is pumped from the audio render thread.
```

<a id="sym-1309738"></a>

## FSoundEffectBase::GetParentPresetId

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 98 · function

```
uint32 FSoundEffectBase::GetParentPresetId() const
```

AST · строки 98–98

```
98 Возвращает ParentPresetUniqueId
```

<a id="sym-1309739"></a>

## FSoundEffectBase::FSoundEffectBase

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 101 · prototype

```
FSoundEffectBase::FSoundEffectBase()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352511)

<a id="sym-1309740"></a>

## FSoundEffectBase::PumpPendingMessages

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 104 · prototype

```
void FSoundEffectBase::PumpPendingMessages()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352520)

Комментарий исходника

```
Pumps messages awaiting execution on the audio render thread
```

<a id="sym-1309741"></a>

## FSoundEffectBase::ClearPreset

Source/Runtime/Engine/Classes/Sound/SoundEffectBase.h, строка 121 · prototype

```
void FSoundEffectBase::ClearPreset()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352516)

Комментарий исходника

```
Removes the instance from the preset.
```

<a id="sym-1309742"></a>

## USoundEffectPreset::USoundEffectPreset

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 28 · prototype

```
USoundEffectPreset::USoundEffectPreset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352521)

<a id="sym-1309743"></a>

## USoundEffectPreset::~USoundEffectPreset

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 29 · prototype

```
USoundEffectPreset::~USoundEffectPreset()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309744"></a>

## USoundEffectPreset::CanFilter

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 32 · function

```
bool USoundEffectPreset::CanFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1309745"></a>

## USoundEffectPreset::GetAssetActionName

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 33 · prototype

```
FText USoundEffectPreset::GetAssetActionName() const
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1309746"></a>

## USoundEffectPreset::GetSupportedClass

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 34 · prototype

```
UClass * USoundEffectPreset::GetSupportedClass() const
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1309747"></a>

## USoundEffectPreset::CreateNewPreset

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 35 · prototype

```
USoundEffectPreset * USoundEffectPreset::CreateNewPreset(UObject * InParent,FName Name,EObjectFlags Flags) const
```

Явное объявление · строки 35–35

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1309748"></a>

## USoundEffectPreset::CreateNewEffect

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 36 · prototype

```
FSoundEffectBase * USoundEffectPreset::CreateNewEffect() const
```

Явное объявление · строки 36–36

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1309749"></a>

## USoundEffectPreset::HasAssetActions

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 37 · function

```
bool USoundEffectPreset::HasAssetActions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1309750"></a>

## USoundEffectPreset::Init

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 38 · prototype

```
void USoundEffectPreset::Init()
```

Явное объявление · строки 38–38

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1309751"></a>

## USoundEffectPreset::OnInit

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 39 · function

```
void USoundEffectPreset::OnInit()
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1309752"></a>

## USoundEffectPreset::GetPresetColor

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 40 · function

```
FColor USoundEffectPreset::GetPresetColor() const
```

Возвращает результат FColor с аргументами 200, 100, 100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FColor(200, 100, 100)
```

<a id="sym-1309753"></a>

## USoundEffectPreset::Update

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 42 · prototype

```
void USoundEffectPreset::Update()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352522)

<a id="sym-1309754"></a>

## USoundEffectPreset::AddEffectInstance

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 43 · prototype

```
void USoundEffectPreset::AddEffectInstance(TSoundEffectPtr & InEffectPtr)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352523)

<a id="sym-1309755"></a>

## USoundEffectPreset::RemoveEffectInstance

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 44 · prototype

```
void USoundEffectPreset::RemoveEffectInstance(TSoundEffectPtr & InEffectPtr)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352528)

<a id="sym-1309756"></a>

## USoundEffectPreset::AddReferencedEffects

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 46 · prototype

```
void USoundEffectPreset::AddReferencedEffects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352524)

<a id="sym-1309757"></a>

## USoundEffectPreset::BeginDestroy

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 48 · prototype

```
void USoundEffectPreset::BeginDestroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352526)

<a id="sym-1309758"></a>

## USoundEffectPreset::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 52 · prototype

```
void USoundEffectPreset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352529)

<a id="sym-1309759"></a>

## USoundEffectPreset::IterateEffects

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 64 · function

```
void USoundEffectPreset::IterateEffects(TFunction<void (T &)> InForEachEffect)
```

AST · строки 64–75

```
66 Объявляет — FScopeLock ScopeLock(&InstancesMutationCriticalSection);
67 Перебор — for (TSoundEffectWeakPtr& Instance : Instances)
69   Объявляет — TSoundEffectPtr EffectStrongPtr = Instance.Pin();
70   Если (EffectStrongPtr.IsValid())
72     Вызывает InForEachEffect(*static_cast<T*>(EffectStrongPtr.Get()))
```

<a id="sym-1309760"></a>

## USoundEffectPreset::EffectCommand

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 79 · function

```
void USoundEffectPreset::EffectCommand(TFunction<void (T &)> InForEachEffect)
```

AST · строки 79–89

```
81 Вызывает IterateEffects<T>([InForEachEffect](T& OutInstance) { T* InstancePtr = &OutInstance; OutInstance.EffectCommand([InstancePtr, InForEachEffect]() { InForEachEffect(*InstancePtr); }); })
```

<a id="sym-1309761"></a>

## USoundEffectPreset::EffectCommand::__anon84313c110102

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 82 · function

```
USoundEffectPreset::EffectCommand::__anon84313c110102(T& OutInstance)
```

Лямбда AST · строки 82–88

```
81 Захват лямбды — [InForEachEffect]
83 Объявляет — T* InstancePtr = &OutInstance;
84 Вызывает OutInstance.EffectCommand([InstancePtr, InForEachEffect]() { InForEachEffect(*InstancePtr); })
```

<a id="sym-1309762"></a>

## USoundEffectPreset::EffectCommand::__anon84313c110102::__anon84313c110202

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 85 · function

```
USoundEffectPreset::EffectCommand::__anon84313c110102::__anon84313c110202()
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [InstancePtr, InForEachEffect]
86 Вызывает InForEachEffect(*InstancePtr)
```

<a id="sym-1309763"></a>

## USoundEffectPreset::CreateInstance

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 94 · function

```
TSharedPtr<TSoundEffectType,ESPMode::ThreadSafe> USoundEffectPreset::CreateInstance(USoundEffectPreset & InOutPreset)
```

AST · строки 94–106

```
96 Объявляет — TSoundEffectType* NewEffect = static_cast<TSoundEffectType*>(InOutPreset.CreateNewEffect());
97 Записывает в NewEffect->Preset значение &InOutPreset
98 Записывает в NewEffect->ParentPresetUniqueId значение InOutPreset.GetUniqueID()
100 Объявляет — TSharedPtr<TSoundEffectType, ESPMode::ThreadSafe> NewEffectPtr(NewEffect);
102 Объявляет — TSoundEffectPtr SoundEffectPtr = StaticCastSharedPtr<FSoundEffectBase, TSoundEffectType, ESPMode::ThreadSafe>(NewEffectPtr);
103 Вызывает InOutPreset.AddEffectInstance(SoundEffectPtr)
105 Возвращает NewEffectPtr
```

<a id="sym-1309764"></a>

## USoundEffectPreset::CreateInstance

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 110 · function

```
TSharedPtr<TSoundEffectType,ESPMode::ThreadSafe> USoundEffectPreset::CreateInstance(const TInitData & InInitData,USoundEffectPreset & InOutPreset)
```

AST · строки 110–124

```
112 Объявляет — TSoundEffectType* NewEffect = static_cast<TSoundEffectType*>(InOutPreset.CreateNewEffect());
113 Записывает в NewEffect->Preset значение &InOutPreset
114 Записывает в NewEffect->ParentPresetUniqueId значение InInitData.ParentPresetUniqueId
116 Вызывает NewEffect->Setup(InInitData)
118 Объявляет — TSharedPtr<TSoundEffectType, ESPMode::ThreadSafe> NewEffectPtr(NewEffect);
120 Объявляет — TSoundEffectPtr SoundEffectPtr = StaticCastSharedPtr<FSoundEffectBase, TSoundEffectType, ESPMode::ThreadSafe>(NewEffectPtr);
121 Вызывает InOutPreset.AddEffectInstance(SoundEffectPtr)
123 Возвращает NewEffectPtr
```

<a id="sym-1309765"></a>

## USoundEffectPreset::UnregisterInstance

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 126 · prototype

```
void USoundEffectPreset::UnregisterInstance(TSoundEffectPtr InEffectPtr)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352534)

<a id="sym-1309766"></a>

## USoundEffectPreset::RegisterInstance

Source/Runtime/Engine/Classes/Sound/SoundEffectPreset.h, строка 128 · prototype

```
void USoundEffectPreset::RegisterInstance(USoundEffectPreset & InPreset,TSoundEffectPtr InEffectPtr)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352535)

<a id="sym-1309767"></a>

## USoundEffectSourcePreset::GetMaxSupportedChannels

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 26 · function

```
int32 USoundEffectSourcePreset::GetMaxSupportedChannels() const
```

AST · строки 26–26

```
26 Возвращает DefaultSupportedChannels
```

<a id="sym-1309768"></a>

## FSourceEffectChainEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 32 · prototype

```
FSourceEffectChainEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309769"></a>

## FSourceEffectChainEntry::FSourceEffectChainEntry

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 40 · function

```
FSourceEffectChainEntry::FSourceEffectChainEntry()
```

AST · строки 40–43

```
41 Инициализирует — : Preset(nullptr) , bBypass(false)
43 Пустое тело функции.
```

<a id="sym-1309770"></a>

## USoundEffectSourcePresetChain::AddReferencedEffects

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 62 · prototype

```
void USoundEffectSourcePresetChain::AddReferencedEffects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352531)

<a id="sym-1309771"></a>

## USoundEffectSourcePresetChain::GetSupportedChannelCount

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 65 · prototype

```
int32 USoundEffectSourcePresetChain::GetSupportedChannelCount() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352532)

Комментарий исходника

```
Get the number of channels this chain supports, which is the lowest channel count of all effects in the chain
```

<a id="sym-1309772"></a>

## USoundEffectSourcePresetChain::SupportsChannelCount

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 67 · prototype

```
bool USoundEffectSourcePresetChain::SupportsChannelCount(const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352533)

<a id="sym-1309773"></a>

## USoundEffectSourcePresetChain::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 72 · prototype

```
void USoundEffectSourcePresetChain::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352530)

<a id="sym-1309774"></a>

## FSoundEffectSourceInputData::FSoundEffectSourceInputData

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 107 · function

```
FSoundEffectSourceInputData::FSoundEffectSourceInputData()
```

AST · строки 107–115

```
108 Инициализирует — : CurrentVolume(0.0f) , CurrentPitch(0.0f) , AudioClock(0.0) , SpatParams(FSpatializationParams()) , InputSourceEffectBufferPtr(nullptr) , NumSamples(0)
114 Пустое тело функции.
```

<a id="sym-1309775"></a>

## FSoundEffectSource::~FSoundEffectSource

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 121 · prototype

```
FSoundEffectSource::~FSoundEffectSource()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309776"></a>

## FSoundEffectSource::Setup

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 124 · function

```
void FSoundEffectSource::Setup(const FSoundEffectSourceInitData & InInitData)
```

AST · строки 124–136

```
127 Записывает в InitData_Internal значение InInitData
130 Если (ParentPresetUniqueId != INDEX_NONE)
132   Записывает в InitData_Internal.ParentPresetUniqueId значение ParentPresetUniqueId
135 Вызывает Init(InitData_Internal)
```

<a id="sym-1309777"></a>

## FSoundEffectSource::GetInitializedData

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 139 · function

```
const FSoundEffectSourceInitData & FSoundEffectSource::GetInitializedData() const
```

Границы Ctags · строки 139–143

```
142 Возвращает InitData_Internal
```

<a id="sym-1309778"></a>

## FSoundEffectSource::ProcessAudio

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 146 · prototype

```
void FSoundEffectSource::ProcessAudio(const FSoundEffectSourceInputData & InData,float * OutAudioBufferData)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309779"></a>

## FSoundEffectSource::Init

Source/Runtime/Engine/Classes/Sound/SoundEffectSource.h, строка 152 · prototype

```
void FSoundEffectSource::Init(const FSoundEffectSourceInitData & InInitData)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309780"></a>

## USoundEffectSubmixPreset::GetPresetColor

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 29 · function

```
FColor USoundEffectSubmixPreset::GetPresetColor() const
```

Возвращает результат FColor с аргументами 162, 84, 101. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FColor(162, 84, 101)
```

<a id="sym-1309781"></a>

## FSoundEffectSubmixInputData::FSoundEffectSubmixInputData

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 66 · function

```
FSoundEffectSubmixInputData::FSoundEffectSubmixInputData()
```

AST · строки 66–73

```
67 Инициализирует — : PresetData(nullptr) , NumFrames(0) , NumChannels(0) , NumDeviceChannels(0) , ListenerTransforms(nullptr) , AudioBuffer(nullptr)
73 Пустое тело функции.
```

<a id="sym-1309782"></a>

## FSoundEffectSubmix::~FSoundEffectSubmix

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 88 · prototype

```
FSoundEffectSubmix::~FSoundEffectSubmix()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309783"></a>

## FSoundEffectSubmix::SetParameters

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 91 · function

```
bool FSoundEffectSubmix::SetParameters(const FAudioEffectParameters & InParameters)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–94

```
93 Возвращает false
```

<a id="sym-1309784"></a>

## FSoundEffectSubmix::SupportsDefaultReverb

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 97 · function

```
bool FSoundEffectSubmix::SupportsDefaultReverb() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–100

```
99 Возвращает false
```

<a id="sym-1309785"></a>

## FSoundEffectSubmix::SupportsDefaultEQ

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 103 · function

```
bool FSoundEffectSubmix::SupportsDefaultEQ() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–106

```
105 Возвращает false
```

<a id="sym-1309786"></a>

## FSoundEffectSubmix::Tick

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 109 · function

```
void FSoundEffectSubmix::Tick()
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-1309787"></a>

## FSoundEffectSubmix::GetDesiredInputChannelCountOverride

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 114 · function

```
uint32 FSoundEffectSubmix::GetDesiredInputChannelCountOverride() const
```

AST · строки 114–117

```
116 Возвращает INDEX_NONE
```

<a id="sym-1309788"></a>

## FSoundEffectSubmix::OnProcessAudio

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 120 · function

```
void FSoundEffectSubmix::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 120–122

```
121 Пустое тело функции.
```

<a id="sym-1309789"></a>

## FSoundEffectSubmix::GetDryLevel

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 125 · function

```
float FSoundEffectSubmix::GetDryLevel() const
```

AST · строки 125–125

```
125 Возвращает 0.0f
```

<a id="sym-1309790"></a>

## FSoundEffectSubmix::ProcessAudio

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 130 · prototype

```
bool FSoundEffectSubmix::ProcessAudio(FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352537)

Комментарий исходника

```
Processes audio in the submix effect.

If the audio cannot be processed, this function will return false and OutData will not be altered.
```

<a id="sym-1309791"></a>

## FSoundEffectSubmix::Setup

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 135 · function

```
void FSoundEffectSubmix::Setup(const FSoundEffectSubmixInitData & InInitData)
```

AST · строки 135–139

```
137 Записывает в InitData_Internal значение InInitData
138 Вызывает Init(InInitData)
```

<a id="sym-1309792"></a>

## FSoundEffectSubmix::GetInitData

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 142 · function

```
const FSoundEffectSubmixInitData & FSoundEffectSubmix::GetInitData() const
```

Границы Ctags · строки 142–145

```
144 Возвращает InitData_Internal
```

<a id="sym-1309793"></a>

## FSoundEffectSubmix::FSoundEffectSubmix

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 148 · function

```
FSoundEffectSubmix::FSoundEffectSubmix()
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-1309794"></a>

## FSoundEffectSubmix::Init

Source/Runtime/Engine/Classes/Sound/SoundEffectSubmix.h, строка 154 · function

```
void FSoundEffectSubmix::Init(const FSoundEffectSubmixInitData & InInitData)
```

AST · строки 154–156

```
155 Пустое тело функции.
```

<a id="sym-1309795"></a>

## ISoundGenerator::ISoundGenerator

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 35 · prototype

```
ISoundGenerator::ISoundGenerator()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352538)

<a id="sym-1309796"></a>

## ISoundGenerator::~ISoundGenerator

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 36 · prototype

```
ISoundGenerator::~ISoundGenerator()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352539)

<a id="sym-1309797"></a>

## ISoundGenerator::OnGenerateAudio

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 39 · prototype

```
int32 ISoundGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1309798"></a>

## ISoundGenerator::GetDesiredNumSamplesToRenderPerCallback

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 42 · function

```
int32 ISoundGenerator::GetDesiredNumSamplesToRenderPerCallback() const
```

AST · строки 42–42

```
42 Возвращает 1024
```

<a id="sym-1309799"></a>

## ISoundGenerator::OnBeginGenerate

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 45 · function

```
void ISoundGenerator::OnBeginGenerate()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1309800"></a>

## ISoundGenerator::OnEndGenerate

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 48 · function

```
void ISoundGenerator::OnEndGenerate()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1309801"></a>

## ISoundGenerator::IsFinished

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 51 · function

```
bool ISoundGenerator::IsFinished() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1309802"></a>

## ISoundGenerator::GetRelativeRenderCost

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 58 · function

```
float ISoundGenerator::GetRelativeRenderCost() const
```

AST · строки 58–58

```
58 Возвращает 1.f
```

<a id="sym-1309803"></a>

## ISoundGenerator::GetNextBuffer

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 62 · prototype

```
int32 ISoundGenerator::GetNextBuffer(float * OutAudio,int32 NumSamples,bool bRequireNumberSamples=false)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352540)

Комментарий исходника

```
Retrieves the next buffer of audio from the generator, called from the audio mixer.
Returns the number of samples actually written. The remainder are untouched.
```

<a id="sym-1309804"></a>

## ISoundGenerator::GetSynchronizedRenderQueueId

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 65 · function

```
Audio::AudioTaskQueueId ISoundGenerator::GetSynchronizedRenderQueueId() const
```

AST · строки 65–65

```
65 Возвращает 0
```

<a id="sym-1309805"></a>

## ISoundGenerator::GetNumChannels

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 68 · function

```
int32 ISoundGenerator::GetNumChannels() const
```

AST · строки 68–68

```
68 Возвращает 0
```

<a id="sym-1309806"></a>

## ISoundGenerator::SynthCommand

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 74 · prototype

```
void ISoundGenerator::SynthCommand(TFunction<void ()> Command)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352541)

Комментарий исходника

```
Protected method to execute lambda in audio render thread
Used for conveying parameter changes or events to the generator thread.
```

<a id="sym-1309807"></a>

## ISoundGenerator::PumpPendingMessages

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 78 · prototype

```
void ISoundGenerator::PumpPendingMessages()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352542)

<a id="sym-1309808"></a>

## FSoundGeneratorNull::OnGenerateAudio

Source/Runtime/Engine/Classes/Sound/SoundGenerator.h, строка 90 · function

```
int32 FSoundGeneratorNull::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 90–94

```
92 Вызывает FMemory::Memzero(OutAudio, NumSamples * sizeof(float))
93 Возвращает NumSamples
```

<a id="sym-1309809"></a>

## FSoundGroup::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundGroups.h, строка 43 · prototype

```
FSoundGroup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309810"></a>

## FSoundGroup::FSoundGroup

Source/Runtime/Engine/Classes/Sound/SoundGroups.h, строка 64 · function

```
FSoundGroup::FSoundGroup()
```

AST · строки 64–69

```
65 Инициализирует — : SoundGroup(SOUNDGROUP_Default) , bAlwaysDecompressOnLoad(false) , DecompressedDuration(0.f)
68 Пустое тело функции.
```

<a id="sym-1309811"></a>

## USoundGroups::Initialize

Source/Runtime/Engine/Classes/Sound/SoundGroups.h, строка 79 · prototype

```
void USoundGroups::Initialize() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352544)

<a id="sym-1309812"></a>

## USoundGroups::GetSoundGroup

Source/Runtime/Engine/Classes/Sound/SoundGroups.h, строка 81 · prototype

```
const FSoundGroup & USoundGroups::GetSoundGroup(const ESoundGroup SoundGroup) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352545)

<a id="sym-1309813"></a>

## FAudioEffectParameters::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 19 · function

```
FAudioEffectParameters::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 19–24

```
23 Пустое тело функции.
```

<a id="sym-1309814"></a>

## FAudioEffectParameters::~FAudioEffectParameters

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 26 · prototype

```
FAudioEffectParameters::~FAudioEffectParameters()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309815"></a>

## FAudioEffectParameters::Interpolate

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 29 · function

```
bool FAudioEffectParameters::Interpolate(const FAudioEffectParameters & InStart,const FAudioEffectParameters & InEnd)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-1309816"></a>

## FAudioEffectParameters::PrintSettings

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 35 · function

```
void FAudioEffectParameters::PrintSettings() const
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1309817"></a>

## FAudioEQEffect::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 43 · prototype

```
FAudioEQEffect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309818"></a>

## FAudioEQEffect::FAudioEQEffect

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 96 · function

```
FAudioEQEffect::FAudioEQEffect()
```

AST · строки 96–110

```
97 Инициализирует — : RootTime(0.0f) , FrequencyCenter0(600.0f) , Gain0(1.0f) , Bandwidth0(1.0f) , FrequencyCenter1(1000.0f) , Gain1(1.0f) , Bandwidth1(1.0f) , FrequencyCenter2(2000.0f) , Gain2(1.0f) , Bandwidth2(1.0f) , FrequencyCenter3(10000.0f) , Gain3(1.0f) , Bandwidth3(1.0f)
110 Пустое тело функции.
```

<a id="sym-1309819"></a>

## FAudioEQEffect::Interpolate

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 115 · prototype

```
bool FAudioEQEffect::Interpolate(const FAudioEffectParameters & InStart,const FAudioEffectParameters & InEnd)
```

[Разбор связанной реализации](symbols-1318.md#sym-1317871)

Комментарий исходника

```
Interpolates between Start and End EQ effect settings, storing results locally and returning if interpolation is complete
```

<a id="sym-1309820"></a>

## FAudioEQEffect::ClampValues

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 120 · prototype

```
void FAudioEQEffect::ClampValues()
```

Комментарий исходника

```
Clamp all settings in range
```

<a id="sym-1309821"></a>

## FAudioEQEffect::PrintSettings

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 122 · prototype

```
void FAudioEQEffect::PrintSettings() const
```

[Разбор связанной реализации](symbols-1318.md#sym-1317870)

<a id="sym-1309822"></a>

## FSoundClassAdjuster::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 131 · prototype

```
FSoundClassAdjuster::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309823"></a>

## FSoundClassAdjuster::FSoundClassAdjuster

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 157 · function

```
FSoundClassAdjuster::FSoundClassAdjuster()
```

AST · строки 157–165

```
158 Инициализирует — : SoundClassObject(NULL) , VolumeAdjuster(1) , PitchAdjuster(1) , LowPassFilterFrequency(MAX_FILTER_FREQUENCY) , bApplyToChildren(false) , VoiceCenterChannelVolumeAdjuster(1)
164 Пустое тело функции.
```

<a id="sym-1309824"></a>

## USoundMix::CausesPassiveDependencyLoop

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 211 · prototype

```
bool USoundMix::CausesPassiveDependencyLoop(TArray<USoundClass * > & ProblemClasses) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352550)

<a id="sym-1309825"></a>

## USoundMix::GetDesc

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 216 · prototype

```
FString USoundMix::GetDesc(void)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352548)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1309826"></a>

## USoundMix::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 218 · prototype

```
void USoundMix::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352549)

<a id="sym-1309827"></a>

## USoundMix::BeginDestroy

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 220 · prototype

```
void USoundMix::BeginDestroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352547)

<a id="sym-1309828"></a>

## USoundMix::CheckForDependencyLoop

Source/Runtime/Engine/Classes/Sound/SoundMix.h, строка 224 · prototype

```
bool USoundMix::CheckForDependencyLoop(USoundClass * SoundClass,TArray<USoundClass * > & ProblemClasses,bool CheckChildren) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352551)

<a id="sym-1309829"></a>

## FSoundModulationDestinationSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 63 · prototype

```
FSoundModulationDestinationSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309830"></a>

## FSoundModulationDestinationSettings::VersionModulators

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 85 · prototype

```
void FSoundModulationDestinationSettings::VersionModulators()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352554)

Комментарий исходника

```
Versioning utility function to upgrade single modulator field to set of modulators
```

<a id="sym-1309831"></a>

## FSoundModulationDestinationSettings::FSoundModulationDestinationSettings

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 90 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSoundModulationDestinationSettings::FSoundModulationDestinationSettings()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309832"></a>

## FSoundModulationDestinationSettings::~FSoundModulationDestinationSettings

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 91 · prototype

```
FSoundModulationDestinationSettings::~FSoundModulationDestinationSettings()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309833"></a>

## FSoundModulationDestinationSettings::FSoundModulationDestinationSettings

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 92 · prototype

```
FSoundModulationDestinationSettings::FSoundModulationDestinationSettings(const FSoundModulationDestinationSettings &)
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309834"></a>

## FSoundModulationDestinationSettings::FSoundModulationDestinationSettings

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 93 · prototype

```
FSoundModulationDestinationSettings::FSoundModulationDestinationSettings(FSoundModulationDestinationSettings &&)
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309835"></a>

## FSoundModulationDestinationSettings::operator =

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 94 · prototype

```
FSoundModulationDestinationSettings & FSoundModulationDestinationSettings::operator =(const FSoundModulationDestinationSettings &)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1309836"></a>

## FSoundModulationDestinationSettings::operator =

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 95 · prototype

```
FSoundModulationDestinationSettings & FSoundModulationDestinationSettings::operator =(FSoundModulationDestinationSettings &&)
```

Явное объявление · строки 95–95

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1309837"></a>

## FSoundModulationDefaultSettings::FSoundModulationDefaultSettings

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 106 · prototype

```
GENERATED_USTRUCT_BODY () FSoundModulationDefaultSettings::FSoundModulationDefaultSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1309838"></a>

## FSoundModulationDefaultSettings::GetSettingsForDestination

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 124 · prototype

```
FSoundModulationDestinationSettings FSoundModulationDefaultSettings::GetSettingsForDestination(EModulationDestination Destination) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352557)

<a id="sym-1309839"></a>

## FSoundModulationDefaultSettings::VersionModulators

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 127 · prototype

```
void FSoundModulationDefaultSettings::VersionModulators()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352553)

<a id="sym-1309840"></a>

## FSoundModulationDefaultRoutingSettings::FSoundModulationDefaultRoutingSettings

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 137 · prototype

```
GENERATED_USTRUCT_BODY () FSoundModulationDefaultRoutingSettings::FSoundModulationDefaultRoutingSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1309841"></a>

## FSoundModulationDefaultRoutingSettings::GetRoutingForDestination

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 155 · prototype

```
EModulationRouting FSoundModulationDefaultRoutingSettings::GetRoutingForDestination(EModulationDestination Destination) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352558)

<a id="sym-1309842"></a>

## Audio::FModulationDestination::FModulationDestination

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 163 · prototype

```
Audio::FModulationDestination::FModulationDestination()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1309843"></a>

## Audio::FModulationDestination::FModulationDestination

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 165 · prototype

```
Audio::FModulationDestination::FModulationDestination(const FModulationDestination & InModulationDestination)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352559)

<a id="sym-1309844"></a>

## Audio::FModulationDestination::FModulationDestination

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 166 · prototype

```
Audio::FModulationDestination::FModulationDestination(FModulationDestination && InModulationDestination)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352560)

<a id="sym-1309845"></a>

## Audio::FModulationDestination::operator =

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 168 · prototype

```
FModulationDestination & Audio::FModulationDestination::operator =(const FModulationDestination & InModulationDestination)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352561)

<a id="sym-1309846"></a>

## Audio::FModulationDestination::operator =

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 169 · prototype

```
FModulationDestination & Audio::FModulationDestination::operator =(FModulationDestination && InModulationDestination)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352562)

<a id="sym-1309847"></a>

## Audio::FModulationDestination::Init

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 176 · prototype

```
void Audio::FModulationDestination::Init(FDeviceId InDeviceId,bool bInIsBuffered=false,bool bInValueNormalized=false)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352564)

Комментарий исходника

```
Initializes the modulation destination
InDeviceId - DeviceId associated with modulation plugin instance
bInIsBuffered - Whether or not to run destination in "buffered mode," which manages an internal buffer to smooth modulation value between process calls
bInValueNormalized - Whether or not to keep the output value in normalized, unitless [0.0f, 1.0f] space
```

<a id="sym-1309848"></a>

## Audio::FModulationDestination::Init

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 184 · prototype

```
void Audio::FModulationDestination::Init(FDeviceId InDeviceId,FName InParameterName,bool bInIsBuffered=false,bool bInValueNormalized=false)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352565)

Комментарий исходника

```
Initializes the modulation destination
InDeviceId - DeviceId associated with modulation plugin instance
InParameterName - Name of parameter used to mix/convert destination value to/from unit space
bInIsBuffered - Whether or not to run destination in "buffered mode," which manages an internal buffer to smooth modulation value between process calls
bInValueNormalized - Whether or not to keep the output value in normalized, unitless [0.0f, 1.0f] space
```

<a id="sym-1309849"></a>

## Audio::FModulationDestination::IsActive

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 187 · prototype

```
bool Audio::FModulationDestination::IsActive() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352566)

Комментарий исходника

```
returns whether or not destination references an active modulator
```

<a id="sym-1309850"></a>

## Audio::FModulationDestination::ProcessControl

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 192 · prototype

```
bool Audio::FModulationDestination::ProcessControl(float InValueUnitBase,int32 InNumSamples=0)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352568)

Комментарий исходника

```
Updates internal value (or buffer if set to bIsBuffered) to current modulated result using the provided value as the base carrier value to modulate.
Returns true if value was updated.
```

<a id="sym-1309851"></a>

## Audio::FModulationDestination::UpdateModulator

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 196 · prototype

```
void Audio::FModulationDestination::UpdateModulator(const USoundModulatorBase * InModulator)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352569)

<a id="sym-1309852"></a>

## Audio::FModulationDestination::UpdateModulators

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 199 · prototype

```
void Audio::FModulationDestination::UpdateModulators(const TSet<TObjectPtr<USoundModulatorBase>> & InModulators)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352570)

<a id="sym-1309853"></a>

## Audio::FModulationDestination::UpdateModulators

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 202 · prototype

```
void Audio::FModulationDestination::UpdateModulators(const TSet<USoundModulatorBase * > & InModulators)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352571)

<a id="sym-1309854"></a>

## Audio::FModulationDestination::UpdateModulators

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 205 · prototype

```
void Audio::FModulationDestination::UpdateModulators(const TSet<const USoundModulatorBase * > & InModulators)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352572)

<a id="sym-1309855"></a>

## Audio::FModulationDestination::SetModulators

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 208 · prototype

```
void Audio::FModulationDestination::SetModulators(const TSet<TObjectPtr<USoundModulatorBase>> & InModulators)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352573)

Комментарий исходника

```
Updates the set of Modulators on this Destination.
```

<a id="sym-1309856"></a>

## Audio::FModulationDestination::SetModulators

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 209 · prototype

```
void Audio::FModulationDestination::SetModulators(const TSet<USoundModulatorBase * > & InModulators)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352576)

<a id="sym-1309857"></a>

## Audio::FModulationDestination::SetModulators

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 210 · prototype

```
void Audio::FModulationDestination::SetModulators(const TSet<const USoundModulatorBase * > & InModulators)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352579)

<a id="sym-1309858"></a>

## Audio::FModulationDestination::ClearModulators

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 212 · prototype

```
void Audio::FModulationDestination::ClearModulators()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352582)

<a id="sym-1309859"></a>

## Audio::FModulationDestination::UpdateModulatorsInternal

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 215 · prototype

```
void Audio::FModulationDestination::UpdateModulatorsInternal(TArray<TUniquePtr<Audio::IModulatorSettings>> && ProxySettings)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352588)

<a id="sym-1309860"></a>

## Audio::FModulationDestination::FModulationDestinationData::operator =

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 235 · prototype

```
FModulationDestinationData & Audio::FModulationDestination::FModulationDestinationData::operator =(const FModulationDestinationData & InDestInfo)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352584)

<a id="sym-1309861"></a>

## Audio::FModulationDestination::FModulationDestinationData::operator =

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 236 · prototype

```
FModulationDestinationData & Audio::FModulationDestination::FModulationDestinationData::operator =(FModulationDestinationData && InDestInfo)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352585)

<a id="sym-1309862"></a>

## Audio::FModulationDestination::FModulationDestinationData::GetDeviceId

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 237 · prototype

```
const FDeviceId & Audio::FModulationDestination::FModulationDestinationData::GetDeviceId() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352586)

<a id="sym-1309863"></a>

## Audio::FModulationDestination::FModulationDestinationData::GetParameter

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 238 · prototype

```
const FModulationParameter & Audio::FModulationDestination::FModulationDestinationData::GetParameter() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352587)

<a id="sym-1309864"></a>

## Audio::FModulationDestination::FModulationDestinationData::SetHandles

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 239 · prototype

```
void Audio::FModulationDestination::FModulationDestinationData::SetHandles(TSet<FModulatorHandle> && Handles)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352583)

<a id="sym-1309865"></a>

## Audio::FModulationDestination::FModulationDestinationData::ResetHandles

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 240 · prototype

```
void Audio::FModulationDestination::FModulationDestinationData::ResetHandles()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352563)

<a id="sym-1309866"></a>

## Audio::FModulationDestination::GetBuffer

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 247 · function

```
const FAlignedFloatBuffer & Audio::FModulationDestination::GetBuffer() const
```

Границы Ctags · строки 247–250

```
249 Возвращает DestinationData->OutputBuffer
```

<a id="sym-1309867"></a>

## Audio::FModulationDestination::GetHasProcessed

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 254 · function

```
bool Audio::FModulationDestination::GetHasProcessed() const
```

AST · строки 254–257

```
256 Возвращает DestinationData->bHasProcessed
```

<a id="sym-1309868"></a>

## Audio::FModulationDestination::GetValue

Source/Runtime/Engine/Classes/Sound/SoundModulationDestination.h, строка 262 · function

```
float Audio::FModulationDestination::GetValue() const
```

AST · строки 262–265

```
264 Возвращает DestinationData->ValueTarget
```

<a id="sym-1309869"></a>

## USoundNode::GetGraphNode

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 71 · prototype

```
class:UEdGraphNode * USoundNode::GetGraphNode() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352595)

<a id="sym-1309870"></a>

## USoundNode::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 82 · prototype

```
void USoundNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352619)

<a id="sym-1309871"></a>

## USoundNode::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 83 · prototype

```
void USoundNode::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352620)

<a id="sym-1309872"></a>

## USoundNode::AddReferencedObjects

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 84 · prototype

```
void USoundNode::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352594)

<a id="sym-1309873"></a>

## USoundNode::Serialize

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 86 · prototype

```
void USoundNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352591)

<a id="sym-1309874"></a>

## USoundNode::CanBeClusterRoot

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 87 · prototype

```
bool USoundNode::CanBeClusterRoot() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352592)

<a id="sym-1309875"></a>

## USoundNode::CanBeInCluster

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 88 · prototype

```
bool USoundNode::CanBeInCluster() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352593)

<a id="sym-1309876"></a>

## USoundNode::BeginDestroy

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 89 · prototype

```
void USoundNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352605)

<a id="sym-1309877"></a>

## USoundNode::NotifyWaveInstanceFinished

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 101 · function

```
bool USoundNode::NotifyWaveInstanceFinished(struct FWaveInstance * WaveInstance)
```

AST · строки 101–104

```
103 Возвращает ( false )
```

<a id="sym-1309878"></a>

## USoundNode::GetMaxDistance

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 109 · prototype

```
float USoundNode::GetMaxDistance() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352613)

Комментарий исходника

```
Returns the maximum distance this sound can be heard from.
```

<a id="sym-1309879"></a>

## USoundNode::SupportsSubtitles

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 112 · function

```
bool USoundNode::SupportsSubtitles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–115

```
114 Возвращает false
```

<a id="sym-1309880"></a>

## USoundNode::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 122 · prototype

```
float USoundNode::GetDuration()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352612)

Комментарий исходника

```
Returns the maximum duration this sound node will play for.

@return	float of number of seconds this sound will play for. INDEFINITELY_LOOPING_DURATION means its looping.
```

<a id="sym-1309881"></a>

## USoundNode::HasDelayNode

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 125 · prototype

```
bool USoundNode::HasDelayNode() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352614)

Комментарий исходника

```
Returns whether the sound cue has a delay node.
```

<a id="sym-1309882"></a>

## USoundNode::HasConcatenatorNode

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 128 · prototype

```
bool USoundNode::HasConcatenatorNode() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352615)

Комментарий исходника

```
Returns whether the sound has a sequencer node.
```

<a id="sym-1309883"></a>

## USoundNode::HasAttenuationNode

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 131 · prototype

```
bool USoundNode::HasAttenuationNode() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352616)

Комментарий исходника

```
Returns whether the sound has an attenuation node.
```

<a id="sym-1309884"></a>

## USoundNode::IsPlayWhenSilent

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 134 · prototype

```
bool USoundNode::IsPlayWhenSilent() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352617)

Комментарий исходника

```
Returns true if the sound node is set to play when silent.
```

<a id="sym-1309885"></a>

## USoundNode::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 136 · prototype

```
void USoundNode::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const struct FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352606)

<a id="sym-1309886"></a>

## USoundNode::GetAllNodes

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 141 · prototype

```
void USoundNode::GetAllNodes(TArray<USoundNode * > & SoundNodes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352607)

Комментарий исходника

```
Returns an array of all (not just active) nodes.
```

<a id="sym-1309887"></a>

## USoundNode::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 146 · function

```
int32 USoundNode::GetMaxChildNodes() const
```

AST · строки 146–149

```
148 Возвращает 1
```

<a id="sym-1309888"></a>

## USoundNode::GetMinChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 152 · function

```
int32 USoundNode::GetMinChildNodes() const
```

AST · строки 152–155

```
154 Возвращает 0
```

<a id="sym-1309889"></a>

## USoundNode::GetNumSounds

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 158 · prototype

```
int32 USoundNode::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352618)

Комментарий исходника

```
Returns the number of simultaneous sounds this node instance plays back.
```

<a id="sym-1309890"></a>

## USoundNode::CreateStartingConnectors

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 169 · prototype

```
void USoundNode::CreateStartingConnectors(void)
```

Комментарий исходника

```
Called by the Sound Cue Editor for nodes which allow children.  The default behaviour is to
attach a single connector. Dervied classes can override to eg add multiple connectors.
```

<a id="sym-1309891"></a>

## USoundNode::InsertChildNode

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 170 · prototype

```
void USoundNode::InsertChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352609)

<a id="sym-1309892"></a>

## USoundNode::RemoveChildNode

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 171 · prototype

```
void USoundNode::RemoveChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352610)

<a id="sym-1309893"></a>

## USoundNode::SetChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 177 · prototype

```
void USoundNode::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352611)

Комментарий исходника

```
Set the entire Child Node array directly, allows GraphNodes to fully control node layout.
Can be overwritten to set up additional parameters that are tied to children.
```

<a id="sym-1309894"></a>

## USoundNode::GetInputPinName

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 180 · function

```
FText USoundNode::GetInputPinName(int32 PinIndex) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает FText::GetEmpty()
```

<a id="sym-1309895"></a>

## USoundNode::GetTitle

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 182 · function

```
FText USoundNode::GetTitle() const
```

AST · строки 182–182

```
182 Возвращает GetClass()->GetDisplayNameText()
```

<a id="sym-1309896"></a>

## USoundNode::PlaceNode

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 185 · prototype

```
void USoundNode::PlaceNode(int32 NodeColumn,int32 NodeRow,int32 RowCount)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352621)

Комментарий исходника

```
Helper function to set the position of a sound node on a grid
```

<a id="sym-1309897"></a>

## USoundNode::OnBeginPIE

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 188 · function

```
void USoundNode::OnBeginPIE(const bool bIsSimulating)
```

Границы Ctags · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1309898"></a>

## USoundNode::OnEndPIE

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 191 · function

```
void USoundNode::OnEndPIE(const bool bIsSimulating)
```

Границы Ctags · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1309899"></a>

## USoundNode::GetNodeWaveInstanceHash

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 197 · prototype

```
UPTRINT USoundNode::GetNodeWaveInstanceHash(const UPTRINT ParentWaveInstanceHash,const USoundNode * ChildNode,const uint32 ChildIndex)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352596)

Комментарий исходника

```
Used to create a unique string to identify unique nodes
```

<a id="sym-1309900"></a>

## USoundNode::GetNodeWaveInstanceHash

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 198 · prototype

```
UPTRINT USoundNode::GetNodeWaveInstanceHash(const UPTRINT ParentWaveInstanceHash,const UPTRINT ChildNodeHash,const uint32 ChildIndex)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352597)

<a id="sym-1309901"></a>

## USoundNode::PrimeChildWavePlayers

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 208 · prototype

```
void USoundNode::PrimeChildWavePlayers(bool bRecurse)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352598)

Комментарий исходника

```
When this is called and stream caching is enabled,
any wave player sound nodes childed off of this node
will have their audio loaded into the cache.

@param bRecurse when true, this will cause all children of child nodes to be primed as well.
```

<a id="sym-1309902"></a>

## USoundNode::RetainChildWavePlayers

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 217 · prototype

```
void USoundNode::RetainChildWavePlayers(bool bRecurse)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352600)

Комментарий исходника

```
When this is called and stream caching is enabled,
any wave player sound nodes childed off of this node
will have their audio retained into the cache.

@param bRecurse when true, this will cause all children of child nodes to be primed as well.
```

<a id="sym-1309903"></a>

## USoundNode::OverrideLoadingBehaviorOnChildWaves

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 228 · prototype

```
void USoundNode::OverrideLoadingBehaviorOnChildWaves(const bool bRecurse,const ESoundWaveLoadingBehavior InLoadingBehavior)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352601)

Комментарий исходника

```
When this is called and stream caching is enabled,
any wave player sound nodes childed off of this node
with loading behavior set to "Inherited"
will have their loading behavior updated and
their bLoadingBehaviorOverridden flag raised

@param bRecurse when true, this will cause all children of child nodes to be overridden as well.
```

<a id="sym-1309904"></a>

## USoundNode::ReleaseRetainerOnChildWavePlayers

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 230 · prototype

```
void USoundNode::ReleaseRetainerOnChildWavePlayers(bool bRecurse)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352602)

<a id="sym-1309905"></a>

## USoundNode::RemoveSoundWaveOnChildWavePlayers

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 237 · prototype

```
void USoundNode::RemoveSoundWaveOnChildWavePlayers()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352603)

Комментарий исходника

```
When called, this will find any child wave players connected to this node
and null out their associated USoundWave, allowing the USoundWave to be garbage collected.
This should only be called by USoundNodeQualityLevel::PostLoad when au.CullSoundWaveHardReferences is 1.
```

<a id="sym-1309906"></a>

## USoundNode::LoadChildWavePlayerAssets

Source/Runtime/Engine/Classes/Sound/SoundNode.h, строка 245 · prototype

```
void USoundNode::LoadChildWavePlayerAssets(bool bAddToRoot,bool bRecurse)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352604)

Комментарий исходника

```
Load wave assets for any wave player sound nodes 
childed off of this node, taking into account quality nodes

@param bRecurse when true, this will cause all children of child nodes to be loaded as well.
```

<a id="sym-1309907"></a>

## USoundNodeAssetReferencer::LoadAsset

Source/Runtime/Engine/Classes/Sound/SoundNodeAssetReferencer.h, строка 20 · prototype

```
void USoundNodeAssetReferencer::LoadAsset(bool bAddToRoot=false)
```

Явное объявление · строки 20–20

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1309908"></a>

## USoundNodeAssetReferencer::ClearAssetReferences

Source/Runtime/Engine/Classes/Sound/SoundNodeAssetReferencer.h, строка 21 · prototype

```
void USoundNodeAssetReferencer::ClearAssetReferences()
```

Явное объявление · строки 21–21

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1309909"></a>

## USoundNodeAssetReferencer::ContainsProceduralSoundReference

Source/Runtime/Engine/Classes/Sound/SoundNodeAssetReferencer.h, строка 22 · function

```
bool USoundNodeAssetReferencer::ContainsProceduralSoundReference() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-1309910"></a>

## USoundNodeAssetReferencer::ShouldHardReferenceAsset

Source/Runtime/Engine/Classes/Sound/SoundNodeAssetReferencer.h, строка 24 · prototype

```
bool USoundNodeAssetReferencer::ShouldHardReferenceAsset(const class ITargetPlatform *) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352622)

<a id="sym-1309911"></a>

## USoundNodeAssetReferencer::PostEditImport

Source/Runtime/Engine/Classes/Sound/SoundNodeAssetReferencer.h, строка 27 · prototype

```
void USoundNodeAssetReferencer::PostEditImport()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352623)

<a id="sym-1309912"></a>

## USoundNodeAttenuation::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeAttenuation.h, строка 35 · prototype

```
void USoundNodeAttenuation::ParseNodes(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352627)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309913"></a>

## USoundNodeAttenuation::GetMaxDistance

Source/Runtime/Engine/Classes/Sound/SoundNodeAttenuation.h, строка 36 · prototype

```
float USoundNodeAttenuation::GetMaxDistance() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352625)

<a id="sym-1309914"></a>

## USoundNodeAttenuation::HasAttenuationNode

Source/Runtime/Engine/Classes/Sound/SoundNodeAttenuation.h, строка 37 · function

```
bool USoundNodeAttenuation::HasAttenuationNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1309915"></a>

## USoundNodeAttenuation::GetAttenuationSettingsToApply

Source/Runtime/Engine/Classes/Sound/SoundNodeAttenuation.h, строка 40 · prototype

```
const FSoundAttenuationSettings * USoundNodeAttenuation::GetAttenuationSettingsToApply() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352626)

<a id="sym-1309916"></a>

## USoundNodeBranch::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeBranch.h, строка 39 · prototype

```
void USoundNodeBranch::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352629)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309917"></a>

## USoundNodeBranch::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeBranch.h, строка 40 · function

```
int32 USoundNodeBranch::GetMaxChildNodes(void) const
```

AST · строки 40–43

```
42 Возвращает BranchPurpose::MAX
```

<a id="sym-1309918"></a>

## USoundNodeBranch::GetMinChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeBranch.h, строка 44 · function

```
int32 USoundNodeBranch::GetMinChildNodes() const
```

AST · строки 44–47

```
46 Возвращает BranchPurpose::MAX
```

<a id="sym-1309919"></a>

## USoundNodeBranch::RemoveChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeBranch.h, строка 49 · function

```
void USoundNodeBranch::RemoveChildNode(int32 Index)
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-1309920"></a>

## USoundNodeBranch::GetInputPinName

Source/Runtime/Engine/Classes/Sound/SoundNodeBranch.h, строка 55 · prototype

```
FText USoundNodeBranch::GetInputPinName(int32 PinIndex) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352630)

<a id="sym-1309921"></a>

## USoundNodeBranch::GetTitle

Source/Runtime/Engine/Classes/Sound/SoundNodeBranch.h, строка 56 · prototype

```
FText USoundNodeBranch::GetTitle() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352631)

<a id="sym-1309922"></a>

## USoundNodeConcatenator::NotifyWaveInstanceFinished

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 35 · prototype

```
bool USoundNodeConcatenator::NotifyWaveInstanceFinished(struct FWaveInstance * WaveInstance)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352633)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309923"></a>

## USoundNodeConcatenator::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 36 · prototype

```
float USoundNodeConcatenator::GetDuration()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352634)

<a id="sym-1309924"></a>

## USoundNodeConcatenator::HasConcatenatorNode

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 37 · function

```
bool USoundNodeConcatenator::HasConcatenatorNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1309925"></a>

## USoundNodeConcatenator::GetNumSounds

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 38 · prototype

```
int32 USoundNodeConcatenator::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352635)

<a id="sym-1309926"></a>

## USoundNodeConcatenator::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 39 · prototype

```
void USoundNodeConcatenator::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352639)

<a id="sym-1309927"></a>

## USoundNodeConcatenator::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 40 · function

```
int32 USoundNodeConcatenator::GetMaxChildNodes() const
```

AST · строки 40–43

```
42 Возвращает MAX_ALLOWED_CHILD_NODES
```

<a id="sym-1309928"></a>

## USoundNodeConcatenator::CreateStartingConnectors

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 44 · prototype

```
void USoundNodeConcatenator::CreateStartingConnectors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1309929"></a>

## USoundNodeConcatenator::InsertChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 45 · prototype

```
void USoundNodeConcatenator::InsertChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352637)

<a id="sym-1309930"></a>

## USoundNodeConcatenator::RemoveChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 46 · prototype

```
void USoundNodeConcatenator::RemoveChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352638)

<a id="sym-1309931"></a>

## USoundNodeConcatenator::SetChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeConcatenator.h, строка 49 · prototype

```
void USoundNodeConcatenator::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352640)

Комментарий исходника

```
Ensure amount of inputs matches new amount of children
```

<a id="sym-1309932"></a>

## USoundNodeDelay::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeDelay.h, строка 33 · prototype

```
void USoundNodeDelay::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352642)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309933"></a>

## USoundNodeDelay::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundNodeDelay.h, строка 34 · prototype

```
float USoundNodeDelay::GetDuration()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352643)

<a id="sym-1309934"></a>

## USoundNodeDelay::HasDelayNode

Source/Runtime/Engine/Classes/Sound/SoundNodeDelay.h, строка 35 · function

```
bool USoundNodeDelay::HasDelayNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1309935"></a>

## DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Sound/SoundNodeDialoguePlayer.h, строка 17 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnDialogueSoundWaveProxyParsed,const FActiveSound &,const UDialogueSoundWaveProxy *)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-1309936"></a>

## USoundNodeDialoguePlayer::GetDialogueWave

Source/Runtime/Engine/Classes/Sound/SoundNodeDialoguePlayer.h, строка 36 · prototype

```
UDialogueWave * USoundNodeDialoguePlayer::GetDialogueWave() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352651)

<a id="sym-1309937"></a>

## USoundNodeDialoguePlayer::SetDialogueWave

Source/Runtime/Engine/Classes/Sound/SoundNodeDialoguePlayer.h, строка 37 · prototype

```
void USoundNodeDialoguePlayer::SetDialogueWave(UDialogueWave * Value)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352649)

<a id="sym-1309938"></a>

## USoundNodeDialoguePlayer::GetContextualDialogueSoundWaveProxy

Source/Runtime/Engine/Classes/Sound/SoundNodeDialoguePlayer.h, строка 40 · prototype

```
const UDialogueSoundWaveProxy * USoundNodeDialoguePlayer::GetContextualDialogueSoundWaveProxy() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352650)

Комментарий исходника

```
Subtitles need to be able to grab the UDialogueSoundWaveProxy to for localized text and duration.
```

<a id="sym-1309939"></a>

## USoundNodeDialoguePlayer::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeDialoguePlayer.h, строка 47 · prototype

```
int32 USoundNodeDialoguePlayer::GetMaxChildNodes() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352647)

Комментарий исходника

```
~ Begin USoundNode Interface
```

<a id="sym-1309940"></a>

## USoundNodeDialoguePlayer::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundNodeDialoguePlayer.h, строка 48 · prototype

```
float USoundNodeDialoguePlayer::GetDuration()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352646)

<a id="sym-1309941"></a>

## USoundNodeDialoguePlayer::GetNumSounds

Source/Runtime/Engine/Classes/Sound/SoundNodeDialoguePlayer.h, строка 49 · function

```
int32 USoundNodeDialoguePlayer::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

AST · строки 49–49

```
49 Возвращает 1
```

<a id="sym-1309942"></a>

## USoundNodeDialoguePlayer::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeDialoguePlayer.h, строка 50 · prototype

```
void USoundNodeDialoguePlayer::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352645)

<a id="sym-1309943"></a>

## USoundNodeDialoguePlayer::GetTitle

Source/Runtime/Engine/Classes/Sound/SoundNodeDialoguePlayer.h, строка 52 · prototype

```
FText USoundNodeDialoguePlayer::GetTitle() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352648)

<a id="sym-1309944"></a>

## FDistanceDatum::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 19 · prototype

```
FDistanceDatum::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1309945"></a>

## FDistanceDatum::FDistanceDatum

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 44 · function

```
FDistanceDatum::FDistanceDatum()
```

AST · строки 44–51

```
45 Инициализирует — : FadeInDistanceStart(0) , FadeInDistanceEnd(0) , FadeOutDistanceStart(0) , FadeOutDistanceEnd(0) , Volume(1.0f)
50 Пустое тело функции.
```

<a id="sym-1309946"></a>

## USoundNodeDistanceCrossFade::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 96 · prototype

```
void USoundNodeDistanceCrossFade::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352654)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309947"></a>

## USoundNodeDistanceCrossFade::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 97 · function

```
int32 USoundNodeDistanceCrossFade::GetMaxChildNodes() const
```

AST · строки 97–100

```
99 Возвращает MAX_ALLOWED_CHILD_NODES
```

<a id="sym-1309948"></a>

## USoundNodeDistanceCrossFade::CreateStartingConnectors

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 101 · prototype

```
void USoundNodeDistanceCrossFade::CreateStartingConnectors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1309949"></a>

## USoundNodeDistanceCrossFade::InsertChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 102 · prototype

```
void USoundNodeDistanceCrossFade::InsertChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352657)

<a id="sym-1309950"></a>

## USoundNodeDistanceCrossFade::RemoveChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 103 · prototype

```
void USoundNodeDistanceCrossFade::RemoveChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352658)

<a id="sym-1309951"></a>

## USoundNodeDistanceCrossFade::SetChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 106 · prototype

```
void USoundNodeDistanceCrossFade::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352659)

Комментарий исходника

```
Ensure amount of Cross Fade inputs matches new amount of children
```

<a id="sym-1309952"></a>

## USoundNodeDistanceCrossFade::GetMaxDistance

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 108 · prototype

```
float USoundNodeDistanceCrossFade::GetMaxDistance() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352653)

<a id="sym-1309953"></a>

## USoundNodeDistanceCrossFade::GetNumSounds

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 109 · prototype

```
int32 USoundNodeDistanceCrossFade::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352655)

<a id="sym-1309954"></a>

## USoundNodeDistanceCrossFade::GetCurrentDistance

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 112 · prototype

```
float USoundNodeDistanceCrossFade::GetCurrentDistance(FAudioDevice * AudioDevice,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352660)

<a id="sym-1309955"></a>

## USoundNodeDistanceCrossFade::AllowCrossfading

Source/Runtime/Engine/Classes/Sound/SoundNodeDistanceCrossFade.h, строка 117 · prototype

```
bool USoundNodeDistanceCrossFade::AllowCrossfading(FActiveSound & ActiveSound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352661)

Комментарий исходника

```
Determines whether Crossfading is currently allowed for the active sound
```

<a id="sym-1309956"></a>

## USoundNodeDoppler::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeDoppler.h, строка 37 · prototype

```
void USoundNodeDoppler::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352663)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309957"></a>

## USoundNodeDoppler::GetDopplerPitchMultiplier

Source/Runtime/Engine/Classes/Sound/SoundNodeDoppler.h, строка 42 · prototype

```
float USoundNodeDoppler::GetDopplerPitchMultiplier(float & CurrentPitchScale,bool bSmooth,FListener const & InListener,const FVector Location,const FVector Velocity,float DeltaTime)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352664)

Комментарий исходника

```
@todo document
```

<a id="sym-1309958"></a>

## USoundNodeEnveloper::PostEditChangeProperty

Source/Runtime/Engine/Classes/Sound/SoundNodeEnveloper.h, строка 82 · prototype

```
void USoundNodeEnveloper::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352670)

<a id="sym-1309959"></a>

## USoundNodeEnveloper::PostInitProperties

Source/Runtime/Engine/Classes/Sound/SoundNodeEnveloper.h, строка 84 · prototype

```
void USoundNodeEnveloper::PostInitProperties()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352666)

<a id="sym-1309960"></a>

## USoundNodeEnveloper::Serialize

Source/Runtime/Engine/Classes/Sound/SoundNodeEnveloper.h, строка 85 · prototype

```
void USoundNodeEnveloper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352667)

<a id="sym-1309961"></a>

## USoundNodeEnveloper::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeEnveloper.h, строка 90 · prototype

```
void USoundNodeEnveloper::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352668)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309962"></a>

## USoundNodeEnveloper::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundNodeEnveloper.h, строка 91 · prototype

```
float USoundNodeEnveloper::GetDuration()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352669)

<a id="sym-1309963"></a>

## USoundNodeGroupControl::NotifyWaveInstanceFinished

Source/Runtime/Engine/Classes/Sound/SoundNodeGroupControl.h, строка 30 · prototype

```
bool USoundNodeGroupControl::NotifyWaveInstanceFinished(FWaveInstance * WaveInstance)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352674)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309964"></a>

## USoundNodeGroupControl::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeGroupControl.h, строка 31 · prototype

```
void USoundNodeGroupControl::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352675)

<a id="sym-1309965"></a>

## USoundNodeGroupControl::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeGroupControl.h, строка 32 · function

```
int32 USoundNodeGroupControl::GetMaxChildNodes() const
```

AST · строки 32–35

```
34 Возвращает MAX_ALLOWED_CHILD_NODES
```

<a id="sym-1309966"></a>

## USoundNodeGroupControl::InsertChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeGroupControl.h, строка 36 · prototype

```
void USoundNodeGroupControl::InsertChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352677)

<a id="sym-1309967"></a>

## USoundNodeGroupControl::RemoveChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeGroupControl.h, строка 37 · prototype

```
void USoundNodeGroupControl::RemoveChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352678)

<a id="sym-1309968"></a>

## USoundNodeGroupControl::SetChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeGroupControl.h, строка 40 · prototype

```
void USoundNodeGroupControl::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352679)

Комментарий исходника

```
Ensure amount of Groups matches new amount of children
```

<a id="sym-1309969"></a>

## USoundNodeGroupControl::CreateStartingConnectors

Source/Runtime/Engine/Classes/Sound/SoundNodeGroupControl.h, строка 42 · prototype

```
void USoundNodeGroupControl::CreateStartingConnectors()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352676)

<a id="sym-1309970"></a>

## USoundNodeGroupControl::FixGroupSizesArray

Source/Runtime/Engine/Classes/Sound/SoundNodeGroupControl.h, строка 47 · prototype

```
void USoundNodeGroupControl::FixGroupSizesArray()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352673)

Комментарий исходника

```
Ensure the child count and group sizes are the same counts
```

<a id="sym-1309971"></a>

## USoundNodeLooping::NotifyWaveInstanceFinished

Source/Runtime/Engine/Classes/Sound/SoundNodeLooping.h, строка 38 · prototype

```
bool USoundNodeLooping::NotifyWaveInstanceFinished(struct FWaveInstance * WaveInstance)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352682)

Комментарий исходника

```
~ Begin USoundNode interface.
```

<a id="sym-1309972"></a>

## USoundNodeLooping::GetDuration

Source/Runtime/Engine/Classes/Sound/SoundNodeLooping.h, строка 39 · prototype

```
float USoundNodeLooping::GetDuration()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352685)

<a id="sym-1309973"></a>

## USoundNodeLooping::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeLooping.h, строка 40 · prototype

```
void USoundNodeLooping::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352681)

<a id="sym-1309974"></a>

## USoundNodeLooping::GetNumSounds

Source/Runtime/Engine/Classes/Sound/SoundNodeLooping.h, строка 41 · prototype

```
int32 USoundNodeLooping::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352686)

<a id="sym-1309975"></a>

## USoundNodeLooping::ResetChildren

Source/Runtime/Engine/Classes/Sound/SoundNodeLooping.h, строка 46 · prototype

```
void USoundNodeLooping::ResetChildren(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,int32 & CurrentLoopCount)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352683)

Комментарий исходника

```
Resets the bRequiresInitialization flag on child nodes to allow random nodes to pick new values
```

<a id="sym-1309976"></a>

## USoundNodeMature::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundNodeMature.h, строка 28 · prototype

```
void USoundNodeMature::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352692)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1309977"></a>

## USoundNodeMature::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeMature.h, строка 32 · prototype

```
void USoundNodeMature::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352690)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309978"></a>

## USoundNodeMature::CreateStartingConnectors

Source/Runtime/Engine/Classes/Sound/SoundNodeMature.h, строка 33 · prototype

```
void USoundNodeMature::CreateStartingConnectors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1309979"></a>

## USoundNodeMature::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeMature.h, строка 34 · prototype

```
int32 USoundNodeMature::GetMaxChildNodes() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352688)

<a id="sym-1309980"></a>

## USoundNodeMixer::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeMixer.h, строка 31 · prototype

```
void USoundNodeMixer::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352694)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309981"></a>

## USoundNodeMixer::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeMixer.h, строка 32 · function

```
int32 USoundNodeMixer::GetMaxChildNodes() const
```

AST · строки 32–35

```
34 Возвращает MAX_ALLOWED_CHILD_NODES
```

<a id="sym-1309982"></a>

## USoundNodeMixer::CreateStartingConnectors

Source/Runtime/Engine/Classes/Sound/SoundNodeMixer.h, строка 36 · prototype

```
void USoundNodeMixer::CreateStartingConnectors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1309983"></a>

## USoundNodeMixer::InsertChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeMixer.h, строка 37 · prototype

```
void USoundNodeMixer::InsertChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352696)

<a id="sym-1309984"></a>

## USoundNodeMixer::RemoveChildNode

Source/Runtime/Engine/Classes/Sound/SoundNodeMixer.h, строка 38 · prototype

```
void USoundNodeMixer::RemoveChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352697)

<a id="sym-1309985"></a>

## USoundNodeMixer::SetChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeMixer.h, строка 41 · prototype

```
void USoundNodeMixer::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352698)

Комментарий исходника

```
Ensure amount of inputs matches new amount of children
```

<a id="sym-1309986"></a>

## USoundNodeModulator::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeModulator.h, строка 42 · prototype

```
void USoundNodeModulator::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352700)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309987"></a>

## FModulatorContinuousParams::FModulatorContinuousParams

Source/Runtime/Engine/Classes/Sound/SoundNodeModulatorContinuous.h, строка 30 · function

```
GENERATED_USTRUCT_BODY () FModulatorContinuousParams::FModulatorContinuousParams()
```

AST · строки 30–38

```
31 Инициализирует — : Default(1.f) , MinInput(0.f) , MaxInput(1.f) , MinOutput(0.f) , MaxOutput(1.f) , ParamMode(MPM_Normal)
37 Пустое тело функции.
```

<a id="sym-1309988"></a>

## FModulatorContinuousParams::GetValue

Source/Runtime/Engine/Classes/Sound/SoundNodeModulatorContinuous.h, строка 68 · prototype

```
float FModulatorContinuousParams::GetValue(const FActiveSound & ActiveSound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352701)

<a id="sym-1309989"></a>

## USoundNodeModulatorContinuous::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeModulatorContinuous.h, строка 87 · prototype

```
void USoundNodeModulatorContinuous::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352703)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309990"></a>

## USoundNodeOscillator::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeOscillator.h, строка 66 · prototype

```
void USoundNodeOscillator::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352705)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309991"></a>

## USoundNodeParamCrossFade::GetCurrentDistance

Source/Runtime/Engine/Classes/Sound/SoundNodeParamCrossFade.h, строка 28 · prototype

```
float USoundNodeParamCrossFade::GetCurrentDistance(FAudioDevice * AudioDevice,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352707)

<a id="sym-1309992"></a>

## USoundNodeParamCrossFade::AllowCrossfading

Source/Runtime/Engine/Classes/Sound/SoundNodeParamCrossFade.h, строка 29 · prototype

```
bool USoundNodeParamCrossFade::AllowCrossfading(FActiveSound & ActiveSound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352708)

<a id="sym-1309993"></a>

## USoundNodeParamCrossFade::GetMaxDistance

Source/Runtime/Engine/Classes/Sound/SoundNodeParamCrossFade.h, строка 30 · prototype

```
float USoundNodeParamCrossFade::GetMaxDistance() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352709)

<a id="sym-1309994"></a>

## USoundNodeQualityLevel::PostLoad

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 28 · prototype

```
void USoundNodeQualityLevel::PostLoad()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352712)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1309995"></a>

## USoundNodeQualityLevel::Serialize

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 32 · prototype

```
void USoundNodeQualityLevel::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352724)

Комментарий исходника

```
~ Begin USoundNode Interface.
```

<a id="sym-1309996"></a>

## USoundNodeQualityLevel::ParseNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 33 · prototype

```
void USoundNodeQualityLevel::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352723)

<a id="sym-1309997"></a>

## USoundNodeQualityLevel::GetMaxChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 34 · prototype

```
int32 USoundNodeQualityLevel::GetMaxChildNodes() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352721)

<a id="sym-1309998"></a>

## USoundNodeQualityLevel::GetMinChildNodes

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 35 · prototype

```
int32 USoundNodeQualityLevel::GetMinChildNodes() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352722)

<a id="sym-1309999"></a>

## USoundNodeQualityLevel::PrimeChildWavePlayers

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 36 · prototype

```
void USoundNodeQualityLevel::PrimeChildWavePlayers(bool bRecurse)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352713)

<a id="sym-1310000"></a>

## USoundNodeQualityLevel::RetainChildWavePlayers

Source/Runtime/Engine/Classes/Sound/SoundNodeQualityLevel.h, строка 37 · prototype

```
void USoundNodeQualityLevel::RetainChildWavePlayers(bool bRecurse)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352715)

