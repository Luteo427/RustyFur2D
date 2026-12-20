# Записи 43001–44000

[По модулям](README.md) · [Предыдущий том](symbols-0043.md) · [Следующий том](symbols-0045.md)

<a id="sym-43001"></a>

## FRigUnit_SetControlRotationOffset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 119 · prototype

```
FRigUnit_SetControlRotationOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43002"></a>

## FRigUnit_SetControlScaleOffset::FRigUnit_SetControlScaleOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 155 · function

```
FRigUnit_SetControlScaleOffset::FRigUnit_SetControlScaleOffset()
```

AST · строки 155–160

```
156 Инициализирует — : Control(NAME_None) , Scale(FVector::OneVector) , Space(ERigVMTransformSpace::GlobalSpace)
159 Пустое тело функции.
```

<a id="sym-43003"></a>

## FRigUnit_SetControlScaleOffset::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 162 · prototype

```
UE_API FString FRigUnit_SetControlScaleOffset::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37963)

<a id="sym-43004"></a>

## FRigUnit_SetControlScaleOffset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 164 · prototype

```
FRigUnit_SetControlScaleOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43005"></a>

## FRigUnit_GetShapeTransform::FRigUnit_GetShapeTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 200 · function

```
FRigUnit_GetShapeTransform::FRigUnit_GetShapeTransform()
```

AST · строки 200–204

```
201 Инициализирует — : Control(NAME_None)
203 Записывает в Transform значение FTransform::Identity
```

<a id="sym-43006"></a>

## FRigUnit_GetShapeTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 206 · prototype

```
FRigUnit_GetShapeTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43007"></a>

## FRigUnit_SetShapeTransform::FRigUnit_SetShapeTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 235 · function

```
FRigUnit_SetShapeTransform::FRigUnit_SetShapeTransform()
```

AST · строки 235–239

```
236 Инициализирует — : Control(NAME_None)
238 Записывает в Transform значение FTransform::Identity
```

<a id="sym-43008"></a>

## FRigUnit_SetShapeTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlOffset.h, строка 241 · prototype

```
FRigUnit_SetShapeTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43009"></a>

## FRigUnit_SetControlBool::FRigUnit_SetControlBool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 18 · function

```
FRigUnit_SetControlBool::FRigUnit_SetControlBool()
```

AST · строки 18–21

```
19 Инициализирует — : BoolValue(false) , CachedControlIndex(FCachedRigElement())
21 Пустое тело функции.
```

<a id="sym-43010"></a>

## FRigUnit_SetControlBool::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 23 · prototype

```
FRigUnit_SetControlBool::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43011"></a>

## FRigUnit_SetMultiControlBool_Entry::FRigUnit_SetMultiControlBool_Entry

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 48 · function

```
FRigUnit_SetMultiControlBool_Entry::FRigUnit_SetMultiControlBool_Entry()
```

AST · строки 48–50

```
49 Инициализирует — : BoolValue(false)
50 Пустое тело функции.
```

<a id="sym-43012"></a>

## FRigUnit_SetMultiControlBool::FRigUnit_SetMultiControlBool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 71 · function

```
FRigUnit_SetMultiControlBool::FRigUnit_SetMultiControlBool()
```

AST · строки 71–74

```
73 Вызывает Entries.Add(FRigUnit_SetMultiControlBool_Entry())
```

<a id="sym-43013"></a>

## FRigUnit_SetMultiControlBool::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 76 · prototype

```
FRigUnit_SetMultiControlBool::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43014"></a>

## FRigUnit_SetControlFloat::FRigUnit_SetControlFloat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 98 · function

```
FRigUnit_SetControlFloat::FRigUnit_SetControlFloat()
```

AST · строки 98–102

```
99 Инициализирует — : Weight(1.f) , FloatValue(0.f) , CachedControlIndex(FCachedRigElement())
102 Пустое тело функции.
```

<a id="sym-43015"></a>

## FRigUnit_SetControlFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 104 · prototype

```
FRigUnit_SetControlFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43016"></a>

## FRigUnit_SetMultiControlFloat_Entry::FRigUnit_SetMultiControlFloat_Entry

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 135 · function

```
FRigUnit_SetMultiControlFloat_Entry::FRigUnit_SetMultiControlFloat_Entry()
```

AST · строки 135–137

```
136 Инициализирует — : FloatValue(0.f)
137 Пустое тело функции.
```

<a id="sym-43017"></a>

## FRigUnit_SetMultiControlFloat::FRigUnit_SetMultiControlFloat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 159 · function

```
FRigUnit_SetMultiControlFloat::FRigUnit_SetMultiControlFloat()
```

AST · строки 159–163

```
160 Инициализирует — : Weight(1.f)
162 Вызывает Entries.Add(FRigUnit_SetMultiControlFloat_Entry())
```

<a id="sym-43018"></a>

## FRigUnit_SetMultiControlFloat::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 165 · prototype

```
FRigUnit_SetMultiControlFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43019"></a>

## FRigUnit_SetControlInteger::FRigUnit_SetControlInteger

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 195 · function

```
FRigUnit_SetControlInteger::FRigUnit_SetControlInteger()
```

AST · строки 195–199

```
196 Инициализирует — : Weight(1.f) , IntegerValue(0) , CachedControlIndex(FCachedRigElement())
199 Пустое тело функции.
```

<a id="sym-43020"></a>

## FRigUnit_SetControlInteger::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 201 · prototype

```
FRigUnit_SetControlInteger::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43021"></a>

## FRigUnit_SetControlInteger::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 204 · prototype

```
FRigUnit_SetControlInteger::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43022"></a>

## FRigUnit_SetControlIntegerFloatWeight::FRigUnit_SetControlIntegerFloatWeight

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 238 · function

```
FRigUnit_SetControlIntegerFloatWeight::FRigUnit_SetControlIntegerFloatWeight()
```

AST · строки 238–242

```
239 Инициализирует — : Weight(1.f) , IntegerValue(0) , CachedControlIndex(FCachedRigElement())
242 Пустое тело функции.
```

<a id="sym-43023"></a>

## FRigUnit_SetControlIntegerFloatWeight::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 244 · prototype

```
FRigUnit_SetControlIntegerFloatWeight::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43024"></a>

## FRigUnit_SetMultiControlInteger_Entry::FRigUnit_SetMultiControlInteger_Entry

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 275 · function

```
FRigUnit_SetMultiControlInteger_Entry::FRigUnit_SetMultiControlInteger_Entry()
```

AST · строки 275–277

```
276 Инициализирует — : IntegerValue(0)
277 Пустое тело функции.
```

<a id="sym-43025"></a>

## FRigUnit_SetMultiControlInteger::FRigUnit_SetMultiControlInteger

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 299 · function

```
FRigUnit_SetMultiControlInteger::FRigUnit_SetMultiControlInteger()
```

AST · строки 299–303

```
300 Инициализирует — : Weight(1.f)
302 Вызывает Entries.Add(FRigUnit_SetMultiControlInteger_Entry())
```

<a id="sym-43026"></a>

## FRigUnit_SetMultiControlInteger::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 305 · prototype

```
FRigUnit_SetMultiControlInteger::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43027"></a>

## FRigUnit_SetControlVector2D::FRigUnit_SetControlVector2D

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 333 · function

```
FRigUnit_SetControlVector2D::FRigUnit_SetControlVector2D()
```

AST · строки 333–337

```
334 Инициализирует — : Weight(1.f) , Vector(FVector2D::ZeroVector) , CachedControlIndex(FCachedRigElement())
337 Пустое тело функции.
```

<a id="sym-43028"></a>

## FRigUnit_SetControlVector2D::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 339 · prototype

```
FRigUnit_SetControlVector2D::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43029"></a>

## FRigUnit_SetMultiControlVector2D_Entry::FRigUnit_SetMultiControlVector2D_Entry

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 370 · function

```
FRigUnit_SetMultiControlVector2D_Entry::FRigUnit_SetMultiControlVector2D_Entry()
```

AST · строки 370–372

```
371 Инициализирует — : Vector(FVector2D::ZeroVector)
372 Пустое тело функции.
```

<a id="sym-43030"></a>

## FRigUnit_SetMultiControlVector2D::FRigUnit_SetMultiControlVector2D

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 395 · function

```
FRigUnit_SetMultiControlVector2D::FRigUnit_SetMultiControlVector2D()
```

AST · строки 395–399

```
396 Инициализирует — : Weight(1.f)
398 Вызывает Entries.Add(FRigUnit_SetMultiControlVector2D_Entry())
```

<a id="sym-43031"></a>

## FRigUnit_SetMultiControlVector2D::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 401 · prototype

```
FRigUnit_SetMultiControlVector2D::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43032"></a>

## FRigUnit_SetControlVector::FRigUnit_SetControlVector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 429 · function

```
FRigUnit_SetControlVector::FRigUnit_SetControlVector()
```

AST · строки 429–434

```
430 Инициализирует — : Weight(1.f) , Vector(FVector::OneVector) , Space(ERigVMTransformSpace::GlobalSpace) , CachedControlIndex(FCachedRigElement())
434 Пустое тело функции.
```

<a id="sym-43033"></a>

## FRigUnit_SetControlVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 436 · prototype

```
FRigUnit_SetControlVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43034"></a>

## FRigUnit_SetControlRotator::FRigUnit_SetControlRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 477 · function

```
FRigUnit_SetControlRotator::FRigUnit_SetControlRotator()
```

AST · строки 477–482

```
478 Инициализирует — : Weight(1.f) , Rotator(FRotator::ZeroRotator) , Space(ERigVMTransformSpace::GlobalSpace) , CachedControlIndex(FCachedRigElement())
482 Пустое тело функции.
```

<a id="sym-43035"></a>

## FRigUnit_SetControlRotator::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 484 · prototype

```
FRigUnit_SetControlRotator::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43036"></a>

## FRigUnit_SetMultiControlRotator_Entry::FRigUnit_SetMultiControlRotator_Entry

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 522 · function

```
FRigUnit_SetMultiControlRotator_Entry::FRigUnit_SetMultiControlRotator_Entry()
```

AST · строки 522–526

```
524 Записывает в Rotator значение FRotator::ZeroRotator
525 Записывает в Space значение ERigVMTransformSpace::GlobalSpace
```

<a id="sym-43037"></a>

## FRigUnit_SetMultiControlRotator::FRigUnit_SetMultiControlRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 556 · function

```
FRigUnit_SetMultiControlRotator::FRigUnit_SetMultiControlRotator()
```

AST · строки 556–560

```
557 Инициализирует — : Weight(1.f)
559 Вызывает Entries.Add(FRigUnit_SetMultiControlRotator_Entry())
```

<a id="sym-43038"></a>

## FRigUnit_SetMultiControlRotator::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 562 · prototype

```
FRigUnit_SetMultiControlRotator::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43039"></a>

## FRigUnit_SetControlTransform::FRigUnit_SetControlTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 590 · function

```
FRigUnit_SetControlTransform::FRigUnit_SetControlTransform()
```

AST · строки 590–594

```
591 Инициализирует — : Weight(1.f) , Space(ERigVMTransformSpace::GlobalSpace) , CachedControlIndex(FCachedRigElement())
594 Пустое тело функции.
```

<a id="sym-43040"></a>

## FRigUnit_SetControlTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 596 · prototype

```
FRigUnit_SetControlTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43041"></a>

## FRigUnit_SetControlTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlTransform.h, строка 628 · prototype

```
FRigUnit_SetControlTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43042"></a>

## FRigUnit_GetControlVisibility::FRigUnit_GetControlVisibility

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlVisibility.h, строка 18 · function

```
FRigUnit_GetControlVisibility::FRigUnit_GetControlVisibility()
```

AST · строки 18–21

```
19 Инициализирует — : Item(NAME_None, ERigElementType::Control) , bVisible(true)
21 Пустое тело функции.
```

<a id="sym-43043"></a>

## FRigUnit_GetControlVisibility::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlVisibility.h, строка 23 · prototype

```
FRigUnit_GetControlVisibility::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43044"></a>

## FRigUnit_SetControlVisibility::FRigUnit_SetControlVisibility

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlVisibility.h, строка 51 · function

```
FRigUnit_SetControlVisibility::FRigUnit_SetControlVisibility()
```

AST · строки 51–55

```
52 Инициализирует — : Item(NAME_None, ERigElementType::Control) , Pattern(FString()) , bVisible(true)
55 Пустое тело функции.
```

<a id="sym-43045"></a>

## FRigUnit_SetControlVisibility::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetControlVisibility.h, строка 57 · prototype

```
FRigUnit_SetControlVisibility::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43046"></a>

## FRigUnit_SetCurveValue::FRigUnit_SetCurveValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetCurveValue.h, строка 17 · function

```
FRigUnit_SetCurveValue::FRigUnit_SetCurveValue()
```

AST · строки 17–20

```
18 Инициализирует — : Value(0.f) , CachedCurveIndex(FCachedRigElement())
20 Пустое тело функции.
```

<a id="sym-43047"></a>

## FRigUnit_SetCurveValue::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetCurveValue.h, строка 22 · prototype

```
FRigUnit_SetCurveValue::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43048"></a>

## FRigUnit_SetRelativeBoneTransform::FRigUnit_SetRelativeBoneTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeBoneTransform.h, строка 19 · function

```
FRigUnit_SetRelativeBoneTransform::FRigUnit_SetRelativeBoneTransform()
```

AST · строки 19–24

```
20 Инициализирует — : Weight(1.f) , bPropagateToChildren(true) , CachedBone(FCachedRigElement()) , CachedSpaceIndex(FCachedRigElement())
24 Пустое тело функции.
```

<a id="sym-43049"></a>

## FRigUnit_SetRelativeBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeBoneTransform.h, строка 26 · prototype

```
FRigUnit_SetRelativeBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43050"></a>

## FRigUnit_SetRelativeBoneTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeBoneTransform.h, строка 69 · prototype

```
FRigUnit_SetRelativeBoneTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43051"></a>

## FRigUnit_SetRelativeTransformForItem::FRigUnit_SetRelativeTransformForItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 18 · function

```
FRigUnit_SetRelativeTransformForItem::FRigUnit_SetRelativeTransformForItem()
```

AST · строки 18–27

```
19 Инициализирует — : Child(NAME_None, ERigElementType::Bone) , Parent(NAME_None, ERigElementType::Bone) , bParentInitial(false) , Value(FTransform::Identity) , Weight(1.f) , bPropagateToChildren(true) , CachedChild() , CachedParent()
27 Пустое тело функции.
```

<a id="sym-43052"></a>

## FRigUnit_SetRelativeTransformForItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 30 · prototype

```
UE_API bool FRigUnit_SetRelativeTransformForItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0038.md#sym-37999)

<a id="sym-43053"></a>

## FRigUnit_SetRelativeTransformForItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 31 · prototype

```
UE_API bool FRigUnit_SetRelativeTransformForItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0038.md#sym-38000)

<a id="sym-43054"></a>

## FRigUnit_SetRelativeTransformForItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 34 · prototype

```
FRigUnit_SetRelativeTransformForItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43055"></a>

## FRigUnit_SetRelativeTranslationForItem::FRigUnit_SetRelativeTranslationForItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 87 · function

```
FRigUnit_SetRelativeTranslationForItem::FRigUnit_SetRelativeTranslationForItem()
```

AST · строки 87–96

```
88 Инициализирует — : Child(NAME_None, ERigElementType::Bone) , Parent(NAME_None, ERigElementType::Bone) , bParentInitial(false) , Value(FVector::ZeroVector) , Weight(1.f) , bPropagateToChildren(true) , CachedChild() , CachedParent()
96 Пустое тело функции.
```

<a id="sym-43056"></a>

## FRigUnit_SetRelativeTranslationForItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 99 · prototype

```
UE_API bool FRigUnit_SetRelativeTranslationForItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38001)

<a id="sym-43057"></a>

## FRigUnit_SetRelativeTranslationForItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 100 · prototype

```
UE_API bool FRigUnit_SetRelativeTranslationForItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38002)

<a id="sym-43058"></a>

## FRigUnit_SetRelativeTranslationForItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 103 · prototype

```
FRigUnit_SetRelativeTranslationForItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43059"></a>

## FRigUnit_SetRelativeRotationForItem::FRigUnit_SetRelativeRotationForItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 156 · function

```
FRigUnit_SetRelativeRotationForItem::FRigUnit_SetRelativeRotationForItem()
```

AST · строки 156–165

```
157 Инициализирует — : Child(NAME_None, ERigElementType::Bone) , Parent(NAME_None, ERigElementType::Bone) , bParentInitial(false) , Value(FQuat::Identity) , Weight(1.f) , bPropagateToChildren(true) , CachedChild() , CachedParent()
165 Пустое тело функции.
```

<a id="sym-43060"></a>

## FRigUnit_SetRelativeRotationForItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 168 · prototype

```
UE_API bool FRigUnit_SetRelativeRotationForItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38003)

<a id="sym-43061"></a>

## FRigUnit_SetRelativeRotationForItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 169 · prototype

```
UE_API bool FRigUnit_SetRelativeRotationForItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38004)

<a id="sym-43062"></a>

## FRigUnit_SetRelativeRotationForItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetRelativeTransform.h, строка 172 · prototype

```
FRigUnit_SetRelativeRotationForItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43063"></a>

## FRigUnit_SetSpaceInitialTransform::FRigUnit_SetSpaceInitialTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetSpaceInitialTransform.h, строка 19 · function

```
FRigUnit_SetSpaceInitialTransform::FRigUnit_SetSpaceInitialTransform()
```

AST · строки 19–21

```
20 Инициализирует — : Space(ERigVMTransformSpace::GlobalSpace)
21 Пустое тело функции.
```

<a id="sym-43064"></a>

## FRigUnit_SetSpaceInitialTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetSpaceInitialTransform.h, строка 23 · prototype

```
FRigUnit_SetSpaceInitialTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43065"></a>

## FRigUnit_SetSpaceInitialTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetSpaceInitialTransform.h, строка 55 · prototype

```
FRigUnit_SetSpaceInitialTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43066"></a>

## FRigUnit_SetSpaceTransform::FRigUnit_SetSpaceTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetSpaceTransform.h, строка 19 · function

```
FRigUnit_SetSpaceTransform::FRigUnit_SetSpaceTransform()
```

AST · строки 19–23

```
20 Инициализирует — : Weight(1.f) , SpaceType(ERigVMTransformSpace::GlobalSpace) , CachedSpaceIndex(FCachedRigElement())
23 Пустое тело функции.
```

<a id="sym-43067"></a>

## FRigUnit_SetSpaceTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetSpaceTransform.h, строка 25 · prototype

```
FRigUnit_SetSpaceTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43068"></a>

## FRigUnit_SetSpaceTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetSpaceTransform.h, строка 57 · prototype

```
FRigUnit_SetSpaceTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43069"></a>

## FRigUnit_SetTransform::FRigUnit_SetTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 22 · function

```
FRigUnit_SetTransform::FRigUnit_SetTransform()
```

AST · строки 22–30

```
23 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Space(ERigVMTransformSpace::GlobalSpace) , bInitial(false) , Value(FTransform::Identity) , Weight(1.f) , bPropagateToChildren(true) , CachedIndex()
30 Пустое тело функции.
```

<a id="sym-43070"></a>

## FRigUnit_SetTransform::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 32 · prototype

```
UE_API FString FRigUnit_SetTransform::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0039.md#sym-38009)

<a id="sym-43071"></a>

## FRigUnit_SetTransform::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 35 · prototype

```
UE_API bool FRigUnit_SetTransform::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38010)

<a id="sym-43072"></a>

## FRigUnit_SetTransform::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 36 · prototype

```
UE_API bool FRigUnit_SetTransform::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38011)

<a id="sym-43073"></a>

## FRigUnit_SetTransform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 39 · prototype

```
FRigUnit_SetTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43074"></a>

## FRigUnit_SetTranslation::FRigUnit_SetTranslation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 87 · function

```
FRigUnit_SetTranslation::FRigUnit_SetTranslation()
```

AST · строки 87–95

```
88 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Space(ERigVMTransformSpace::GlobalSpace) , bInitial(false) , Value(FVector::ZeroVector) , Weight(1.f) , bPropagateToChildren(true) , CachedIndex()
95 Пустое тело функции.
```

<a id="sym-43075"></a>

## FRigUnit_SetTranslation::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 97 · prototype

```
UE_API FString FRigUnit_SetTranslation::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0039.md#sym-38013)

<a id="sym-43076"></a>

## FRigUnit_SetTranslation::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 100 · prototype

```
UE_API bool FRigUnit_SetTranslation::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38014)

<a id="sym-43077"></a>

## FRigUnit_SetTranslation::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 101 · prototype

```
UE_API bool FRigUnit_SetTranslation::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38015)

<a id="sym-43078"></a>

## FRigUnit_SetTranslation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 104 · prototype

```
FRigUnit_SetTranslation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43079"></a>

## FRigUnit_SetRotation::FRigUnit_SetRotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 152 · function

```
FRigUnit_SetRotation::FRigUnit_SetRotation()
```

AST · строки 152–160

```
153 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Space(ERigVMTransformSpace::GlobalSpace) , bInitial(false) , Value(FQuat::Identity) , Weight(1.f) , bPropagateToChildren(true) , CachedIndex()
160 Пустое тело функции.
```

<a id="sym-43080"></a>

## FRigUnit_SetRotation::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 162 · prototype

```
UE_API FString FRigUnit_SetRotation::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0039.md#sym-38017)

<a id="sym-43081"></a>

## FRigUnit_SetRotation::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 165 · prototype

```
UE_API bool FRigUnit_SetRotation::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38018)

<a id="sym-43082"></a>

## FRigUnit_SetRotation::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 166 · prototype

```
UE_API bool FRigUnit_SetRotation::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38019)

<a id="sym-43083"></a>

## FRigUnit_SetRotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 169 · prototype

```
FRigUnit_SetRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43084"></a>

## FRigUnit_SetScale::FRigUnit_SetScale

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 217 · function

```
FRigUnit_SetScale::FRigUnit_SetScale()
```

AST · строки 217–225

```
218 Инициализирует — : Item(NAME_None, ERigElementType::Bone) , Space(ERigVMTransformSpace::GlobalSpace) , bInitial(false) , Scale(FVector::OneVector) , Weight(1.f) , bPropagateToChildren(true) , CachedIndex()
225 Пустое тело функции.
```

<a id="sym-43085"></a>

## FRigUnit_SetScale::GetUnitLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 227 · prototype

```
FString FRigUnit_SetScale::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0039.md#sym-38021)

<a id="sym-43086"></a>

## FRigUnit_SetScale::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 230 · prototype

```
bool FRigUnit_SetScale::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38022)

<a id="sym-43087"></a>

## FRigUnit_SetScale::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 231 · prototype

```
bool FRigUnit_SetScale::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38023)

<a id="sym-43088"></a>

## FRigUnit_SetScale::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 234 · prototype

```
FRigUnit_SetScale::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43089"></a>

## FRigUnit_SetTransformArray::FRigUnit_SetTransformArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 286 · function

```
FRigUnit_SetTransformArray::FRigUnit_SetTransformArray()
```

AST · строки 286–294

```
287 Инициализирует — : Items() , Space(ERigVMTransformSpace::GlobalSpace) , bInitial(false) , Transforms() , Weight(1.f) , bPropagateToChildren(true) , CachedIndex()
294 Пустое тело функции.
```

<a id="sym-43090"></a>

## FRigUnit_SetTransformArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 296 · prototype

```
FRigUnit_SetTransformArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43091"></a>

## FRigUnit_SetTransformArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 335 · prototype

```
FRigUnit_SetTransformArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43092"></a>

## FRigUnit_SetTransformItemArray::FRigUnit_SetTransformItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 351 · function

```
FRigUnit_SetTransformItemArray::FRigUnit_SetTransformItemArray()
```

AST · строки 351–359

```
352 Инициализирует — : Items() , Space(ERigVMTransformSpace::GlobalSpace) , bInitial(false) , Transforms() , Weight(1.f) , bPropagateToChildren(true) , CachedIndex()
359 Пустое тело функции.
```

<a id="sym-43093"></a>

## FRigUnit_SetTransformItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_SetTransform.h, строка 361 · prototype

```
FRigUnit_SetTransformItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43094"></a>

## FRigUnit_UnsetCurveValue::FRigUnit_UnsetCurveValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_UnsetCurveValue.h, строка 17 · function

```
FRigUnit_UnsetCurveValue::FRigUnit_UnsetCurveValue()
```

AST · строки 17–19

```
18 Инициализирует — : CachedCurveIndex(FCachedRigElement())
19 Пустое тело функции.
```

<a id="sym-43095"></a>

## FRigUnit_UnsetCurveValue::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_UnsetCurveValue.h, строка 21 · prototype

```
FRigUnit_UnsetCurveValue::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43096"></a>

## FRigUnit_ToWorldSpace_Transform::FRigUnit_ToWorldSpace_Transform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 18 · function

```
FRigUnit_ToWorldSpace_Transform::FRigUnit_ToWorldSpace_Transform()
```

AST · строки 18–21

```
19 Инициализирует — : Value(FTransform::Identity) , World(FTransform::Identity)
21 Пустое тело функции.
```

<a id="sym-43097"></a>

## FRigUnit_ToWorldSpace_Transform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 23 · prototype

```
FRigUnit_ToWorldSpace_Transform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43098"></a>

## FRigUnit_ToRigSpace_Transform::FRigUnit_ToRigSpace_Transform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 47 · function

```
FRigUnit_ToRigSpace_Transform::FRigUnit_ToRigSpace_Transform()
```

AST · строки 47–50

```
48 Инициализирует — : Value(FTransform::Identity) , Global(FTransform::Identity)
50 Пустое тело функции.
```

<a id="sym-43099"></a>

## FRigUnit_ToRigSpace_Transform::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 52 · prototype

```
FRigUnit_ToRigSpace_Transform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43100"></a>

## FRigUnit_ToWorldSpace_Location::FRigUnit_ToWorldSpace_Location

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 76 · function

```
FRigUnit_ToWorldSpace_Location::FRigUnit_ToWorldSpace_Location()
```

AST · строки 76–79

```
77 Инициализирует — : Value(FVector::ZeroVector) , World(FVector::ZeroVector)
79 Пустое тело функции.
```

<a id="sym-43101"></a>

## FRigUnit_ToWorldSpace_Location::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 81 · prototype

```
FRigUnit_ToWorldSpace_Location::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43102"></a>

## FRigUnit_ToRigSpace_Location::FRigUnit_ToRigSpace_Location

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 105 · function

```
FRigUnit_ToRigSpace_Location::FRigUnit_ToRigSpace_Location()
```

AST · строки 105–108

```
106 Инициализирует — : Value(FVector::ZeroVector) , Global(FVector::ZeroVector)
108 Пустое тело функции.
```

<a id="sym-43103"></a>

## FRigUnit_ToRigSpace_Location::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 110 · prototype

```
FRigUnit_ToRigSpace_Location::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43104"></a>

## FRigUnit_ToWorldSpace_Rotation::FRigUnit_ToWorldSpace_Rotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 134 · function

```
FRigUnit_ToWorldSpace_Rotation::FRigUnit_ToWorldSpace_Rotation()
```

AST · строки 134–137

```
135 Инициализирует — : Value(FQuat::Identity) , World(FQuat::Identity)
137 Пустое тело функции.
```

<a id="sym-43105"></a>

## FRigUnit_ToWorldSpace_Rotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 139 · prototype

```
FRigUnit_ToWorldSpace_Rotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43106"></a>

## FRigUnit_ToRigSpace_Rotation::FRigUnit_ToRigSpace_Rotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 163 · function

```
FRigUnit_ToRigSpace_Rotation::FRigUnit_ToRigSpace_Rotation()
```

AST · строки 163–166

```
164 Инициализирует — : Value(FQuat::Identity) , Global(FQuat::Identity)
166 Пустое тело функции.
```

<a id="sym-43107"></a>

## FRigUnit_ToRigSpace_Rotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Hierarchy/RigUnit_WorldSpace.h, строка 168 · prototype

```
FRigUnit_ToRigSpace_Rotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43108"></a>

## FRigUnit_BoneHarmonics_BoneTarget::FRigUnit_BoneHarmonics_BoneTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.h, строка 16 · function

```
FRigUnit_BoneHarmonics_BoneTarget::FRigUnit_BoneHarmonics_BoneTarget()
```

AST · строки 16–20

```
18 Записывает в Bone значение NAME_None
19 Записывает в Ratio значение 0.f
```

<a id="sym-43109"></a>

## FRigUnit_Harmonics_TargetItem::FRigUnit_Harmonics_TargetItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.h, строка 41 · function

```
FRigUnit_Harmonics_TargetItem::FRigUnit_Harmonics_TargetItem()
```

AST · строки 41–45

```
43 Записывает в Item значение FRigElementKey(NAME_None, ERigElementType::Bone)
44 Записывает в Ratio значение 0.f
```

<a id="sym-43110"></a>

## FRigUnit_BoneHarmonics_WorkData::FRigUnit_BoneHarmonics_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.h, строка 66 · function

```
FRigUnit_BoneHarmonics_WorkData::FRigUnit_BoneHarmonics_WorkData()
```

Выполняет присваивание WaveTime из FVector::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в WaveTime значение FVector::ZeroVector
```

<a id="sym-43111"></a>

## FRigUnit_BoneHarmonics::FRigUnit_BoneHarmonics

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.h, строка 86 · function

```
FRigUnit_BoneHarmonics::FRigUnit_BoneHarmonics()
```

AST · строки 86–98

```
88 Записывает в WaveSpeed значение FVector::OneVector
89 Записывает в WaveAmplitude значение FVector(0.0f, 70.f, 0.f)
90 Записывает в WaveFrequency значение FVector(1.f, 0.6f, 0.8f)
91 Записывает в WaveOffset значение FVector(0.f, 1.f, 2.f)
92 Записывает в WaveNoise значение FVector::ZeroVector
93 Записывает в WaveEase значение ERigVMAnimEasingType::Linear
94 Записывает в WaveMinimum значение 0.5f
95 Записывает в WaveMaximum значение 1.f
96 Записывает в RotationOrder значение EEulerRotationOrder::YZX
97 Записывает в bPropagateToChildren значение true
```

<a id="sym-43112"></a>

## FRigUnit_BoneHarmonics::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.h, строка 100 · prototype

```
FRigUnit_BoneHarmonics::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43113"></a>

## FRigUnit_BoneHarmonics::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.h, строка 146 · prototype

```
FRigUnit_BoneHarmonics::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43114"></a>

## FRigUnit_ItemHarmonics::FRigUnit_ItemHarmonics

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.h, строка 158 · function

```
FRigUnit_ItemHarmonics::FRigUnit_ItemHarmonics()
```

AST · строки 158–169

```
160 Записывает в WaveSpeed значение FVector::OneVector
161 Записывает в WaveAmplitude значение FVector(0.0f, 70.f, 0.f)
162 Записывает в WaveFrequency значение FVector(1.f, 0.6f, 0.8f)
163 Записывает в WaveOffset значение FVector(0.f, 1.f, 2.f)
164 Записывает в WaveNoise значение FVector::ZeroVector
165 Записывает в WaveEase значение ERigVMAnimEasingType::Linear
166 Записывает в WaveMinimum значение 0.5f
167 Записывает в WaveMaximum значение 1.f
168 Записывает в RotationOrder значение EEulerRotationOrder::YZX
```

<a id="sym-43115"></a>

## FRigUnit_ItemHarmonics::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_BoneHarmonics.h, строка 171 · prototype

```
FRigUnit_ItemHarmonics::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43116"></a>

## FRigUnit_ChainHarmonics_Reach::FRigUnit_ChainHarmonics_Reach

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.h, строка 17 · function

```
FRigUnit_ChainHarmonics_Reach::FRigUnit_ChainHarmonics_Reach()
```

AST · строки 17–25

```
19 Записывает в bEnabled значение true
20 Записывает в ReachTarget значение FVector::ZeroVector
21 Записывает в ReachAxis значение FVector(1.f, 0.f, 0.f)
22 Записывает в ReachMinimum значение 0.0f
23 Записывает в ReachMaximum значение 0.0f
24 Записывает в ReachEase значение ERigVMAnimEasingType::Linear
```

<a id="sym-43117"></a>

## FRigUnit_ChainHarmonics_Wave::FRigUnit_ChainHarmonics_Wave

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.h, строка 51 · function

```
FRigUnit_ChainHarmonics_Wave::FRigUnit_ChainHarmonics_Wave()
```

AST · строки 51–61

```
53 Записывает в bEnabled значение true
54 Записывает в WaveAmplitude значение FVector(0.0f, 1.f, 0.f)
55 Записывает в WaveFrequency значение FVector(1.f, 0.6f, 0.8f)
56 Записывает в WaveOffset значение FVector(0.f, 1.f, 2.f)
57 Записывает в WaveNoise значение FVector::ZeroVector
58 Записывает в WaveMinimum значение 0.f
59 Записывает в WaveMaximum значение 1.f
60 Записывает в WaveEase значение ERigVMAnimEasingType::Linear
```

<a id="sym-43118"></a>

## FRigUnit_ChainHarmonics_Pendulum::FRigUnit_ChainHarmonics_Pendulum

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.h, строка 93 · function

```
FRigUnit_ChainHarmonics_Pendulum::FRigUnit_ChainHarmonics_Pendulum()
```

AST · строки 93–106

```
95 Записывает в bEnabled значение true
96 Записывает в PendulumStiffness значение 2.0f
97 Записывает в PendulumGravity значение FVector::ZeroVector
98 Записывает в PendulumBlend значение 0.75f
99 Записывает в PendulumDrag значение 0.98f
100 Записывает в PendulumMinimum значение 0.0f
101 Записывает в PendulumMaximum значение 0.1f
102 Записывает в PendulumEase значение ERigVMAnimEasingType::Linear
103 Записывает в UnwindAxis значение FVector(0.f, 1.f, 0.f)
104 Записывает в UnwindMinimum значение 0.2f
105 Записывает в UnwindMaximum значение 0.05f
```

<a id="sym-43119"></a>

## FRigUnit_ChainHarmonics_WorkData::FRigUnit_ChainHarmonics_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.h, строка 147 · function

```
FRigUnit_ChainHarmonics_WorkData::FRigUnit_ChainHarmonics_WorkData()
```

Выполняет присваивание Time из FVector::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в Time значение FVector::ZeroVector
```

<a id="sym-43120"></a>

## FRigUnit_ChainHarmonics::FRigUnit_ChainHarmonics

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.h, строка 185 · function

```
FRigUnit_ChainHarmonics::FRigUnit_ChainHarmonics()
```

AST · строки 185–200

```
187 Записывает в ChainRoot значение NAME_None
188 Записывает в Speed значение FVector::OneVector
190 Записывает в Reach.bEnabled значение false
191 Записывает в Wave.bEnabled значение true
192 Записывает в Pendulum.bEnabled значение false
194 Записывает в WaveCurve значение FRuntimeFloatCurve()
195 Вызывает WaveCurve.GetRichCurve()->AddKey(0.f, 0.f)
196 Вызывает WaveCurve.GetRichCurve()->AddKey(1.f, 1.f)
198 Записывает в bDrawDebug значение true
199 Записывает в DrawWorldOffset значение FTransform::Identity
```

<a id="sym-43121"></a>

## FRigUnit_ChainHarmonics::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.h, строка 202 · prototype

```
FRigUnit_ChainHarmonics::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43122"></a>

## FRigUnit_ChainHarmonics::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.h, строка 232 · prototype

```
FRigUnit_ChainHarmonics::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43123"></a>

## FRigUnit_ChainHarmonicsPerItem::FRigUnit_ChainHarmonicsPerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.h, строка 244 · function

```
FRigUnit_ChainHarmonicsPerItem::FRigUnit_ChainHarmonicsPerItem()
```

AST · строки 244–259

```
246 Записывает в ChainRoot значение FRigElementKey(NAME_None, ERigElementType::Bone)
247 Записывает в Speed значение FVector::OneVector
249 Записывает в Reach.bEnabled значение false
250 Записывает в Wave.bEnabled значение true
251 Записывает в Pendulum.bEnabled значение false
253 Записывает в WaveCurve значение FRuntimeFloatCurve()
254 Вызывает WaveCurve.GetRichCurve()->AddKey(0.f, 0.f)
255 Вызывает WaveCurve.GetRichCurve()->AddKey(1.f, 1.f)
257 Записывает в bDrawDebug значение true
258 Записывает в DrawWorldOffset значение FTransform::Identity
```

<a id="sym-43124"></a>

## FRigUnit_ChainHarmonicsPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Harmonics/RigUnit_ChainHarmonics.h, строка 261 · prototype

```
FRigUnit_ChainHarmonicsPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43125"></a>

## FRigUnit_AimBone_Target::FRigUnit_AimBone_Target

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 18 · function

```
FRigUnit_AimBone_Target::FRigUnit_AimBone_Target()
```

AST · строки 18–25

```
20 Записывает в Weight значение 1.f
21 Записывает в Axis значение FVector(1.f, 0.f, 0.f)
22 Записывает в Target значение FVector(1.f, 0.f, 0.f)
23 Записывает в Kind значение EControlRigVectorKind::Location
24 Записывает в Space значение NAME_None
```

<a id="sym-43126"></a>

## FRigUnit_AimItem_Target::FRigUnit_AimItem_Target

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 63 · function

```
FRigUnit_AimItem_Target::FRigUnit_AimItem_Target()
```

AST · строки 63–70

```
65 Записывает в Weight значение 1.f
66 Записывает в Axis значение FVector(1.f, 0.f, 0.f)
67 Записывает в Target значение FVector(1.f, 0.f, 0.f)
68 Записывает в Kind значение EControlRigVectorKind::Location
69 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::Bone)
```

<a id="sym-43127"></a>

## FRigUnit_AimBone_DebugSettings::FRigUnit_AimBone_DebugSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 108 · function

```
FRigUnit_AimBone_DebugSettings::FRigUnit_AimBone_DebugSettings()
```

AST · строки 108–113

```
110 Записывает в bEnabled значение false
111 Записывает в Scale значение 10.f
112 Записывает в WorldOffset значение FTransform::Identity
```

<a id="sym-43128"></a>

## FRigUnit_AimBoneMath::FRigUnit_AimBoneMath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 143 · function

```
FRigUnit_AimBoneMath::FRigUnit_AimBoneMath()
```

AST · строки 143–155

```
145 Записывает в InputTransform значение FTransform::Identity
146 Записывает в Primary значение FRigUnit_AimItem_Target()
147 Записывает в Secondary значение FRigUnit_AimItem_Target()
148 Записывает в Primary.Axis значение FVector(1.f, 0.f, 0.f)
149 Записывает в Secondary.Axis значение FVector(0.f, 0.f, 1.f)
150 Записывает в Weight значение 1.f
151 Записывает в DebugSettings значение FRigUnit_AimBone_DebugSettings()
152 Записывает в PrimaryCachedSpace значение FCachedRigElement()
153 Записывает в SecondaryCachedSpace значение FCachedRigElement()
154 Записывает в bIsInitialized значение false
```

<a id="sym-43129"></a>

## FRigUnit_AimBoneMath::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 157 · prototype

```
FRigUnit_AimBoneMath::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43130"></a>

## FRigUnit_AimBone::FRigUnit_AimBone

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 213 · function

```
FRigUnit_AimBone::FRigUnit_AimBone()
```

AST · строки 213–227

```
215 Записывает в Bone значение NAME_None
216 Записывает в Primary значение FRigUnit_AimBone_Target()
217 Записывает в Secondary значение FRigUnit_AimBone_Target()
218 Записывает в Primary.Axis значение FVector(1.f, 0.f, 0.f)
219 Записывает в Secondary.Axis значение FVector(0.f, 0.f, 1.f)
220 Записывает в Weight значение 1.f
221 Записывает в bPropagateToChildren значение true
222 Записывает в DebugSettings значение FRigUnit_AimBone_DebugSettings()
223 Записывает в CachedBoneIndex значение FCachedRigElement()
224 Записывает в PrimaryCachedSpace значение FCachedRigElement()
225 Записывает в SecondaryCachedSpace значение FCachedRigElement()
226 Записывает в bIsInitialized значение false
```

<a id="sym-43131"></a>

## FRigUnit_AimBone::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 229 · prototype

```
FRigUnit_AimBone::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43132"></a>

## FRigUnit_AimBone::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 280 · prototype

```
FRigUnit_AimBone::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43133"></a>

## FRigUnit_AimItem::FRigUnit_AimItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 292 · function

```
FRigUnit_AimItem::FRigUnit_AimItem()
```

AST · строки 292–305

```
294 Записывает в Item значение FRigElementKey(NAME_None, ERigElementType::Bone)
295 Записывает в Primary значение FRigUnit_AimItem_Target()
296 Записывает в Secondary значение FRigUnit_AimItem_Target()
297 Записывает в Primary.Axis значение FVector(1.f, 0.f, 0.f)
298 Записывает в Secondary.Axis значение FVector(0.f, 0.f, 1.f)
299 Записывает в Weight значение 1.f
300 Записывает в DebugSettings значение FRigUnit_AimBone_DebugSettings()
301 Записывает в CachedItem значение FCachedRigElement()
302 Записывает в PrimaryCachedSpace значение FCachedRigElement()
303 Записывает в SecondaryCachedSpace значение FCachedRigElement()
304 Записывает в bIsInitialized значение false
```

<a id="sym-43134"></a>

## FRigUnit_AimItem::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 308 · prototype

```
UE_API bool FRigUnit_AimItem::GetDirectManipulationTargets(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,URigHierarchy * InHierarchy,TArray<FRigDirectManipulationTarget> & InOutTargets,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38045)

<a id="sym-43135"></a>

## FRigUnit_AimItem::GetPinsForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 309 · prototype

```
UE_API TArray<const URigVMPin * > FRigUnit_AimItem::GetPinsForDirectManipulation(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38046)

<a id="sym-43136"></a>

## FRigUnit_AimItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 310 · prototype

```
UE_API bool FRigUnit_AimItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38047)

<a id="sym-43137"></a>

## FRigUnit_AimItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 311 · prototype

```
UE_API bool FRigUnit_AimItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38048)

<a id="sym-43138"></a>

## FRigUnit_AimItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 314 · prototype

```
FRigUnit_AimItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43139"></a>

## FRigUnit_AimConstraint_WorldUp::FRigUnit_AimConstraint_WorldUp

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 364 · function

```
FRigUnit_AimConstraint_WorldUp::FRigUnit_AimConstraint_WorldUp()
```

AST · строки 364–369

```
366 Записывает в Target значение FVector(0.f, 0.f, 1.f)
367 Записывает в Kind значение EControlRigVectorKind::Direction
368 Записывает в Space значение FRigElementKey(NAME_None, ERigElementType::None)
```

<a id="sym-43140"></a>

## FRigUnit_AimConstraint_AdvancedSettings::FRigUnit_AimConstraint_AdvancedSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 396 · function

```
FRigUnit_AimConstraint_AdvancedSettings::FRigUnit_AimConstraint_AdvancedSettings()
```

AST · строки 396–398

```
397 Инициализирует — :RotationOrderForFilter(EEulerRotationOrder::XZY)
398 Пустое тело функции.
```

<a id="sym-43141"></a>

## FRigUnit_AimConstraintLocalSpaceOffset::FRigUnit_AimConstraintLocalSpaceOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 422 · function

```
FRigUnit_AimConstraintLocalSpaceOffset::FRigUnit_AimConstraintLocalSpaceOffset()
```

AST · строки 422–434

```
423 Инициализирует — : Child(FRigElementKey()) , bMaintainOffset(true) , Filter(FFilterOptionPerAxis()) , AimAxis(FVector(1.0f,0.0f,0.0f)) , UpAxis(FVector(0.0f,0.0f,1.0f)) , WorldUp(FRigUnit_AimConstraint_WorldUp()) , AdvancedSettings(FRigUnit_AimConstraint_AdvancedSettings()) , Weight(1.0f) , bIsInitialized(false)
433 Вызывает Parents.Add(FConstraintParent())
```

<a id="sym-43142"></a>

## FRigUnit_AimConstraintLocalSpaceOffset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_AimBone.h, строка 436 · prototype

```
FRigUnit_AimConstraintLocalSpaceOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43143"></a>

## FRigUnit_CCDIK_RotationLimit::FRigUnit_CCDIK_RotationLimit

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 16 · function

```
FRigUnit_CCDIK_RotationLimit::FRigUnit_CCDIK_RotationLimit()
```

AST · строки 16–20

```
18 Записывает в Bone значение NAME_None
19 Записывает в Limit значение 30.f
```

<a id="sym-43144"></a>

## FRigUnit_CCDIK_RotationLimitPerItem::FRigUnit_CCDIK_RotationLimitPerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 40 · function

```
FRigUnit_CCDIK_RotationLimitPerItem::FRigUnit_CCDIK_RotationLimitPerItem()
```

AST · строки 40–44

```
42 Записывает в Item значение FRigElementKey(NAME_None, ERigElementType::Bone)
43 Записывает в Limit значение 30.f
```

<a id="sym-43145"></a>

## FRigUnit_CCDIK_WorkData::FRigUnit_CCDIK_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 64 · function

```
FRigUnit_CCDIK_WorkData::FRigUnit_CCDIK_WorkData()
```

AST · строки 64–67

```
66 Записывает в CachedEffector значение FCachedRigElement()
```

<a id="sym-43146"></a>

## FRigUnit_CCDIK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 95 · prototype

```
FRigUnit_CCDIK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43147"></a>

## FRigUnit_CCDIK::FRigUnit_CCDIK

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 98 · function

```
FRigUnit_CCDIK::FRigUnit_CCDIK()
```

AST · строки 98–107

```
100 Записывает в EffectorTransform значение FTransform::Identity
101 Записывает в Precision значение 1.f
102 Записывает в Weight значение 1.f
103 Записывает в MaxIterations значение 10
104 Записывает в bStartFromTail значение true
105 Записывает в bPropagateToChildren значение true
106 Записывает в BaseRotationLimit значение 30.f
```

<a id="sym-43148"></a>

## FRigUnit_CCDIK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 174 · prototype

```
FRigUnit_CCDIK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43149"></a>

## FRigUnit_CCDIKPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 188 · prototype

```
FRigUnit_CCDIKPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43150"></a>

## FRigUnit_CCDIKPerItem::FRigUnit_CCDIKPerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 191 · function

```
FRigUnit_CCDIKPerItem::FRigUnit_CCDIKPerItem()
```

AST · строки 191–200

```
193 Записывает в EffectorTransform значение FTransform::Identity
194 Записывает в Precision значение 1.f
195 Записывает в Weight значение 1.f
196 Записывает в MaxIterations значение 10
197 Записывает в bStartFromTail значение true
198 Записывает в bPropagateToChildren значение true
199 Записывает в BaseRotationLimit значение 30.f
```

<a id="sym-43151"></a>

## FRigUnit_CCDIKPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 261 · prototype

```
FRigUnit_CCDIKPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43152"></a>

## FRigUnit_CCDIKItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 275 · prototype

```
FRigUnit_CCDIKItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43153"></a>

## FRigUnit_CCDIKItemArray::FRigUnit_CCDIKItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_CCDIK.h, строка 278 · function

```
FRigUnit_CCDIKItemArray::FRigUnit_CCDIKItemArray()
```

AST · строки 278–287

```
280 Записывает в EffectorTransform значение FTransform::Identity
281 Записывает в Precision значение 1.f
282 Записывает в Weight значение 1.f
283 Записывает в MaxIterations значение 10
284 Записывает в bStartFromTail значение true
285 Записывает в bPropagateToChildren значение true
286 Записывает в BaseRotationLimit значение 30.f
```

<a id="sym-43154"></a>

## FRigUnit_ChainInfo_Segment::FRigUnit_ChainInfo_Segment

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ChainInfo.h, строка 14 · function

```
FRigUnit_ChainInfo_Segment::FRigUnit_ChainInfo_Segment()
```

AST · строки 14–23

```
15 Инициализирует — :StartItem(FCachedRigElement()) ,StartItemIndex(0) ,EndItem(FCachedRigElement()) ,EndItemIndex(0) ,InitialLength(0.f) ,InitialCumLength(0.f) ,Length(0.f) ,CumLength(0.f)
23 Пустое тело функции.
```

<a id="sym-43155"></a>

## FRigUnit_ChainInfo_SegmentInfo::FRigUnit_ChainInfo_SegmentInfo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ChainInfo.h, строка 79 · function

```
FRigUnit_ChainInfo_SegmentInfo::FRigUnit_ChainInfo_SegmentInfo()
```

AST · строки 79–89

```
80 Инициализирует — :SegmentIndex(0) ,SegmentLength(0.f) ,SegmentParam(0.f) ,SegmentParamLength(0.f) ,SegmentStartItem(NAME_None, ERigElementType::Bone) ,SegmentStartItemIndex(0) ,SegmentEndItem(NAME_None, ERigElementType::Bone) ,SegmentEndItemIndex(0) ,SegmentStretchFactor(1.f)
89 Пустое тело функции.
```

<a id="sym-43156"></a>

## FRigUnit_ChainInfo::FRigUnit_ChainInfo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ChainInfo.h, строка 154 · function

```
FRigUnit_ChainInfo::FRigUnit_ChainInfo()
```

AST · строки 154–165

```
155 Инициализирует — :Param(0.f) ,bCalculateStretch(true) ,bInitial(false) ,bDebug(false) ,DebugScale(1.f) ,InterpolatedTransform(FTransform::Identity) ,ChainLength(0.f) ,ParamLength(0.f) ,ChainStretchFactor(1.f) ,SegmentInfo(FRigUnit_ChainInfo_SegmentInfo())
165 Пустое тело функции.
```

<a id="sym-43157"></a>

## FRigUnit_ChainInfo::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ChainInfo.h, строка 167 · prototype

```
FRigUnit_ChainInfo::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43158"></a>

## FRigUnit_DistributeRotation_Rotation::FRigUnit_DistributeRotation_Rotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.h, строка 16 · function

```
FRigUnit_DistributeRotation_Rotation::FRigUnit_DistributeRotation_Rotation()
```

AST · строки 16–20

```
18 Записывает в Rotation значение FQuat::Identity
19 Записывает в Ratio значение 0.f
```

<a id="sym-43159"></a>

## FRigUnit_DistributeRotation::FRigUnit_DistributeRotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.h, строка 66 · function

```
FRigUnit_DistributeRotation::FRigUnit_DistributeRotation()
```

AST · строки 66–72

```
68 Записывает в StartBone значение EndBone = NAME_None
69 Записывает в RotationEaseType значение ERigVMAnimEasingType::Linear
70 Записывает в Weight значение 1.f
71 Записывает в bPropagateToChildren значение true
```

<a id="sym-43160"></a>

## FRigUnit_DistributeRotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.h, строка 74 · prototype

```
FRigUnit_DistributeRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43161"></a>

## FRigUnit_DistributeRotation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.h, строка 118 · prototype

```
FRigUnit_DistributeRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43162"></a>

## FRigUnit_DistributeRotationForCollection::FRigUnit_DistributeRotationForCollection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.h, строка 132 · function

```
FRigUnit_DistributeRotationForCollection::FRigUnit_DistributeRotationForCollection()
```

AST · строки 132–136

```
134 Записывает в RotationEaseType значение ERigVMAnimEasingType::Linear
135 Записывает в Weight значение 1.f
```

<a id="sym-43163"></a>

## FRigUnit_DistributeRotationForCollection::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.h, строка 138 · prototype

```
FRigUnit_DistributeRotationForCollection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43164"></a>

## FRigUnit_DistributeRotationForCollection::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.h, строка 168 · prototype

```
FRigUnit_DistributeRotationForCollection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43165"></a>

## FRigUnit_DistributeRotationForItemArray::FRigUnit_DistributeRotationForItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.h, строка 182 · function

```
FRigUnit_DistributeRotationForItemArray::FRigUnit_DistributeRotationForItemArray()
```

AST · строки 182–186

```
184 Записывает в RotationEaseType значение ERigVMAnimEasingType::Linear
185 Записывает в Weight значение 1.f
```

<a id="sym-43166"></a>

## FRigUnit_DistributeRotationForItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_DistributeRotation.h, строка 188 · prototype

```
FRigUnit_DistributeRotationForItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43167"></a>

## FRigUnit_FABRIK_WorkData::FRigUnit_FABRIK_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FABRIK.h, строка 16 · function

```
FRigUnit_FABRIK_WorkData::FRigUnit_FABRIK_WorkData()
```

AST · строки 16–19

```
18 Записывает в CachedEffector значение FCachedRigElement()
```

<a id="sym-43168"></a>

## FRigUnit_FABRIK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FABRIK.h, строка 41 · prototype

```
FRigUnit_FABRIK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43169"></a>

## FRigUnit_FABRIK::FRigUnit_FABRIK

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FABRIK.h, строка 44 · function

```
FRigUnit_FABRIK::FRigUnit_FABRIK()
```

AST · строки 44–52

```
46 Записывает в Precision значение 1.f
47 Записывает в Weight значение 1.f
48 Записывает в MaxIterations значение 10
49 Записывает в EffectorTransform значение FTransform::Identity
50 Записывает в bPropagateToChildren значение true
51 Записывает в bSetEffectorTransform значение true
```

<a id="sym-43170"></a>

## FRigUnit_FABRIK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FABRIK.h, строка 107 · prototype

```
FRigUnit_FABRIK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43171"></a>

## FRigUnit_FABRIKPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FABRIK.h, строка 121 · prototype

```
FRigUnit_FABRIKPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43172"></a>

## FRigUnit_FABRIKPerItem::FRigUnit_FABRIKPerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FABRIK.h, строка 124 · function

```
FRigUnit_FABRIKPerItem::FRigUnit_FABRIKPerItem()
```

AST · строки 124–132

```
126 Записывает в Precision значение 1.f
127 Записывает в Weight значение 1.f
128 Записывает в bPropagateToChildren значение true
129 Записывает в MaxIterations значение 10
130 Записывает в EffectorTransform значение FTransform::Identity
131 Записывает в bSetEffectorTransform значение true
```

<a id="sym-43173"></a>

## FRigUnit_FABRIKPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FABRIK.h, строка 181 · prototype

```
FRigUnit_FABRIKPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43174"></a>

## FRigUnit_FABRIKItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FABRIK.h, строка 195 · prototype

```
FRigUnit_FABRIKItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43175"></a>

## FRigUnit_FABRIKItemArray::FRigUnit_FABRIKItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FABRIK.h, строка 198 · function

```
FRigUnit_FABRIKItemArray::FRigUnit_FABRIKItemArray()
```

AST · строки 198–206

```
200 Записывает в Precision значение 1.f
201 Записывает в Weight значение 1.f
202 Записывает в bPropagateToChildren значение true
203 Записывает в MaxIterations значение 10
204 Записывает в EffectorTransform значение FTransform::Identity
205 Записывает в bSetEffectorTransform значение true
```

<a id="sym-43176"></a>

## FRigUnit_FitChainToCurve_Rotation::FRigUnit_FitChainToCurve_Rotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 23 · function

```
FRigUnit_FitChainToCurve_Rotation::FRigUnit_FitChainToCurve_Rotation()
```

AST · строки 23–27

```
25 Записывает в Rotation значение FQuat::Identity
26 Записывает в Ratio значение 0.f
```

<a id="sym-43177"></a>

## FRigUnit_FitChainToCurve_DebugSettings::FRigUnit_FitChainToCurve_DebugSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 47 · function

```
FRigUnit_FitChainToCurve_DebugSettings::FRigUnit_FitChainToCurve_DebugSettings()
```

AST · строки 47–54

```
49 Записывает в bEnabled значение false
50 Записывает в Scale значение 1.f
51 Записывает в CurveColor значение FLinearColor::Yellow
52 Записывает в SegmentsColor значение FLinearColor::Red
53 Записывает в WorldOffset значение FTransform::Identity
```

<a id="sym-43178"></a>

## FRigUnit_FitChainToCurve_WorkData::FRigUnit_FitChainToCurve_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 92 · function

```
FRigUnit_FitChainToCurve_WorkData::FRigUnit_FitChainToCurve_WorkData()
```

AST · строки 92–95

```
94 Записывает в ChainLength значение 0.f
```

<a id="sym-43179"></a>

## FRigUnit_FitChainToCurve::FRigUnit_FitChainToCurve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 137 · function

```
FRigUnit_FitChainToCurve::FRigUnit_FitChainToCurve()
```

AST · строки 137–152

```
139 Записывает в StartBone значение EndBone = NAME_None
140 Записывает в Bezier значение FRigVMFourPointBezier()
141 Записывает в Alignment значение EControlRigCurveAlignment::Stretched
142 Записывает в Minimum значение 0.f
143 Записывает в Maximum значение 1.f
144 Записывает в SamplingPrecision значение 12
145 Записывает в PrimaryAxis значение FVector(1.f, 0.f, 0.f)
146 Записывает в SecondaryAxis значение FVector(0.f, 0.f, 0.f)
147 Записывает в PoleVectorPosition значение FVector::ZeroVector
148 Записывает в RotationEaseType значение ERigVMAnimEasingType::Linear
149 Записывает в Weight значение 1.f
150 Записывает в bPropagateToChildren значение true
151 Записывает в DebugSettings значение FRigUnit_FitChainToCurve_DebugSettings()
```

<a id="sym-43180"></a>

## FRigUnit_FitChainToCurve::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 154 · prototype

```
FRigUnit_FitChainToCurve::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43181"></a>

## FRigUnit_FitChainToCurve::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 251 · prototype

```
FRigUnit_FitChainToCurve::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43182"></a>

## FRigUnit_FitChainToCurvePerItem::FRigUnit_FitChainToCurvePerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 264 · function

```
FRigUnit_FitChainToCurvePerItem::FRigUnit_FitChainToCurvePerItem()
```

AST · строки 264–278

```
266 Записывает в Bezier значение FRigVMFourPointBezier()
267 Записывает в Alignment значение EControlRigCurveAlignment::Stretched
268 Записывает в Minimum значение 0.f
269 Записывает в Maximum значение 1.f
270 Записывает в SamplingPrecision значение 12
271 Записывает в PrimaryAxis значение FVector(1.f, 0.f, 0.f)
272 Записывает в SecondaryAxis значение FVector(0.f, 0.f, 0.f)
273 Записывает в PoleVectorPosition значение FVector::ZeroVector
274 Записывает в RotationEaseType значение ERigVMAnimEasingType::Linear
275 Записывает в Weight значение 1.f
276 Записывает в bPropagateToChildren значение true
277 Записывает в DebugSettings значение FRigUnit_FitChainToCurve_DebugSettings()
```

<a id="sym-43183"></a>

## FRigUnit_FitChainToCurvePerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 280 · prototype

```
FRigUnit_FitChainToCurvePerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43184"></a>

## FRigUnit_FitChainToCurvePerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 371 · prototype

```
FRigUnit_FitChainToCurvePerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43185"></a>

## FRigUnit_FitChainToCurveItemArray::FRigUnit_FitChainToCurveItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 384 · function

```
FRigUnit_FitChainToCurveItemArray::FRigUnit_FitChainToCurveItemArray()
```

AST · строки 384–398

```
386 Записывает в Bezier значение FRigVMFourPointBezier()
387 Записывает в Alignment значение EControlRigCurveAlignment::Stretched
388 Записывает в Minimum значение 0.f
389 Записывает в Maximum значение 1.f
390 Записывает в SamplingPrecision значение 12
391 Записывает в PrimaryAxis значение FVector(1.f, 0.f, 0.f)
392 Записывает в SecondaryAxis значение FVector(0.f, 0.f, 0.f)
393 Записывает в PoleVectorPosition значение FVector::ZeroVector
394 Записывает в RotationEaseType значение ERigVMAnimEasingType::Linear
395 Записывает в Weight значение 1.f
396 Записывает в bPropagateToChildren значение true
397 Записывает в DebugSettings значение FRigUnit_FitChainToCurve_DebugSettings()
```

<a id="sym-43186"></a>

## FRigUnit_FitChainToCurveItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 400 · prototype

```
FRigUnit_FitChainToCurveItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43187"></a>

## FRigUnit_FitChainToCurveItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_FitChainToCurve.h, строка 491 · prototype

```
FRigUnit_FitChainToCurveItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43188"></a>

## FRigUnit_ModifyBoneTransforms_PerBone::FRigUnit_ModifyBoneTransforms_PerBone

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyBoneTransforms.h, строка 17 · function

```
FRigUnit_ModifyBoneTransforms_PerBone::FRigUnit_ModifyBoneTransforms_PerBone()
```

AST · строки 17–20

```
18 Инициализирует — : Bone(NAME_None)
19 Пустое тело функции.
```

<a id="sym-43189"></a>

## FRigUnit_ModifyBoneTransforms::FRigUnit_ModifyBoneTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyBoneTransforms.h, строка 49 · function

```
FRigUnit_ModifyBoneTransforms::FRigUnit_ModifyBoneTransforms()
```

AST · строки 49–56

```
50 Инициализирует — : Weight(1.f) , WeightMinimum(0.f) , WeightMaximum(1.f) , Mode(EControlRigModifyBoneMode::AdditiveLocal)
55 Вызывает BoneToModify.Add(FRigUnit_ModifyBoneTransforms_PerBone())
```

<a id="sym-43190"></a>

## FRigUnit_ModifyBoneTransforms::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyBoneTransforms.h, строка 58 · prototype

```
FRigUnit_ModifyBoneTransforms::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43191"></a>

## FRigUnit_ModifyBoneTransforms::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyBoneTransforms.h, строка 96 · prototype

```
FRigUnit_ModifyBoneTransforms::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43192"></a>

## FRigUnit_ModifyTransforms_PerItem::FRigUnit_ModifyTransforms_PerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.h, строка 41 · function

```
FRigUnit_ModifyTransforms_PerItem::FRigUnit_ModifyTransforms_PerItem()
```

AST · строки 41–44

```
42 Инициализирует — : Item(FRigElementKey(NAME_None, ERigElementType::Bone))
43 Пустое тело функции.
```

<a id="sym-43193"></a>

## FRigUnit_ModifyTransforms::FRigUnit_ModifyTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.h, строка 76 · function

```
FRigUnit_ModifyTransforms::FRigUnit_ModifyTransforms()
```

AST · строки 76–84

```
77 Инициализирует — : Weight(1.f) , WeightMinimum(0.f) , WeightMaximum(1.f) , Mode(EControlRigModifyBoneMode::AdditiveLocal)
82 Вызывает ItemToModify.Add(FRigUnit_ModifyTransforms_PerItem())
83 Записывает в ItemToModify[0].Item значение FRigElementKey(NAME_None, ERigElementType::Bone)
```

<a id="sym-43194"></a>

## FRigUnit_ModifyTransforms::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.h, строка 87 · prototype

```
UE_API bool FRigUnit_ModifyTransforms::GetDirectManipulationTargets(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,URigHierarchy * InHierarchy,TArray<FRigDirectManipulationTarget> & InOutTargets,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38081)

<a id="sym-43195"></a>

## FRigUnit_ModifyTransforms::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.h, строка 88 · prototype

```
UE_API bool FRigUnit_ModifyTransforms::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38082)

<a id="sym-43196"></a>

## FRigUnit_ModifyTransforms::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.h, строка 89 · prototype

```
UE_API bool FRigUnit_ModifyTransforms::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38083)

<a id="sym-43197"></a>

## FRigUnit_ModifyTransforms::GetPinsForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.h, строка 90 · prototype

```
UE_API TArray<const URigVMPin * > FRigUnit_ModifyTransforms::GetPinsForDirectManipulation(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38084)

<a id="sym-43198"></a>

## FRigUnit_ModifyTransforms::GetIndexFromTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.h, строка 91 · prototype

```
UE_API int32 FRigUnit_ModifyTransforms::GetIndexFromTarget(const FString & InTarget) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38085)

<a id="sym-43199"></a>

## FRigUnit_ModifyTransforms::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_ModifyTransforms.h, строка 94 · prototype

```
FRigUnit_ModifyTransforms::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43200"></a>

## FRigUnit_MultiFABRIK_BoneWorkingData::FRigUnit_MultiFABRIK_BoneWorkingData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.h, строка 24 · function

```
FRigUnit_MultiFABRIK_BoneWorkingData::FRigUnit_MultiFABRIK_BoneWorkingData()
```

AST · строки 24–30

```
25 Инициализирует — : BoneName(NAME_None) , BoneIndex(FCachedRigElement()) , ParentIndex(FCachedRigElement()) , ParentTreeIndex(INDEX_NONE) , BoneLength(0.f)
30 Пустое тело функции.
```

<a id="sym-43201"></a>

## FRigUnit_MultiFABRIK_Chain::FRigUnit_MultiFABRIK_Chain

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.h, строка 43 · function

```
FRigUnit_MultiFABRIK_Chain::FRigUnit_MultiFABRIK_Chain()
```

AST · строки 43–46

```
44 Инициализирует — : EffectorArrayIndex(INDEX_NONE) , MaxLength(0.f)
46 Пустое тело функции.
```

<a id="sym-43202"></a>

## FRigUnit_MultiFABRIK_Chain::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.h, строка 48 · function

```
void FRigUnit_MultiFABRIK_Chain::Reset()
```

AST · строки 48–54

```
50 Вызывает Link.Reset()
51 Записывает в EffectorLocation значение FVector::ZeroVector
52 Записывает в EffectorArrayIndex значение INDEX_NONE
53 Записывает в MaxLength значение 0.f
```

<a id="sym-43203"></a>

## FRigUnit_MultiFABRIK_ChainGroup::FRigUnit_MultiFABRIK_ChainGroup

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.h, строка 72 · function

```
FRigUnit_MultiFABRIK_ChainGroup::FRigUnit_MultiFABRIK_ChainGroup()
```

AST · строки 72–74

```
73 Инициализирует — : RootBoneTreeIndex(INDEX_NONE)
74 Пустое тело функции.
```

<a id="sym-43204"></a>

## FRigUnit_MultiFABRIK_ChainGroup::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.h, строка 76 · function

```
void FRigUnit_MultiFABRIK_ChainGroup::Reset()
```

AST · строки 76–80

```
78 Вызывает Chain.Reset()
79 Вызывает Children.Reset()
```

<a id="sym-43205"></a>

## FRigUnit_MultiFABRIK_WorkData::FRigUnit_MultiFABRIK_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.h, строка 88 · function

```
FRigUnit_MultiFABRIK_WorkData::FRigUnit_MultiFABRIK_WorkData()
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-43206"></a>

## FRigUnit_MultiFABRIK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.h, строка 127 · prototype

```
FRigUnit_MultiFABRIK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43207"></a>

## FRigUnit_MultiFABRIK::FRigUnit_MultiFABRIK

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.h, строка 130 · function

```
FRigUnit_MultiFABRIK::FRigUnit_MultiFABRIK()
```

AST · строки 130–136

```
132 Записывает в Precision значение 1.f
133 Записывает в MaxIterations значение 4
134 Записывает в bPropagateToChildren значение true
135 Записывает в bIsInitialized значение false
```

<a id="sym-43208"></a>

## FRigUnit_MultiFABRIK::Initialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_MultiFABRIK.h, строка 138 · function

```
void FRigUnit_MultiFABRIK::Initialize()
```

Выполняет присваивание bIsInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в bIsInitialized значение false
```

<a id="sym-43209"></a>

## FRigUnit_SlideChain_WorkData::FRigUnit_SlideChain_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SlideChain.h, строка 16 · function

```
FRigUnit_SlideChain_WorkData::FRigUnit_SlideChain_WorkData()
```

AST · строки 16–19

```
18 Записывает в ChainLength значение 0.f
```

<a id="sym-43210"></a>

## FRigUnit_SlideChain::FRigUnit_SlideChain

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SlideChain.h, строка 45 · function

```
FRigUnit_SlideChain::FRigUnit_SlideChain()
```

AST · строки 45–50

```
47 Записывает в StartBone значение EndBone = NAME_None
48 Записывает в SlideAmount значение 0.f
49 Записывает в bPropagateToChildren значение true
```

<a id="sym-43211"></a>

## FRigUnit_SlideChain::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SlideChain.h, строка 52 · prototype

```
FRigUnit_SlideChain::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43212"></a>

## FRigUnit_SlideChain::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SlideChain.h, строка 84 · prototype

```
FRigUnit_SlideChain::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43213"></a>

## FRigUnit_SlideChainPerItem::FRigUnit_SlideChainPerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SlideChain.h, строка 96 · function

```
FRigUnit_SlideChainPerItem::FRigUnit_SlideChainPerItem()
```

AST · строки 96–100

```
98 Записывает в SlideAmount значение 0.f
99 Записывает в bPropagateToChildren значение true
```

<a id="sym-43214"></a>

## FRigUnit_SlideChainPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SlideChain.h, строка 102 · prototype

```
FRigUnit_SlideChainPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43215"></a>

## FRigUnit_SlideChainPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SlideChain.h, строка 128 · prototype

```
FRigUnit_SlideChainPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43216"></a>

## FRigUnit_SlideChainItemArray::FRigUnit_SlideChainItemArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SlideChain.h, строка 140 · function

```
FRigUnit_SlideChainItemArray::FRigUnit_SlideChainItemArray()
```

AST · строки 140–144

```
142 Записывает в SlideAmount значение 0.f
143 Записывает в bPropagateToChildren значение true
```

<a id="sym-43217"></a>

## FRigUnit_SlideChainItemArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SlideChain.h, строка 146 · prototype

```
FRigUnit_SlideChainItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43218"></a>

## FRegionScaleFactors::FRegionScaleFactors

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 24 · function

```
FRegionScaleFactors::FRegionScaleFactors()
```

AST · строки 24–30

```
25 Инициализирует — : PositiveWidth(1.0f), NegativeWidth(1.0f), PositiveHeight(1.0f), NegativeHeight(1.0f)
29 Пустое тело функции.
```

<a id="sym-43219"></a>

## FRegionScaleFactors::FRegionScaleFactors

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 32 · function

```
FRegionScaleFactors::FRegionScaleFactors(float InPositiveWidth,float InNegativeWidth,float InPositiveHeight,float InNegativeHeight)
```

AST · строки 32–38

```
33 Инициализирует — : PositiveWidth(InPositiveWidth) , NegativeWidth(InNegativeWidth) , PositiveHeight(InPositiveHeight) , NegativeHeight(InNegativeHeight)
37 Пустое тело функции.
```

<a id="sym-43220"></a>

## FSphericalRegion::FSphericalRegion

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 59 · function

```
FSphericalRegion::FSphericalRegion()
```

AST · строки 59–59

```
59 Инициализирует — : RegionAngleRadians(0.1f), ScaleFactors(FRegionScaleFactors())
59 Пустое тело функции.
```

<a id="sym-43221"></a>

## FSphericalRegion::GetEllipseWidthAndHeight

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 64 · function

```
void FSphericalRegion::GetEllipseWidthAndHeight(const float PointX,const float PointY,float & OutWidth,float & OutHeight)
```

AST · строки 64–68

```
66 Записывает в OutWidth значение ((PointX > 0 ? ScaleFactors.PositiveWidth : ScaleFactors.NegativeWidth) * RegionAngleRadians) * INV_PI
67 Записывает в OutHeight значение ((PointY > 0 ? ScaleFactors.PositiveHeight : ScaleFactors.NegativeHeight) * RegionAngleRadians) * INV_PI
```

<a id="sym-43222"></a>

## FSphericalPoseReaderDebugSettings::FSphericalPoseReaderDebugSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 76 · function

```
FSphericalPoseReaderDebugSettings::FSphericalPoseReaderDebugSettings()
```

AST · строки 76–83

```
77 Инициализирует — : bDrawDebug(true), bDraw2D(false), DebugScale(25.0f), DebugSegments(20), DebugThickness(0.25f)
82 Пустое тело функции.
```

<a id="sym-43223"></a>

## FSphericalPoseReaderDebugSettings::DrawDebug

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 103 · function

```
void FSphericalPoseReaderDebugSettings::DrawDebug(const FTransform WorldOffset,FRigVMDrawInterface * DrawInterface,const FSphericalRegion & InnerRegion,const FSphericalRegion & OuterRegion,const FVector DriverNormal,const FVector Driver2D,const float OutputParam) const
```

AST · строки 103–216

```
112 Если (DrawInterface == nullptr || !bDrawDebug)
114   Завершает вызов без значения
117 Если (bDrawLocalAxes)
119   Объявляет — FTransform AxisOffset = WorldOffset;
120   Вызывает AxisOffset.AddToTranslation(AxisOffset.GetUnitAxis(EAxis::Z) * DebugScale)
121   Вызывает DrawInterface->DrawAxes(AxisOffset, FTransform::Identity, DebugScale * 0.5f, DebugThickness)
125 Объявляет — FLinearColor DriverColor = FLinearColor::Red;
126 Объявляет — FLinearColor Yellow = FLinearColor::Yellow;
127 Объявляет — FLinearColor Green = FLinearColor::Green;
128 Объявляет — FLinearColor DarkYellow = FLinearColor::Yellow * .4f;
129 Объявляет — FLinearColor DarkGreen = FLinearColor::Green * .2f;
130 Объявляет — FLinearColor Blue = FLinearColor::Blue;
131 Если (OutputParam < SMALL_NUMBER)
134   Записывает в DriverColor значение FLinearColor::Red
135   Записывает в Yellow значение DarkYellow
136   Записывает в Green значение DarkGreen
137 Иначе
137   Если (OutputParam >= 0.99f)
140     Записывает в DriverColor значение Blue
141     Записывает в Yellow значение DarkYellow
142   Иначе
145     Записывает в DriverColor значение Blue
146     Записывает в Green значение DarkGreen
150 Объявляет — TArray<FVector> InnerConePoints;
151 Объявляет — TArray<FVector> FlatInnerConePoints;
152 Вызывает DrawManifold(InnerConePoints, FlatInnerConePoints, InnerRegion)
153 Если (bDraw2D)
156   Вызывает DrawInterface->DrawLineStrip(WorldOffset, FlatInnerConePoints, Green, DebugThickness)
157 Иначе
160   Вызывает DrawInterface->DrawLineStrip(WorldOffset, InnerConePoints, Green, DebugThickness)
164 Объявляет — TArray<FVector> OuterConePoints;
165 Объявляет — TArray<FVector> FlatOuterConePoints;
166 Вызывает DrawManifold(OuterConePoints, FlatOuterConePoints, OuterRegion)
167 Если (bDraw2D)
170   Вызывает DrawInterface->DrawLineStrip(WorldOffset, FlatOuterConePoints, Yellow, DebugThickness)
171 Иначе
174   Вызывает DrawInterface->DrawLineStrip(WorldOffset, OuterConePoints, Yellow, DebugThickness)
177 Если (!bDraw2D)
180   Цикл — for (int I = 0; I < InnerConePoints.Num(); ++I)
182     Цикл — for (int P = 0; P < DebugSegments; ++P)
184       Объявляет — float StartPercent = P / (float)DebugSegments;
185       Объявляет — float EndPercent = (P + 1) / (float)DebugSegments;
186       Объявляет — FVector StartPoint = FMath::Lerp(InnerConePoints[I], OuterConePoints[I], StartPercent).GetSafeNormal();
187       Объявляет — FVector EndPoint = FMath::Lerp(InnerConePoints[I], OuterConePoints[I], EndPercent).GetSafeNormal();
188       Вызывает DrawInterface->DrawLine(WorldOffset, StartPoint * DebugScale, EndPoint * DebugScale, Yellow, DebugThickness)
193   Цикл — for (int I = 0; I < InnerConePoints.Num(); ++I)
195     Цикл — for (int P = 0; P < DebugSegments; ++P)
197       Объявляет — float StartPercent = P / (float)DebugSegments;
198       Объявляет — float EndPercent = (P + 1) / (float)DebugSegments;
199       Объявляет — FVector StartPoint = FMath::Lerp(FVector::UpVector * DebugScale, InnerConePoints[I], StartPercent).GetSafeNormal();
200       Объявляет — FVector EndPoint = FMath::Lerp(FVector::UpVector * DebugScale, InnerConePoints[I], EndPercent).GetSafeNormal();
201       Вызывает DrawInterface->DrawLine(WorldOffset, StartPoint * DebugScale, EndPoint * DebugScale, Green, DebugThickness)
206 Если (bDraw2D)
209   Вызывает DrawInterface->DrawPoint(WorldOffset, Driver2D * DebugScale, DebugThickness*5.0f, DriverColor)
210 Иначе
213   Вызывает DrawInterface->DrawLine(WorldOffset, FVector::ZeroVector, DriverNormal * DebugScale, DriverColor, DebugThickness*2.0f)
214   Вызывает DrawInterface->DrawPoint(WorldOffset, DriverNormal * DebugScale, DebugThickness*5.0f, DriverColor)
```

<a id="sym-43224"></a>

## FSphericalPoseReaderDebugSettings::DrawManifold

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 218 · function

```
void FSphericalPoseReaderDebugSettings::DrawManifold(TArray<FVector> & SphericalPoints,TArray<FVector> & FlatPoints,const FSphericalRegion & Region) const
```

AST · строки 218–235

```
220 Объявляет — const float AngleStep = (PI*2.0f) / FMath::Max(4.0f, (static_cast<float>(DebugSegments) - 1.0f));
221 Цикл — for (int i = 0; i < DebugSegments; ++i)
224   Объявляет — float SpinAngle = (AngleStep * i);
226   Объявляет — FVector PointOnPlane = CalcSphericalCoordinates(SpinAngle, Region);
228   Объявляет — FVector PointOnSphere = SphericalCoordinatesToNormal(PointOnPlane);
231   Записывает в PointOnPlane.Z значение -1.0f
232   Вызывает SphericalPoints.Add(PointOnSphere * DebugScale)
233   Вызывает FlatPoints.Add(PointOnPlane * DebugScale)
```

<a id="sym-43225"></a>

## FSphericalPoseReaderDebugSettings::CalcSphericalCoordinates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 237 · function

```
FVector FSphericalPoseReaderDebugSettings::CalcSphericalCoordinates(const float SpinAngleRadians,const FSphericalRegion & Region)
```

AST · строки 237–254

```
240 Объявляет — const FQuat SpinRot = FQuat(FVector::ZAxisVector, SpinAngleRadians);
241 Объявляет — const FVector SpanAxis = SpinRot * FVector::XAxisVector;
244 Объявляет — FVector Point = SpanAxis * (Region.RegionAngleRadians / PI);
247 Объявляет — const float Width = Point.X > 0 ? Region.ScaleFactors.PositiveWidth : Region.ScaleFactors.NegativeWidth;
248 Объявляет — const float Height = Point.Y > 0 ? Region.ScaleFactors.PositiveHeight : Region.ScaleFactors.NegativeHeight;
249 Обновляет Point.X операцией *= с Width
250 Обновляет Point.Y операцией *= с Height
251 Записывает в Point.Z значение 0.0f
253 Возвращает Point
```

<a id="sym-43226"></a>

## FSphericalPoseReaderDebugSettings::SignedAngleBetweenNormals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 256 · function

```
float FSphericalPoseReaderDebugSettings::SignedAngleBetweenNormals(const FVector & From,const FVector & To,const FVector & Axis)
```

AST · строки 256–263

```
258 Объявляет — const float FromDotTo = FVector::DotProduct(From, To);
259 Объявляет — const float Angle = FMath::Acos(FromDotTo);
260 Объявляет — const FVector Cross = FVector::CrossProduct(From, To);
261 Объявляет — const float Dot = FVector::DotProduct(Cross, Axis);
262 Возвращает Dot >= 0 ? Angle : -Angle
```

<a id="sym-43227"></a>

## FSphericalPoseReaderDebugSettings::SphericalCoordinatesToNormal

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 265 · function

```
FVector FSphericalPoseReaderDebugSettings::SphericalCoordinatesToNormal(FVector Point2D)
```

AST · строки 265–274

```
267 Объявляет — const float AngleToSquashedPoint = SignedAngleBetweenNormals(Point2D.GetSafeNormal(), FVector::XAxisVector, -FVector::ZAxisVector);
268 Объявляет — const FQuat SquashedSpanRot = FQuat(FVector::ZAxisVector, AngleToSquashedPoint);
269 Объявляет — const FVector SquashedSpanAxis = SquashedSpanRot * FVector::YAxisVector;
270 Объявляет — const float NormalizedMag = Point2D.Size();
271 Объявляет — const FQuat ConeRot = FQuat(SquashedSpanAxis, (NormalizedMag * PI));
272 Объявляет — const FVector Point3D = ConeRot * FVector::ZAxisVector;
273 Возвращает Point3D
```

<a id="sym-43228"></a>

## FRigUnit_SphericalPoseReader::FRigUnit_SphericalPoseReader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 285 · function

```
FRigUnit_SphericalPoseReader::FRigUnit_SphericalPoseReader()
```

AST · строки 285–308

```
286 Инициализирует — : OutputParam(0.0f), DriverItem(FRigElementKey(NAME_None, ERigElementType::Bone)), DriverAxis(FVector(1.0f,0.0f,0.0f)), RotationOffset(FVector(90.0f,0.0f,0.0f)), ActiveRegionSize(0.1f), ActiveRegionScaleFactors(FRegionScaleFactors()), FalloffSize(0.2f), FalloffRegionScaleFactors(FRegionScaleFactors()), FlipWidthScaling(false), FlipHeightScaling(false), OptionalParentItem(FRigElementKey(NAME_None, ERigElementType::Bone)), Debug(FSphericalPoseReaderDebugSettings()), InnerRegion(FSphericalRegion()), OuterRegion(FSphericalRegion()), DriverNormal(FVector::Zero()), Driver2D(FVector::Zero()), DriverCache(FCachedRigElement()), OptionalParentCache(FCachedRigElement()), LocalDriverTransformInit(FTransform::Identity), CachedRotationOffset(FVector::ZeroVector), bCachedInitTransforms(false)
307 Пустое тело функции.
```

<a id="sym-43229"></a>

## FRigUnit_SphericalPoseReader::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 310 · prototype

```
FRigUnit_SphericalPoseReader::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43230"></a>

## FRigUnit_SphericalPoseReader::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 314 · prototype

```
UE_API bool FRigUnit_SphericalPoseReader::GetDirectManipulationTargets(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,URigHierarchy * InHierarchy,TArray<FRigDirectManipulationTarget> & InOutTargets,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38107)

<a id="sym-43231"></a>

## FRigUnit_SphericalPoseReader::ConfigureDirectManipulationControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 315 · prototype

```
UE_API void FRigUnit_SphericalPoseReader::ConfigureDirectManipulationControl(const URigVMUnitNode * InNode,TSharedPtr<FRigDirectManipulationInfo> InInfo,FRigControlSettings & InOutSettings,FRigControlValue & InOutValue) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38108)

<a id="sym-43232"></a>

## FRigUnit_SphericalPoseReader::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 316 · prototype

```
UE_API bool FRigUnit_SphericalPoseReader::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38109)

<a id="sym-43233"></a>

## FRigUnit_SphericalPoseReader::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 317 · prototype

```
UE_API bool FRigUnit_SphericalPoseReader::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38110)

<a id="sym-43234"></a>

## FRigUnit_SphericalPoseReader::RemapAndConvertInputs

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 320 · prototype

```
UE_API void FRigUnit_SphericalPoseReader::RemapAndConvertInputs(FSphericalRegion & InnerRegion,FSphericalRegion & OuterRegion,const float ActiveRegionSize,const FRegionScaleFactors & ActiveRegionScaleFactors,const float FalloffSize,const FRegionScaleFactors & FalloffRegionScaleFactors,const bool FlipWidth,const bool FlipHeight)
```

[Разбор связанной реализации](symbols-0039.md#sym-38103)

<a id="sym-43235"></a>

## FRigUnit_SphericalPoseReader::EvaluateInterpolation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 329 · prototype

```
UE_API void FRigUnit_SphericalPoseReader::EvaluateInterpolation(FRigUnit_SphericalPoseReader & Node,const FTransform & DriverTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-43236"></a>

## FRigUnit_SphericalPoseReader::DrawDebug

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 331 · prototype

```
UE_API void FRigUnit_SphericalPoseReader::DrawDebug(FRigUnit_SphericalPoseReader & PoseReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-43237"></a>

## FRigUnit_SphericalPoseReader::CalcOutputParam

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 333 · prototype

```
UE_API float FRigUnit_SphericalPoseReader::CalcOutputParam(const FEllipseQuery & InnerEllipseResults,const FEllipseQuery & OuterEllipseResults)
```

[Разбор связанной реализации](symbols-0039.md#sym-38104)

<a id="sym-43238"></a>

## FRigUnit_SphericalPoseReader::DistanceToEllipse

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 337 · prototype

```
UE_API void FRigUnit_SphericalPoseReader::DistanceToEllipse(const float InX,const float InY,const float SizeX,const float SizeY,FEllipseQuery & OutEllipseQuery)
```

[Разбор связанной реализации](symbols-0039.md#sym-38105)

<a id="sym-43239"></a>

## FRigUnit_SphericalPoseReader::RemapRange

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SphericalPoseReader.h, строка 344 · prototype

```
UE_API float FRigUnit_SphericalPoseReader::RemapRange(const float T,const float AStart,const float AEnd,const float BStart,const float BEnd)
```

[Разбор связанной реализации](symbols-0039.md#sym-38106)

<a id="sym-43240"></a>

## FRigUnit_SpringIK_DebugSettings::FRigUnit_SpringIK_DebugSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SpringIK.h, строка 16 · function

```
FRigUnit_SpringIK_DebugSettings::FRigUnit_SpringIK_DebugSettings()
```

AST · строки 16–22

```
18 Записывает в bEnabled значение false
19 Записывает в Scale значение 1.f
20 Записывает в Color значение FLinearColor::Blue
21 Записывает в WorldOffset значение FTransform::Identity
```

<a id="sym-43241"></a>

## FRigUnit_SpringIK_WorkData::FRigUnit_SpringIK_WorkData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SpringIK.h, строка 54 · function

```
FRigUnit_SpringIK_WorkData::FRigUnit_SpringIK_WorkData()
```

AST · строки 54–57

```
56 Записывает в CachedPoleVector значение FCachedRigElement()
```

<a id="sym-43242"></a>

## FRigUnit_SpringIK::FRigUnit_SpringIK

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SpringIK.h, строка 82 · function

```
FRigUnit_SpringIK::FRigUnit_SpringIK()
```

AST · строки 82–99

```
84 Записывает в StartBone значение EndBone = PoleVectorSpace = NAME_None
85 Записывает в HierarchyStrength значение 256.f
86 Записывает в EffectorStrength значение RootStrength = 64.f
87 Записывает в EffectorRatio значение RootRatio = 0.5f
88 Записывает в Damping значение 0.4f
89 Записывает в PoleVector значение FVector(0.f, 0.f, 1.f)
90 Записывает в bFlipPolePlane значение false
91 Записывает в PoleVectorKind значение EControlRigVectorKind::Direction
92 Записывает в PrimaryAxis значение FVector(1.f, 0.f, 0.f)
93 Записывает в SecondaryAxis значение FVector(0.f, 1.f, 0.f)
94 Записывает в bLiveSimulation значение false
95 Записывает в Iterations значение 10
96 Записывает в bLimitLocalPosition значение true
97 Записывает в bPropagateToChildren значение true
98 Записывает в DebugSettings значение FRigUnit_SpringIK_DebugSettings()
```

<a id="sym-43243"></a>

## FRigUnit_SpringIK::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SpringIK.h, строка 102 · prototype

```
UE_API bool FRigUnit_SpringIK::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38111)

<a id="sym-43244"></a>

## FRigUnit_SpringIK::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SpringIK.h, строка 103 · prototype

```
UE_API bool FRigUnit_SpringIK::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38112)

<a id="sym-43245"></a>

## FRigUnit_SpringIK::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_SpringIK.h, строка 106 · prototype

```
FRigUnit_SpringIK::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43246"></a>

## FConstraintTarget::FConstraintTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 34 · function

```
FConstraintTarget::FConstraintTarget()
```

AST · строки 34–37

```
35 Инициализирует — : Weight (1.f) , bMaintainOffset(true)
37 Пустое тело функции.
```

<a id="sym-43247"></a>

## FRigUnit_TransformConstraint::FRigUnit_TransformConstraint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 58 · function

```
FRigUnit_TransformConstraint::FRigUnit_TransformConstraint()
```

AST · строки 58–61

```
59 Инициализирует — : BaseTransformSpace(ETransformSpaceMode::GlobalSpace) , bUseInitialTransforms(true)
61 Пустое тело функции.
```

<a id="sym-43248"></a>

## FRigUnit_TransformConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 63 · prototype

```
FRigUnit_TransformConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43249"></a>

## FRigUnit_TransformConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 94 · prototype

```
FRigUnit_TransformConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43250"></a>

## FRigUnit_TransformConstraintPerItem::FRigUnit_TransformConstraintPerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 106 · function

```
FRigUnit_TransformConstraintPerItem::FRigUnit_TransformConstraintPerItem()
```

AST · строки 106–111

```
107 Инициализирует — : BaseTransformSpace(ETransformSpaceMode::GlobalSpace) , bUseInitialTransforms(true)
110 Записывает в Item значение BaseItem = FRigElementKey(NAME_None, ERigElementType::Bone)
```

<a id="sym-43251"></a>

## FRigUnit_TransformConstraintPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 113 · prototype

```
FRigUnit_TransformConstraintPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43252"></a>

## FRigUnit_TransformConstraintPerItem::AddConstraintData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 138 · prototype

```
UE_API void FRigUnit_TransformConstraintPerItem::AddConstraintData(const TArrayView<const FConstraintTarget> & Targets,ETransformConstraintType ConstraintType,const int32 TargetIndex,const FTransform & SourceTransform,const FTransform & InBaseTransform,TArray<FConstraintData> & OutConstraintData,TMap<int32,int32> & OutConstraintDataToTargets)
```

[Разбор связанной реализации](symbols-0039.md#sym-38121)

<a id="sym-43253"></a>

## FRigUnit_TransformConstraintPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 145 · prototype

```
FRigUnit_TransformConstraintPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43254"></a>

## FConstraintParent::FConstraintParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 160 · function

```
FConstraintParent::FConstraintParent()
```

AST · строки 160–163

```
161 Инициализирует — : Item(FRigElementKey(NAME_None, ERigElementType::Bone)) , Weight (1.f)
163 Пустое тело функции.
```

<a id="sym-43255"></a>

## FConstraintParent::FConstraintParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 165 · function

```
FConstraintParent::FConstraintParent(const FRigElementKey InItem,const float InWeight)
```

AST · строки 165–168

```
166 Инициализирует — : Item(InItem) , Weight(InWeight)
168 Пустое тело функции.
```

<a id="sym-43256"></a>

## FRigUnit_ParentConstraint_AdvancedSettings::FRigUnit_ParentConstraint_AdvancedSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 190 · function

```
FRigUnit_ParentConstraint_AdvancedSettings::FRigUnit_ParentConstraint_AdvancedSettings()
```

AST · строки 190–193

```
191 Инициализирует — : InterpolationType(EConstraintInterpType::Average) , RotationOrderForFilter(EEulerRotationOrder::XZY)
193 Пустое тело функции.
```

<a id="sym-43257"></a>

## FRigUnit_ParentConstraint::FRigUnit_ParentConstraint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 216 · function

```
FRigUnit_ParentConstraint::FRigUnit_ParentConstraint()
```

AST · строки 216–224

```
217 Инициализирует — : Child(FRigElementKey(NAME_None, ERigElementType::Bone)) , bMaintainOffset(true) , Weight(1.0f) , ChildCache() , ParentCaches()
223 Вызывает Parents.Add(FConstraintParent())
```

<a id="sym-43258"></a>

## FRigUnit_ParentConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 226 · prototype

```
FRigUnit_ParentConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43259"></a>

## FRigUnit_ParentConstraintMath_AdvancedSettings::FRigUnit_ParentConstraintMath_AdvancedSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 265 · function

```
FRigUnit_ParentConstraintMath_AdvancedSettings::FRigUnit_ParentConstraintMath_AdvancedSettings()
```

AST · строки 265–267

```
266 Инициализирует — : InterpolationType(EConstraintInterpType::Average)
267 Пустое тело функции.
```

<a id="sym-43260"></a>

## FRigUnit_ParentConstraintMath::FRigUnit_ParentConstraintMath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 284 · function

```
FRigUnit_ParentConstraintMath::FRigUnit_ParentConstraintMath()
```

AST · строки 284–289

```
285 Инициализирует — : Input(FTransform::Identity) , Output(FTransform::Identity)
288 Вызывает Parents.Add(FConstraintParent())
```

<a id="sym-43261"></a>

## FRigUnit_ParentConstraintMath::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 291 · prototype

```
FRigUnit_ParentConstraintMath::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43262"></a>

## FRigUnit_PositionConstraint::FRigUnit_PositionConstraint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 324 · function

```
FRigUnit_PositionConstraint::FRigUnit_PositionConstraint()
```

AST · строки 324–330

```
325 Инициализирует — : Child(FRigElementKey(NAME_None, ERigElementType::Bone)) , bMaintainOffset(true) , Weight(1.0f)
329 Вызывает Parents.Add(FConstraintParent())
```

<a id="sym-43263"></a>

## FRigUnit_PositionConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 332 · prototype

```
FRigUnit_PositionConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43264"></a>

## FRigUnit_PositionConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 350 · prototype

```
FRigUnit_PositionConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43265"></a>

## FRigUnit_PositionConstraintLocalSpaceOffset::FRigUnit_PositionConstraintLocalSpaceOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 362 · function

```
FRigUnit_PositionConstraintLocalSpaceOffset::FRigUnit_PositionConstraintLocalSpaceOffset()
```

AST · строки 362–370

```
363 Инициализирует — : Child(FRigElementKey(NAME_None, ERigElementType::Bone)) , bMaintainOffset(true) , Weight(1.0f) , ChildCache() , ParentCaches()
369 Вызывает Parents.Add(FConstraintParent())
```

<a id="sym-43266"></a>

## FRigUnit_PositionConstraintLocalSpaceOffset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 372 · prototype

```
FRigUnit_PositionConstraintLocalSpaceOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43267"></a>

## FRigUnit_RotationConstraint_AdvancedSettings::FRigUnit_RotationConstraint_AdvancedSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 408 · function

```
FRigUnit_RotationConstraint_AdvancedSettings::FRigUnit_RotationConstraint_AdvancedSettings()
```

AST · строки 408–411

```
409 Инициализирует — : InterpolationType(EConstraintInterpType::Average) , RotationOrderForFilter(EEulerRotationOrder::XZY)
411 Пустое тело функции.
```

<a id="sym-43268"></a>

## FRigUnit_RotationConstraint::FRigUnit_RotationConstraint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 434 · function

```
FRigUnit_RotationConstraint::FRigUnit_RotationConstraint()
```

AST · строки 434–440

```
435 Инициализирует — : Child(FRigElementKey(NAME_None, ERigElementType::Bone)) , bMaintainOffset(true) , Weight(1.0f)
439 Вызывает Parents.Add(FConstraintParent())
```

<a id="sym-43269"></a>

## FRigUnit_RotationConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 442 · prototype

```
FRigUnit_RotationConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43270"></a>

## FRigUnit_RotationConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 463 · prototype

```
FRigUnit_RotationConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43271"></a>

## FRigUnit_RotationConstraintLocalSpaceOffset::FRigUnit_RotationConstraintLocalSpaceOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 475 · function

```
FRigUnit_RotationConstraintLocalSpaceOffset::FRigUnit_RotationConstraintLocalSpaceOffset()
```

AST · строки 475–483

```
476 Инициализирует — : Child(FRigElementKey(NAME_None, ERigElementType::Bone)) , bMaintainOffset(true) , Weight(1.0f) , ChildCache() , ParentCaches()
482 Вызывает Parents.Add(FConstraintParent())
```

<a id="sym-43272"></a>

## FRigUnit_RotationConstraintLocalSpaceOffset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 485 · prototype

```
FRigUnit_RotationConstraintLocalSpaceOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43273"></a>

## FRigUnit_ScaleConstraint::FRigUnit_ScaleConstraint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 527 · function

```
FRigUnit_ScaleConstraint::FRigUnit_ScaleConstraint()
```

AST · строки 527–533

```
528 Инициализирует — : Child(FRigElementKey(NAME_None, ERigElementType::Bone)) , bMaintainOffset(true) , Weight(1.0f)
532 Вызывает Parents.Add(FConstraintParent())
```

<a id="sym-43274"></a>

## FRigUnit_ScaleConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 535 · prototype

```
FRigUnit_ScaleConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43275"></a>

## FRigUnit_ScaleConstraint::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 553 · prototype

```
FRigUnit_ScaleConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43276"></a>

## FRigUnit_ScaleConstraintLocalSpaceOffset::FRigUnit_ScaleConstraintLocalSpaceOffset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 565 · function

```
FRigUnit_ScaleConstraintLocalSpaceOffset::FRigUnit_ScaleConstraintLocalSpaceOffset()
```

AST · строки 565–573

```
566 Инициализирует — : Child(FRigElementKey(NAME_None, ERigElementType::Bone)) , bMaintainOffset(true) , Weight(1.0f) , ChildCache() , ParentCaches()
572 Вызывает Parents.Add(FConstraintParent())
```

<a id="sym-43277"></a>

## FRigUnit_ScaleConstraintLocalSpaceOffset::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TransformConstraint.h, строка 575 · prototype

```
FRigUnit_ScaleConstraintLocalSpaceOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43278"></a>

## FRigUnit_TwistBones::FRigUnit_TwistBones

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwistBones.h, строка 35 · function

```
FRigUnit_TwistBones::FRigUnit_TwistBones()
```

AST · строки 35–43

```
37 Записывает в StartBone значение EndBone = NAME_None
38 Записывает в TwistAxis значение FVector(1.f, 0.f, 0.f)
39 Записывает в PoleAxis значение FVector(0.f, 1.f, 0.f)
40 Записывает в TwistEaseType значение ERigVMAnimEasingType::Linear
41 Записывает в Weight значение 1.f
42 Записывает в bPropagateToChildren значение true
```

<a id="sym-43279"></a>

## FRigUnit_TwistBones::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwistBones.h, строка 45 · prototype

```
FRigUnit_TwistBones::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43280"></a>

## FRigUnit_TwistBones::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwistBones.h, строка 95 · prototype

```
FRigUnit_TwistBones::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43281"></a>

## FRigUnit_TwistBonesPerItem::FRigUnit_TwistBonesPerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwistBones.h, строка 107 · function

```
FRigUnit_TwistBonesPerItem::FRigUnit_TwistBonesPerItem()
```

AST · строки 107–114

```
109 Записывает в TwistAxis значение FVector(1.f, 0.f, 0.f)
110 Записывает в PoleAxis значение FVector(0.f, 1.f, 0.f)
111 Записывает в TwistEaseType значение ERigVMAnimEasingType::Linear
112 Записывает в Weight значение 1.f
113 Записывает в bPropagateToChildren значение true
```

<a id="sym-43282"></a>

## FRigUnit_TwistBonesPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwistBones.h, строка 116 · prototype

```
FRigUnit_TwistBonesPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43283"></a>

## FRigUnit_TwistBonesPerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwistBones.h, строка 160 · prototype

```
FRigUnit_TwistBonesPerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43284"></a>

## FRigUnit_TwoBoneIKSimple_DebugSettings::FRigUnit_TwoBoneIKSimple_DebugSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 15 · function

```
FRigUnit_TwoBoneIKSimple_DebugSettings::FRigUnit_TwoBoneIKSimple_DebugSettings()
```

AST · строки 15–20

```
17 Записывает в bEnabled значение false
18 Записывает в Scale значение 10.f
19 Записывает в WorldOffset значение FTransform::Identity
```

<a id="sym-43285"></a>

## FRigUnit_TwoBoneIKSimple::FRigUnit_TwoBoneIKSimple

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 50 · function

```
FRigUnit_TwoBoneIKSimple::FRigUnit_TwoBoneIKSimple()
```

AST · строки 50–71

```
52 Записывает в BoneA значение BoneB = EffectorBone = PoleVectorSpace = NAME_None
53 Записывает в Effector значение FTransform::Identity
54 Записывает в PrimaryAxis значение FVector(1.f, 0.f, 0.f)
55 Записывает в SecondaryAxis значение FVector(0.f, 1.f, 0.f)
56 Записывает в SecondaryAxisWeight значение 1.f
57 Записывает в PoleVector значение FVector(0.f, 0.f, 1.f)
58 Записывает в PoleVectorKind значение EControlRigVectorKind::Direction
59 Записывает в bEnableStretch значение false
60 Записывает в StretchStartRatio значение 0.75f
61 Записывает в StretchMaximumRatio значение 1.25f
62 Записывает в Weight значение 1.f
63 Записывает в BoneALength значение BoneBLength = 0.f
64 Записывает в bPropagateToChildren значение true
65 Записывает в DebugSettings значение FRigUnit_TwoBoneIKSimple_DebugSettings()
67 Записывает в CachedBoneAIndex значение FCachedRigElement()
68 Записывает в CachedBoneBIndex значение FCachedRigElement()
69 Записывает в CachedEffectorBoneIndex значение FCachedRigElement()
70 Записывает в CachedPoleVectorSpaceIndex значение FCachedRigElement()
```

<a id="sym-43286"></a>

## FRigUnit_TwoBoneIKSimple::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 73 · prototype

```
FRigUnit_TwoBoneIKSimple::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43287"></a>

## FRigUnit_TwoBoneIKSimple::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 198 · prototype

```
FRigUnit_TwoBoneIKSimple::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43288"></a>

## FRigUnit_TwoBoneIKSimplePerItem::FRigUnit_TwoBoneIKSimplePerItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 211 · function

```
FRigUnit_TwoBoneIKSimplePerItem::FRigUnit_TwoBoneIKSimplePerItem()
```

AST · строки 211–232

```
213 Записывает в ItemA значение ItemB = EffectorItem = PoleVectorSpace = FRigElementKey(NAME_None, ERigElementType::Bone)
214 Записывает в Effector значение FTransform::Identity
215 Записывает в PrimaryAxis значение FVector(1.f, 0.f, 0.f)
216 Записывает в SecondaryAxis значение FVector(0.f, 1.f, 0.f)
217 Записывает в SecondaryAxisWeight значение 1.f
218 Записывает в PoleVector значение FVector(0.f, 0.f, 1.f)
219 Записывает в PoleVectorKind значение EControlRigVectorKind::Direction
220 Записывает в bEnableStretch значение false
221 Записывает в StretchStartRatio значение 0.75f
222 Записывает в StretchMaximumRatio значение 1.25f
223 Записывает в Weight значение 1.f
224 Записывает в ItemALength значение ItemBLength = 0.f
225 Записывает в bPropagateToChildren значение true
226 Записывает в DebugSettings значение FRigUnit_TwoBoneIKSimple_DebugSettings()
228 Записывает в CachedItemAIndex значение FCachedRigElement()
229 Записывает в CachedItemBIndex значение FCachedRigElement()
230 Записывает в CachedEffectorItemIndex значение FCachedRigElement()
231 Записывает в CachedPoleVectorSpaceIndex значение FCachedRigElement()
```

<a id="sym-43289"></a>

## FRigUnit_TwoBoneIKSimplePerItem::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 235 · prototype

```
UE_API bool FRigUnit_TwoBoneIKSimplePerItem::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38150)

<a id="sym-43290"></a>

## FRigUnit_TwoBoneIKSimplePerItem::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 236 · prototype

```
UE_API bool FRigUnit_TwoBoneIKSimplePerItem::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38151)

<a id="sym-43291"></a>

## FRigUnit_TwoBoneIKSimplePerItem::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 239 · prototype

```
FRigUnit_TwoBoneIKSimplePerItem::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43292"></a>

## FRigUnit_TwoBoneIKSimpleVectors::FRigUnit_TwoBoneIKSimpleVectors

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 374 · function

```
FRigUnit_TwoBoneIKSimpleVectors::FRigUnit_TwoBoneIKSimpleVectors()
```

AST · строки 374–381

```
376 Записывает в Root значение PoleVector = Effector = Elbow = FVector::ZeroVector
377 Записывает в bEnableStretch значение false
378 Записывает в StretchStartRatio значение 0.75f
379 Записывает в StretchMaximumRatio значение 1.25f
380 Записывает в BoneALength значение BoneBLength = 1.f
```

<a id="sym-43293"></a>

## FRigUnit_TwoBoneIKSimpleVectors::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 383 · prototype

```
FRigUnit_TwoBoneIKSimpleVectors::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43294"></a>

## FRigUnit_TwoBoneIKSimpleTransforms::FRigUnit_TwoBoneIKSimpleTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 452 · function

```
FRigUnit_TwoBoneIKSimpleTransforms::FRigUnit_TwoBoneIKSimpleTransforms()
```

AST · строки 452–463

```
454 Записывает в Root значение Effector = Elbow = FTransform::Identity
455 Записывает в PoleVector значение FVector::ZeroVector
456 Записывает в PrimaryAxis значение FVector(1.f, 0.f, 0.f)
457 Записывает в SecondaryAxis значение FVector(0.f, 1.f, 0.f)
458 Записывает в SecondaryAxisWeight значение 1.f
459 Записывает в bEnableStretch значение false
460 Записывает в StretchStartRatio значение 0.75f
461 Записывает в StretchMaximumRatio значение 1.25f
462 Записывает в BoneALength значение BoneBLength = 1.f
```

<a id="sym-43295"></a>

## FRigUnit_TwoBoneIKSimpleTransforms::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Highlevel/Hierarchy/RigUnit_TwoBoneIKSimple.h, строка 465 · prototype

```
FRigUnit_TwoBoneIKSimpleTransforms::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43296"></a>

## FRigUnit_GetCandidates::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Modules/RigUnit_ConnectionCandidates.h, строка 19 · prototype

```
FRigUnit_GetCandidates::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43297"></a>

## FRigUnit_DiscardMatches::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Modules/RigUnit_ConnectionCandidates.h, строка 39 · prototype

```
FRigUnit_DiscardMatches::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43298"></a>

## FRigUnit_SetDefaultMatch::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Modules/RigUnit_ConnectionCandidates.h, строка 59 · prototype

```
FRigUnit_SetDefaultMatch::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43299"></a>

## FRigUnit_SetDefaultMatchArray::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Modules/RigUnit_ConnectionCandidates.h, строка 75 · prototype

```
FRigUnit_SetDefaultMatchArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43300"></a>

## FRigUnit_ConnectorExecution::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Modules/RigUnit_ConnectorExecution.h, строка 19 · prototype

```
FRigUnit_ConnectorExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43301"></a>

## FRigUnit_ConnectorExecution::GetEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Modules/RigUnit_ConnectorExecution.h, строка 22 · function

```
FName FRigUnit_ConnectorExecution::GetEventName() const
```

AST · строки 22–22

```
22 Возвращает EventName
```

<a id="sym-43302"></a>

## FRigDispatchFactory::GetExecuteContextStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigDispatchFactory.h, строка 18 · function

```
UScriptStruct * FRigDispatchFactory::GetExecuteContextStruct() const
```

Возвращает результат FControlRigExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FControlRigExecuteContext::StaticStruct()
```

<a id="sym-43303"></a>

## FRigDispatchFactory::RegisterDependencyTypes_NoLock

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigDispatchFactory.h, строка 23 · function

```
void FRigDispatchFactory::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

AST · строки 23–28

```
25 Вызывает InRegistry->FindOrAddType_NoLock(FControlRigExecuteContext::StaticStruct())
26 Вызывает InRegistry->FindOrAddType_NoLock(FRigElementKey::StaticStruct())
27 Вызывает InRegistry->FindOrAddType_NoLock(FCachedRigElement::StaticStruct())
```

<a id="sym-43304"></a>

## FRigDispatchFactory::GetArgumentDefaultValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigDispatchFactory.h, строка 32 · prototype

```
UE_API FString FRigDispatchFactory::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38164)

<a id="sym-43305"></a>

## FRigDispatchFactory::GetRigUnitContext

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigDispatchFactory.h, строка 36 · function

```
const FRigUnitContext & FRigDispatchFactory::GetRigUnitContext(const FRigVMExtendedExecuteContext & InContext)
```

Границы Ctags · строки 36–39

```
38 Возвращает InContext.GetPublicData<FControlRigExecuteContext>().UnitContext
```

<a id="sym-43306"></a>

## FRigDirectManipulationTarget::FRigDirectManipulationTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 24 · function

```
FRigDirectManipulationTarget::FRigDirectManipulationTarget()
```

AST · строки 24–28

```
25 Инициализирует — : Name() , ControlType(ERigControlType::EulerTransform)
27 Пустое тело функции.
```

<a id="sym-43307"></a>

## FRigDirectManipulationTarget::FRigDirectManipulationTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 30 · function

```
FRigDirectManipulationTarget::FRigDirectManipulationTarget(const FString & InName,ERigControlType InControlType)
```

AST · строки 30–34

```
31 Инициализирует — : Name(InName) , ControlType(InControlType)
33 Пустое тело функции.
```

<a id="sym-43308"></a>

## FRigDirectManipulationTarget::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 36 · function

```
bool FRigDirectManipulationTarget::operator ==(const FRigDirectManipulationTarget & InOther) const
```

Возвращает результат Name.Equals с аргументами InOther.Name, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Name.Equals(InOther.Name, ESearchCase::CaseSensitive)
```

<a id="sym-43309"></a>

## FRigDirectManipulationTarget::operator >

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 41 · function

```
bool FRigDirectManipulationTarget::operator >(const FRigDirectManipulationTarget & InOther) const
```

Результат определяет оператор > для левого операнда Name и правого операнда InOther.Name.

AST · строки 41–44

```
43 Возвращает Name > InOther.Name
```

<a id="sym-43310"></a>

## FRigDirectManipulationTarget::operator <

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 46 · function

```
bool FRigDirectManipulationTarget::operator <(const FRigDirectManipulationTarget & InOther) const
```

Результат определяет оператор < для левого операнда Name и правого операнда InOther.Name.

AST · строки 46–49

```
48 Возвращает Name < InOther.Name
```

<a id="sym-43311"></a>

## FRigUnit::FRigUnit

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 65 · function

```
FRigUnit::FRigUnit()
```

AST · строки 65–66

```
66 Пустое тело функции.
```

<a id="sym-43312"></a>

## FRigUnit::~FRigUnit

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 69 · prototype

```
FRigUnit::~FRigUnit()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-43313"></a>

## FRigUnit::DetermineSpaceForPin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 71 · function

```
FRigElementKey FRigUnit::DetermineSpaceForPin(const FString & InPinPath,void * InUserContext) const
```

Возвращает результат FRigElementKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FRigElementKey()
```

<a id="sym-43314"></a>

## FRigUnit::DetermineOffsetTransformForPin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 73 · function

```
FTransform FRigUnit::DetermineOffsetTransformForPin(const FString & InPinPath,void * InUserContext) const
```

AST · строки 73–73

```
73 Возвращает FTransform::Identity
```

<a id="sym-43315"></a>

## FRigUnit::GetMethodName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 76 · function

```
FName FRigUnit::GetMethodName()
```

AST · строки 76–80

```
78 Объявляет — static const FLazyName MethodName = FRigVMStruct::ExecuteName;
79 Возвращает MethodName
```

<a id="sym-43316"></a>

## FRigUnit::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 84 · prototype

```
bool FRigUnit::GetDirectManipulationTargets(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,URigHierarchy * InHierarchy,TArray<FRigDirectManipulationTarget> & InOutTargets,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38166)

Комментарий исходника

```
Returns the targets for viewport posing
```

<a id="sym-43317"></a>

## FRigUnit::ConfigureDirectManipulationControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 87 · prototype

```
void FRigUnit::ConfigureDirectManipulationControl(const URigVMUnitNode * InNode,TSharedPtr<FRigDirectManipulationInfo> InInfo,FRigControlSettings & InOutSettings,FRigControlValue & InOutValue) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38169)

Комментарий исходника

```
Optionally configures a control's settings and value for a given target
```

<a id="sym-43318"></a>

## FRigUnit::UpdateHierarchyForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 90 · prototype

```
bool FRigUnit::UpdateHierarchyForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38170)

Комментарий исходника

```
Sets a control's pose to represent this viewport pose target
```

<a id="sym-43319"></a>

## FRigUnit::UpdateDirectManipulationFromHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 93 · prototype

```
bool FRigUnit::UpdateDirectManipulationFromHierarchy(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

[Разбор связанной реализации](symbols-0039.md#sym-38171)

Комментарий исходника

```
Sets the values on this node based on a viewport pose
```

<a id="sym-43320"></a>

## FRigUnit::GetPinsForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 96 · prototype

```
TArray<const URigVMPin * > FRigUnit::GetPinsForDirectManipulation(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38172)

Комментарий исходника

```
returns a list of pins affected by the viewport pose
```

<a id="sym-43321"></a>

## FRigUnit::PerformDebugDrawingForDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 99 · prototype

```
void FRigUnit::PerformDebugDrawingForDirectManipulation(const URigVMUnitNode * InNode,TSharedPtr<FStructOnScope> InInstance,FControlRigExecuteContext & InContext,TSharedPtr<FRigDirectManipulationInfo> InInfo) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38173)

Комментарий исходника

```
Allows the node to draw debug drawing during a manipulation
```

<a id="sym-43322"></a>

## FRigUnit::AddDirectManipulationTarget_Internal

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 103 · prototype

```
bool FRigUnit::AddDirectManipulationTarget_Internal(TArray<FRigDirectManipulationTarget> & InOutTargets,const URigVMPin * InPin,const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0039.md#sym-38167)

<a id="sym-43323"></a>

## FRigUnit::FindStructPropertyAndTargetMemory

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 104 · prototype

```
TTuple<const FStructProperty *,uint8 * > FRigUnit::FindStructPropertyAndTargetMemory(TSharedPtr<FStructOnScope> InInstance,const UScriptStruct * InStruct,const FString & InPinPath)
```

[Разбор связанной реализации](symbols-0039.md#sym-38168)

<a id="sym-43324"></a>

## FRigUnitMutable::FRigUnitMutable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 114 · function

```
FRigUnitMutable::FRigUnitMutable()
```

AST · строки 114–116

```
115 Инициализирует — : FRigUnit()
116 Пустое тело функции.
```

<a id="sym-43325"></a>

## FRigDirectManipulationInfo::FRigDirectManipulationInfo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 129 · function

```
FRigDirectManipulationInfo::FRigDirectManipulationInfo()
```

AST · строки 129–136

```
130 Инициализирует — : bInitialized(false) , Target() , ControlKey(NAME_None, ERigElementType::Control) , OffsetTransform(FTransform::Identity)
135 Вызывает Reset()
```

<a id="sym-43326"></a>

## FRigDirectManipulationInfo::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnit.h, строка 138 · function

```
void FRigDirectManipulationInfo::Reset()
```

AST · строки 138–144

```
140 Записывает в bInitialized значение false
141 Записывает в OffsetTransform значение FTransform::Identity
142 Вызывает Transforms.Reset()
143 Вызывает Transforms.Add(FTransform::Identity)
```

<a id="sym-43327"></a>

## FRigHierarchySettings::FRigHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 53 · function

```
FRigHierarchySettings::FRigHierarchySettings()
```

AST · строки 53–57

```
54 Инициализирует — : ElementNameDisplayMode(EElementNameDisplayMode::Auto) , ProceduralElementLimit(2000)
56 Пустое тело функции.
```

<a id="sym-43328"></a>

## FRigHierarchySettings::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 59 · function

```
bool FRigHierarchySettings::operator ==(const FRigHierarchySettings & InOther) const
```

AST · строки 59–63

```
61 Возвращает ElementNameDisplayMode == InOther.ElementNameDisplayMode && ProceduralElementLimit == InOther.ProceduralElementLimit
```

<a id="sym-43329"></a>

## FRigUnitContext::FRigUnitContext

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 78 · function

```
FRigUnitContext::FRigUnitContext()
```

AST · строки 78–84

```
79 Инициализирует — : AnimAttributeContainer(nullptr) , DataSourceRegistry(nullptr) , InteractionType((uint8)EControlRigInteractionType::None) , ElementsBeingInteracted()
83 Пустое тело функции.
```

<a id="sym-43330"></a>

## FRigUnitContext::RequestDataSource

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 111 · function

```
T * FRigUnitContext::RequestDataSource(const FName & InName) const
```

AST · строки 111–118

```
113 Если (DataSourceRegistry == nullptr)
115   Возвращает nullptr
117 Возвращает DataSourceRegistry->RequestSource<T>(InName)
```

<a id="sym-43331"></a>

## FRigUnitContext::IsInteracting

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 123 · function

```
bool FRigUnitContext::IsInteracting() const
```

AST · строки 123–126

```
125 Возвращает InteractionType != (uint8)EControlRigInteractionType::None
```

<a id="sym-43332"></a>

## FControlRigExecuteContext::FControlRigExecuteContext

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 136 · function

```
FControlRigExecuteContext::FControlRigExecuteContext()
```

AST · строки 136–145

```
137 Инициализирует — : FRigVMExecuteContext() , Hierarchy(nullptr) , ControlRig(nullptr) , RigModulePrefix() , RigModulePrefixHash(0) , RigModuleInstance(nullptr) , Records(&RecordsStorage)
144 Пустое тело функции.
```

<a id="sym-43333"></a>

## FControlRigExecuteContext::Copy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 147 · function

```
void FControlRigExecuteContext::Copy(const FRigVMExecuteContext * InOtherContext)
```

AST · строки 147–154

```
149 Вызывает Super::Copy(InOtherContext)
151 Объявляет — const FControlRigExecuteContext* OtherContext = (const FControlRigExecuteContext*)InOtherContext;
152 Записывает в Hierarchy значение OtherContext->Hierarchy
153 Записывает в ControlRig значение OtherContext->ControlRig
```

<a id="sym-43334"></a>

## FControlRigExecuteContext::FindUserData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 159 · function

```
const UNameSpacedUserData * FControlRigExecuteContext::FindUserData(const FString & InNameSpace) const
```

AST · строки 159–178

```
163 Цикл — for(int32 Index = AssetUserData.Num() - 1; AssetUserData.IsValidIndex(Index); Index--)
165   Если (!IsValid(AssetUserData[Index]))
167     Переходит к следующей итерации — continue;
169   Если (const UNameSpacedUserData* NameSpacedUserData = Cast<UNameSpacedUserData>(AssetUserData[Index]))
171     Если (NameSpacedUserData->NameSpace.Equals(InNameSpace, ESearchCase::CaseSensitive))
173       Возвращает NameSpacedUserData
177 Возвращает nullptr
```

<a id="sym-43335"></a>

## FControlRigExecuteContext::IsRunningAConstructionEvent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 183 · prototype

```
bool FControlRigExecuteContext::IsRunningAConstructionEvent() const
```

[Разбор связанной реализации](symbols-0039.md#sym-38174)

Комментарий исходника

```
Returns true if the event currently running is considered a construction or post-construction event
```

<a id="sym-43336"></a>

## FControlRigExecuteContext::IsRigModule

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 188 · function

```
bool FControlRigExecuteContext::IsRigModule() const
```

AST · строки 188–191

```
190 Возвращает !GetRigModulePrefix().IsEmpty()
```

<a id="sym-43337"></a>

## FControlRigExecuteContext::GetRigModulePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 196 · function

```
const FString & FControlRigExecuteContext::GetRigModulePrefix() const
```

Границы Ctags · строки 196–199

```
198 Возвращает RigModulePrefix
```

<a id="sym-43338"></a>

## FControlRigExecuteContext::GetRigRootModulePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 204 · function

```
const FString & FControlRigExecuteContext::GetRigRootModulePrefix() const
```

Границы Ctags · строки 204–207

```
206 Возвращает RigRootModulePrefix
```

<a id="sym-43339"></a>

## FControlRigExecuteContext::GetRigParentModulePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 212 · function

```
const FString & FControlRigExecuteContext::GetRigParentModulePrefix() const
```

Границы Ctags · строки 212–215

```
214 Возвращает RigParentModulePrefix
```

<a id="sym-43340"></a>

## FControlRigExecuteContext::GetElementModulePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 220 · prototype

```
const FString & FControlRigExecuteContext::GetElementModulePrefix(ERigMetaDataNameSpace InNameSpaceType) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38175)

Комментарий исходника

```
Returns the namespace given a namespace type
```

<a id="sym-43341"></a>

## FControlRigExecuteContext::GetRigModuleInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 225 · function

```
const FRigModuleInstance * FControlRigExecuteContext::GetRigModuleInstance() const
```

AST · строки 225–228

```
227 Возвращает RigModuleInstance
```

<a id="sym-43342"></a>

## FControlRigExecuteContext::GetRigModuleInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 233 · prototype

```
const FRigModuleInstance * FControlRigExecuteContext::GetRigModuleInstance(ERigMetaDataNameSpace InNameSpaceType) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38176)

Комментарий исходника

```
Returns the module this unit is running inside of (or nullptr)
```

<a id="sym-43343"></a>

## FControlRigExecuteContext::AdaptMetadataName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 238 · prototype

```
FName FControlRigExecuteContext::AdaptMetadataName(ERigMetaDataNameSpace InNameSpaceType,const FName & InMetadataName) const
```

[Разбор связанной реализации](symbols-0039.md#sym-38177)

Комментарий исходника

```
Adapts a metadata name according to rig module namespace.
```

<a id="sym-43344"></a>

## FControlRigExecuteContext::DECLARE_DELEGATE_FourParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 243 · prototype

```
FControlRigExecuteContext::DECLARE_DELEGATE_FourParams(FOnAddShapeLibrary,const FControlRigExecuteContext * InContext,const FString &,UControlRigShapeLibrary *,bool)
```

Явное объявление · строки 243–243

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddShapeLibrary,const FControlRigExecuteContext * InContext,const FString &,UControlRigShapeLibrary *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-43345"></a>

## FControlRigExecuteContext::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 246 · prototype

```
FControlRigExecuteContext::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShapeExists,const FName &)
```

Явное объявление · строки 246–246

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShapeExists,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-43346"></a>

## FControlRigExecuteContext::AddReadInstructionRecord

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 253 · function

```
void FControlRigExecuteContext::AddReadInstructionRecord(const FInstructionRecord & InRecord) const
```

AST · строки 253–258

```
255 Вызывает check(Records)
256 Вызывает Records->ReadRecords.Add(InRecord)
257 Записывает в Records->ReadRecordsHash значение HashCombine(Records->ReadRecordsHash, GetTypeHash(InRecord))
```

<a id="sym-43347"></a>

## FControlRigExecuteContext::AddWrittenInstructionRecord

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 260 · function

```
void FControlRigExecuteContext::AddWrittenInstructionRecord(const FInstructionRecord & InRecord) const
```

AST · строки 260–265

```
262 Вызывает check(Records)
263 Вызывает Records->WrittenRecords.Add(InRecord)
264 Записывает в Records->WrittenRecordsHash значение HashCombine(Records->WrittenRecordsHash, GetTypeHash(InRecord))
```

<a id="sym-43348"></a>

## FControlRigExecuteContext::ResetInstructionRecords

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 267 · function

```
void FControlRigExecuteContext::ResetInstructionRecords() const
```

AST · строки 267–274

```
271 Вызывает RecordsStorage.ReadRecords.Reset()
272 Вызывает RecordsStorage.WrittenRecords.Reset()
273 Записывает в RecordsStorage.ReadRecordsHash значение RecordsStorage.WrittenRecordsHash = 0
```

<a id="sym-43349"></a>

## FControlRigExecuteContext::GetInstructionRecordsHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 276 · function

```
uint32 FControlRigExecuteContext::GetInstructionRecordsHash() const
```

AST · строки 276–280

```
278 Вызывает check(Records)
279 Возвращает HashCombine(Records->ReadRecordsHash, Records->WrittenRecordsHash)
```

<a id="sym-43350"></a>

## FControlRigExecuteContext::GetInstructionRecords

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 282 · function

```
const FInstructionRecordContainer & FControlRigExecuteContext::GetInstructionRecords() const
```

Границы Ctags · строки 282–286

```
284 Вызывает check(Records)
285 Возвращает *Records
```

<a id="sym-43351"></a>

## FControlRigExecuteContext::Report

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 289 · function

```
void FControlRigExecuteContext::Report(const FRigVMLogSettings & InLogSettings,const FName & InFunctionName,int32 InInstructionIndex,const FString & InMessage) const
```

AST · строки 289–301

```
291 Объявляет — const FString& Prefix = GetRigModulePrefix();
292 Если (!Prefix.IsEmpty())
294   Объявляет — const FString Name = FString::Printf(TEXT("%s %s"), *Prefix, *InFunctionName.ToString());
295   Вызывает FRigVMExecuteContext::Report(InLogSettings, *Name, InInstructionIndex, InMessage)
297 Иначе
299   Вызывает FRigVMExecuteContext::Report(InLogSettings, InFunctionName, InInstructionIndex, InMessage)
```

<a id="sym-43352"></a>

## FControlRigExecuteContextRigModuleGuard::FControlRigExecuteContextRigModuleGuard

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 321 · prototype

```
UE_API FControlRigExecuteContextRigModuleGuard::FControlRigExecuteContextRigModuleGuard(FControlRigExecuteContext & InContext,const UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0039.md#sym-38178)

<a id="sym-43353"></a>

## FControlRigExecuteContextRigModuleGuard::FControlRigExecuteContextRigModuleGuard

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 322 · prototype

```
UE_API FControlRigExecuteContextRigModuleGuard::FControlRigExecuteContextRigModuleGuard(FControlRigExecuteContext & InContext,const FString & InNewModulePrefix,const FString & InNewParentModulePrefix,const FString & InNewRootModulePrefix)
```

[Разбор связанной реализации](symbols-0039.md#sym-38179)

<a id="sym-43354"></a>

## FControlRigExecuteContextRigModuleGuard::~FControlRigExecuteContextRigModuleGuard

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitContext.h, строка 323 · prototype

```
UE_API FControlRigExecuteContextRigModuleGuard::~FControlRigExecuteContextRigModuleGuard()
```

[Разбор связанной реализации](symbols-0039.md#sym-38180)

<a id="sym-43355"></a>

## FControlRigUnitTestBase::FControlRigUnitTestBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitTest.h, строка 15 · function

```
FControlRigUnitTestBase::FControlRigUnitTestBase(const FString & InName,bool bIsComplex)
```

AST · строки 15–20

```
16 Инициализирует — : FRigVMStructTestBase<FControlRigExecuteContext>(InName, bIsComplex) , Hierarchy(nullptr) , Controller(nullptr)
19 Пустое тело функции.
```

<a id="sym-43356"></a>

## FControlRigUnitTestBase::~FControlRigUnitTestBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitTest.h, строка 22 · function

```
FControlRigUnitTestBase::~FControlRigUnitTestBase()
```

AST · строки 22–29

```
24 Если (Hierarchy.IsValid())
27   Вызывает Hierarchy->RemoveFromRoot()
```

<a id="sym-43357"></a>

## FControlRigUnitTestBase::Initialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/RigUnitTest.h, строка 31 · function

```
void FControlRigUnitTestBase::Initialize()
```

AST · строки 31–44

```
33 Вызывает FRigVMStructTestBase<FControlRigExecuteContext>::Initialize()
35 Если (!Hierarchy)
37   Записывает в Hierarchy значение NewObject<URigHierarchy>()
38   Записывает в Controller значение Hierarchy->GetController(true)
40   Вызывает Hierarchy->AddToRoot()
43 Записывает в ExecuteContext.Hierarchy значение Hierarchy.Get()
```

<a id="sym-43358"></a>

## FRigUnit_PointSimulation_DebugSettings::FRigUnit_PointSimulation_DebugSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_PointSimulation.h, строка 21 · function

```
FRigUnit_PointSimulation_DebugSettings::FRigUnit_PointSimulation_DebugSettings()
```

AST · строки 21–29

```
23 Записывает в bEnabled значение false
24 Записывает в Scale значение 1.f
25 Записывает в CollisionScale значение 50.f
26 Записывает в bDrawPointsAsSpheres значение false
27 Записывает в Color значение FLinearColor::Blue
28 Записывает в WorldOffset значение FTransform::Identity
```

<a id="sym-43359"></a>

## FRigUnit_PointSimulation_BoneTarget::FRigUnit_PointSimulation_BoneTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_PointSimulation.h, строка 73 · function

```
FRigUnit_PointSimulation_BoneTarget::FRigUnit_PointSimulation_BoneTarget()
```

AST · строки 73–77

```
75 Записывает в Bone значение NAME_None
76 Записывает в TranslationPoint значение PrimaryAimPoint = SecondaryAimPoint = INDEX_NONE
```

<a id="sym-43360"></a>

## FRigUnit_PointSimulation::FRigUnit_PointSimulation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_PointSimulation.h, строка 127 · function

```
FRigUnit_PointSimulation::FRigUnit_PointSimulation()
```

AST · строки 127–138

```
129 Записывает в SimulatedStepsPerSecond значение 60.f
130 Записывает в IntegratorType значение ERigVMSimPointIntegrateType::Verlet
131 Записывает в VerletBlend значение 4.f
132 Записывает в bLimitLocalPosition значение true
133 Записывает в bPropagateToChildren значение true
134 Записывает в PrimaryAimAxis значение FVector(1.f, 0.f, 0.f)
135 Записывает в SecondaryAimAxis значение FVector(0.f, 1.f, 0.f)
136 Записывает в DebugSettings значение FRigUnit_PointSimulation_DebugSettings()
137 Записывает в Bezier значение FRigVMFourPointBezier()
```

<a id="sym-43361"></a>

## FRigUnit_PointSimulation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_PointSimulation.h, строка 140 · prototype

```
FRigUnit_PointSimulation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43362"></a>

## FRigUnit_PointSimulation::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_PointSimulation.h, строка 209 · prototype

```
FRigUnit_PointSimulation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43363"></a>

## FRigUnit_SpringInterp::FRigUnit_SpringInterp

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 19 · function

```
FRigUnit_SpringInterp::FRigUnit_SpringInterp()
```

AST · строки 19–26

```
21 Записывает в Current значение Target = Result = 0.0f
22 Записывает в Stiffness значение 10.0f
23 Записывает в CriticalDamping значение 2.0f
24 Записывает в Mass значение 10.0f
25 Записывает в SpringState значение FFloatSpringState()
```

<a id="sym-43364"></a>

## FRigUnit_SpringInterp::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 28 · prototype

```
FRigUnit_SpringInterp::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43365"></a>

## FRigUnit_SpringInterp::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 52 · prototype

```
FRigUnit_SpringInterp::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43366"></a>

## FRigUnit_SpringInterpVector::FRigUnit_SpringInterpVector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 64 · function

```
FRigUnit_SpringInterpVector::FRigUnit_SpringInterpVector()
```

AST · строки 64–71

```
66 Записывает в Current значение Target = Result = FVector::ZeroVector
67 Записывает в Stiffness значение 10.0f
68 Записывает в CriticalDamping значение 2.0f
69 Записывает в Mass значение 10.0f
70 Записывает в SpringState значение FVectorSpringState()
```

<a id="sym-43367"></a>

## FRigUnit_SpringInterpVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 73 · prototype

```
FRigUnit_SpringInterpVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43368"></a>

## FRigUnit_SpringInterpVector::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 97 · prototype

```
FRigUnit_SpringInterpVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43369"></a>

## FRigUnit_SpringInterpV2::FRigUnit_SpringInterpV2

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 109 · function

```
FRigUnit_SpringInterpV2::FRigUnit_SpringInterpV2()
```

AST · строки 109–119

```
111 Записывает в bUseCurrentInput значение false
112 Записывает в Current значение Target = Velocity = Result = SimulatedResult = 0.0f
113 Записывает в Strength значение 4.0f
114 Записывает в CriticalDamping значение 1.0f
115 Записывает в TargetVelocityAmount значение 0.0f
116 Записывает в bInitializeFromTarget значение false
117 Записывает в Force значение 0.0f
118 Записывает в SpringState значение FFloatSpringState()
```

<a id="sym-43370"></a>

## FRigUnit_SpringInterpV2::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 121 · prototype

```
FRigUnit_SpringInterpV2::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43371"></a>

## FRigUnit_SpringInterpVectorV2::FRigUnit_SpringInterpVectorV2

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 199 · function

```
FRigUnit_SpringInterpVectorV2::FRigUnit_SpringInterpVectorV2()
```

AST · строки 199–209

```
201 Записывает в bUseCurrentInput значение false
202 Записывает в Current значение Target = Velocity = Result = SimulatedResult = FVector::ZeroVector
203 Записывает в Strength значение 4.0f
204 Записывает в CriticalDamping значение 1.0f
205 Записывает в TargetVelocityAmount значение 0.0f
206 Записывает в bInitializeFromTarget значение false
207 Записывает в Force значение FVector::ZeroVector
208 Записывает в SpringState значение FVectorSpringState()
```

<a id="sym-43372"></a>

## FRigUnit_SpringInterpVectorV2::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 211 · prototype

```
FRigUnit_SpringInterpVectorV2::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43373"></a>

## FRigUnit_SpringInterpQuaternionV2::FRigUnit_SpringInterpQuaternionV2

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 290 · function

```
FRigUnit_SpringInterpQuaternionV2::FRigUnit_SpringInterpQuaternionV2()
```

AST · строки 290–301

```
292 Записывает в bUseCurrentInput значение false
293 Записывает в Current значение Target = Result = SimulatedResult = FQuat::Identity
294 Записывает в AngularVelocity значение FVector::ZeroVector
295 Записывает в Strength значение 4.0f
296 Записывает в CriticalDamping значение 1.0f
297 Записывает в TargetVelocityAmount значение 0.0f
298 Записывает в bInitializeFromTarget значение false
299 Записывает в Torque значение FVector::ZeroVector
300 Записывает в SpringState значение FQuaternionSpringState()
```

<a id="sym-43374"></a>

## FRigUnit_SpringInterpQuaternionV2::RIGVM_METHOD

Plugins/Animation/ControlRig/Source/ControlRig/Public/Units/Simulation/RigUnit_SpringInterp.h, строка 303 · prototype

```
FRigUnit_SpringInterpQuaternionV2::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-43375"></a>

## UAnimGraphNode_ControlRig::UAnimGraphNode_ControlRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 24 · function

```
UAnimGraphNode_ControlRig::UAnimGraphNode_ControlRig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–32

```
25 Инициализирует — : Super(ObjectInitializer) , ControlRigIOMapping(MakeShared<FControlRigIOMapping>(Node.InputMapping, Node.OutputMapping, CustomPinProperties))
28 Вызывает ControlRigIOMapping->GetOnPinCheckStateChangedDelegate().BindUObject(this, &UAnimGraphNode_ControlRig::OnPropertyExposeCheckboxChanged)
29 Вызывает ControlRigIOMapping->GetOnVariableMappingChanged().BindUObject(this, &UAnimGraphNode_ControlRig::OnVariableMappingChanged)
30 Вызывает ControlRigIOMapping->GetOnGetTargetSkeletonDelegate().BindUObject(this, &UAnimGraphNode_ControlRig::GetTargetSkeleton)
31 Вызывает ControlRigIOMapping->GetOnGetTargetAssetReferenceDelegate().BindUObject(this, &UAnimGraphNode_ControlRig::GetTargetAssetReference)
```

<a id="sym-43376"></a>

## UAnimGraphNode_ControlRig::GetNodeTitle

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 34 · function

```
FText UAnimGraphNode_ControlRig::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ControlRig_Title", "Control Rig". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–38

```
37 Возвращает LOCTEXT("AnimGraphNode_ControlRig_Title", "Control Rig")
```

<a id="sym-43377"></a>

## UAnimGraphNode_ControlRig::GetTooltipText

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 40 · function

```
FText UAnimGraphNode_ControlRig::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ControlRig_Tooltip", "Evaluates a control rig". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–44

```
43 Возвращает LOCTEXT("AnimGraphNode_ControlRig_Tooltip", "Evaluates a control rig")
```

<a id="sym-43378"></a>

## UAnimGraphNode_ControlRig::CreateCustomPins

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 46 · function

```
void UAnimGraphNode_ControlRig::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

AST с фрагментами · строки 46–253

```
48 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
51 Вызывает ControlRigIOMapping->RebuildExposedProperties()
55 Объявляет — UClass* TargetClass = GetTargetSkeletonClass();
57 Если (!TargetClass)
60   Завершает вызов без значения
64 Объявляет — const UEdGraphSchema_K2* Schema = CastChecked<UEdGraphSchema_K2>(GetSchema());
67 Объявляет — const UAnimationGraphSchema* AnimGraphDefaultSchema = GetDefault<UAnimationGraphSchema>();
69 Ветка препроцессора — #if WITH_EDITOR
72   Объявляет — FControlRigAssetStrongReference AssetReference = GetTargetAssetReference();
73   Если (AssetReference.IsValid())
75     Если (UObject* ReferencedObj = AssetReference.GetEditorAsset())
77       Если (ReferencedObj->HasAllFlags(RF_NeedPostLoad))
79         Если (OldPins)
81           Перебор — for (UEdGraphPin* OldPin : *OldPins)
84             Объявляет — const bool bIsSubPin = OldPin->ParentPin && OldPin->ParentPin->bHidden;
85             Если (bIsSubPin)
87               Переходит к следующей итерации — continue;
90             Объявляет — bool bFound = false;
91             Перебор — for (UEdGraphPin* CurrentPin : Pins)
93               Если (CurrentPin->GetFName() == OldPin->GetFName())
95                 Если (CurrentPin->PinType == OldPin->PinType || AnimGraphDefaultSchema->ArePinTypesCompatible(CurrentPin->PinType, OldPin->PinType))
98                   Записывает в bFound значение true
99                   Выходит из ближайшего цикла или switch — break;
105             Если (!bFound)
107               Объявляет — FName PropertyName = OldPin->GetFName();
108               Объявляет — UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Input, OldPin->PinType, PropertyName);
109               Записывает в NewPin->PinFriendlyName значение OldPin->PinFriendlyName
118               Вызывает AnimGraphDefaultSchema->SetPinAutogeneratedDefaultValueBasedOnType(NewPin)
120               Вызывает AnimGraphDefaultSchema->ResetPinToAutogeneratedDefaultValue(NewPin, false)
122               Вызывает CustomizePinData(NewPin, PropertyName, INDEX_NONE)
126         Завершает вызов без значения
134 Объявляет — TSet<FName> BeginExposableNames;
135 Объявляет — TSet<FName> CurrentlyExposedNames;
136 Перебор — for(const FOptionalPinFromProperty& OptionalPin : CustomPinProperties)
138   Вызывает BeginExposableNames.Add(OptionalPin.PropertyName)
140   Если (OptionalPin.bShowPin)
142     Вызывает CurrentlyExposedNames.Add(OptionalPin.PropertyName)
146 Перебор — for (const TPair<FName, FRigVMExternalVariable>& VariablePair : ControlRigIOMapping->GetInputVariables())
148   Объявляет — FName PropertyName = VariablePair.Key;
149   Вызывает BeginExposableNames.Remove(PropertyName)
151   Если (CurrentlyExposedNames.Contains(PropertyName))
153     Объявляет — const FRigVMExternalVariable& Variable = VariablePair.Value;
155     Объявляет — FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromExternalVariable(Variable);
156     Если (!PinType.PinCategory.IsValid())
158       Переходит к следующей итерации — continue;
161     Объявляет — UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Input, PinType, PropertyName);
162     Записывает в NewPin->PinFriendlyName значение FText::FromName(PropertyName)
171     Вызывает AnimGraphDefaultSchema->SetPinAutogeneratedDefaultValueBasedOnType(NewPin)
175     Вызывает AnimGraphDefaultSchema->ResetPinToAutogeneratedDefaultValue(NewPin, false)
179     Если (Variable.IsValid(false))
181       Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = AssetReference.GetExternalVariables();
182       Перебор — for (FRigVMExternalVariable& ExternalVariable : ExternalVariables)
184         Объявляет — const FProperty* Property = ExternalVariable.GetProperty();
185         Если (Property->GetFName() == PropertyName)
187           Объявляет — FString DefaultValue;
191           Вызывает FBlueprintEditorUtils::PropertyValueToString_Direct(Property, Variable.GetMemory(), DefaultValue, this)
193           Если (!DefaultValue.IsEmpty())
195             Вызывает AnimGraphDefaultSchema->TrySetDefaultValue(*NewPin, DefaultValue)
202     Вызывает CustomizePinData(NewPin, PropertyName, INDEX_NONE)
206 Объявляет — const TArray<FControlRigIOMapping::FControlsInfo>& Controls = ControlRigIOMapping->GetControls();
207 Перебор — for (const FControlRigIOMapping::FControlsInfo& ControlInfo : Controls)
209   Объявляет — const FName ControlName = ControlInfo.Name;
210   Вызывает BeginExposableNames.Remove(ControlName)
212   Если (CurrentlyExposedNames.Contains(ControlName))
214     Объявляет — const FEdGraphPinType PinType = ControlInfo.PinType;
215     Если (!PinType.PinCategory.IsValid())
217       Переходит к следующей итерации — continue;
220     Объявляет — UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Input, PinType, ControlName);
221     Записывает в NewPin->PinFriendlyName значение FText::FromName(ControlInfo.Name)
230     Вызывает AnimGraphDefaultSchema->SetPinAutogeneratedDefaultValueBasedOnType(NewPin)
234     Вызывает AnimGraphDefaultSchema->ResetPinToAutogeneratedDefaultValue(NewPin, false)
237     Объявляет — const FString DefaultValue = ControlInfo.DefaultValue;
238     Если (!DefaultValue.IsEmpty())
240       Вызывает AnimGraphDefaultSchema->TrySetDefaultValue(*NewPin, DefaultValue)
244     Вызывает CustomizePinData(NewPin, ControlName, INDEX_NONE)
249 Перебор — for (FName& RemovedPropertyName : BeginExposableNames)
251   Вызывает CustomPinProperties.RemoveAll([RemovedPropertyName](const FOptionalPinFromProperty& InOptionalPin) { return InOptionalPin.PropertyName == RemovedPropertyName; })
```

<a id="sym-43379"></a>

## UAnimGraphNode_ControlRig::CreateCustomPins::__anona4cfd5c90102

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 251 · function

```
UAnimGraphNode_ControlRig::CreateCustomPins::__anona4cfd5c90102(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — [RemovedPropertyName]
251 Возвращает InOptionalPin.PropertyName == RemovedPropertyName
```

<a id="sym-43380"></a>

## UAnimGraphNode_ControlRig::ValidateAnimNodeDuringCompilation

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 255 · function

```
void UAnimGraphNode_ControlRig::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 255–297

```
257 Объявляет — FControlRigAssetStrongReference AssetReference = GetTargetAssetReference();
258 Если (AssetReference.IsValid())
260   Объявляет — URigHierarchy* Hierarchy = nullptr;
261   Если (FControlRigAssetInterfacePtr EditorAsset = AssetReference.GetEditorAsset())
263     Записывает в Hierarchy значение EditorAsset->GetHierarchy()
265   Если (Hierarchy)
267     Если (ForSkeleton)
269       Объявляет — const FReferenceSkeleton& ReferenceSkeleton = ForSkeleton->GetReferenceSkeleton();
270       Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = ReferenceSkeleton.GetRefBoneInfo();
272       Перебор — for (const FMeshBoneInfo& BoneInfo : BoneInfos)
274         Объявляет — const FRigElementKey BoneKey(BoneInfo.Name, ERigElementType::Bone);
275         Если (Hierarchy->Contains(BoneKey))
277           Объявляет — const FRigElementKey ParentKey = Hierarchy->GetFirstParent(BoneKey);
279           Объявляет — FName DesiredParentName = NAME_None;
280           Если (BoneInfo.ParentIndex != INDEX_NONE)
282             Записывает в DesiredParentName значение BoneInfos[BoneInfo.ParentIndex].Name
285           Если (DesiredParentName != ParentKey.Name)
287             Объявляет — FString Message = FString::Printf(TEXT("@@ - Hierarchy discrepancy for bone '%s' - different parents on Control Rig vs SkeletalMesh."), *BoneInfo.Name.ToString());
288             Вызывает MessageLog.Warning(*Message, this)
296 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-43381"></a>

## UAnimGraphNode_ControlRig::Serialize

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 299 · function

```
void UAnimGraphNode_ControlRig::Serialize(FArchive & Ar)
```

AST · строки 299–315

```
302 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
303 Если (Ar.IsLoading())
305   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
306   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
310     Записывает в Node.AlphaBoolBlend.BlendOption значение EAlphaBlendOption::Linear
314 Вызывает Super::Serialize(Ar)
```

<a id="sym-43382"></a>

## UAnimGraphNode_ControlRig::CustomizeDetails

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 317 · function

```
void UAnimGraphNode_ControlRig::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 317–362

```
319 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
321 Вызывает Super::CustomizeDetails(DetailBuilder)
323 Если (!ControlRigIOMapping->CreateVariableMappingWidget(DetailBuilder))
325   Завершает вызов без значения
328 Объявляет — TSharedRef<IPropertyHandle> ClassHandle = DetailBuilder.GetProperty(TEXT("Node.ControlRigAssetReference"), GetClass());
329 Если (ClassHandle->IsValidHandle())
331   Вызывает ClassHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateUObject(this, &UAnimGraphNode_ControlRig::OnInstanceClassChanged, &DetailBuilder))
337 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(FName(TEXT("Node")), GetClass());
339 Если (Node.AlphaInputType != EAnimAlphaInputType::Bool)
341   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ControlRig, bAlphaBoolEnabled)))
342   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ControlRig, AlphaBoolBlend)))
345 Если (Node.AlphaInputType != EAnimAlphaInputType::Float)
347   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ControlRig, Alpha)))
348   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ControlRig, AlphaScaleBias)))
351 Если (Node.AlphaInputType != EAnimAlphaInputType::Curve)
353   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ControlRig, AlphaCurveName)))
356 Если ((Node.AlphaInputType != EAnimAlphaInputType::Float) && (Node.AlphaInputType != EAnimAlphaInputType::Curve))
359   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ControlRig, AlphaScaleBiasClamp)))
```

<a id="sym-43383"></a>

## UAnimGraphNode_ControlRig::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 364 · function

```
void UAnimGraphNode_ControlRig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 364–425

```
366 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
368 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
370 Объявляет — bool bRequiresNodeReconstruct = false;
371 Объявляет — FProperty* ChangedProperty = PropertyChangedEvent.Property;
373 Если (ChangedProperty)
375   Если (ChangedProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimNode_ControlRig, ControlRigAssetReference))
377     Записывает в bRequiresNodeReconstruct значение true
378     Вызывает ControlRigIOMapping->RebuildExposedProperties()
381   Если (ChangedProperty->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ControlRig, AlphaInputType))
383     Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeAlphaInputType", "Change Alpha Input Type"));
384     Вызывает Modify()
387     Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
389       Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
390       Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ControlRig, Alpha))
392         Если (Node.AlphaInputType != EAnimAlphaInputType::Float)
394           Вызывает Pin->BreakAllPinLinks()
395           Вызывает RemoveBindings(Pin->PinName)
398       Иначе
398         Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ControlRig, bAlphaBoolEnabled))
400           Если (Node.AlphaInputType != EAnimAlphaInputType::Bool)
402             Вызывает Pin->BreakAllPinLinks()
403             Вызывает RemoveBindings(Pin->PinName)
406         Иначе
406           Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ControlRig, AlphaCurveName))
408             Если (Node.AlphaInputType != EAnimAlphaInputType::Curve)
410               Вызывает Pin->BreakAllPinLinks()
411               Вызывает RemoveBindings(Pin->PinName)
416     Записывает в bRequiresNodeReconstruct значение true
420 Если (bRequiresNodeReconstruct)
422   Вызывает ReconstructNode()
423   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-43384"></a>

## UAnimGraphNode_ControlRig::PostReconstructNode

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 427 · function

```
void UAnimGraphNode_ControlRig::PostReconstructNode()
```

AST · строки 427–501

```
430 Ветка препроцессора — #if WITH_EDITOR
431   Если (!IsTemplate())
433     Объявляет — static UScriptStruct* VectorStruct = TBaseStructure<FVector>::Get();
434     Объявляет — static UScriptStruct* TransformStruct = TBaseStructure<FTransform>::Get();
437     Перебор — for (UEdGraphPin* CurrentPin : Pins)
439       Объявляет — const FName& PinCategory = CurrentPin->PinType.PinCategory;
443       Если (PinCategory == UEdGraphSchema_K2::PC_Struct)
445         Объявляет — const UAnimationGraphSchema* AnimGraphDefaultSchema = GetDefault<UAnimationGraphSchema>();
446         Объявляет — const FName& PinName = CurrentPin->GetFName();
448         Если (CurrentPin->PinType.PinSubCategoryObject == VectorStruct)
451           Объявляет — FVector FixVector = FVector::ZeroVector;
452           Если (FixVector.InitFromString(CurrentPin->DefaultValue))
454             Объявляет — const FString DefaultValue = FString::Printf(TEXT("%f,%f,%f"), FixVector.X, FixVector.Y, FixVector.Z);
455             Вызывает AnimGraphDefaultSchema->TrySetDefaultValue(*CurrentPin, DefaultValue)
458         Иначе
458           Если (CurrentPin->PinType.PinSubCategoryObject == TransformStruct)
461             Если (CurrentPin->DefaultValue.IsEmpty())
463               Объявляет — FTransform FixTransform = FTransform::Identity;
464               Объявляет — FString DefaultValue = FixTransform.ToString();
466               Объявляет — const FRigVMExternalVariable* RigVMExternalVariable = (CurrentPin->Direction == EGPD_Input) ? ControlRigIOMapping->GetInputVariables().Find(CurrentPin->GetFName()) : (CurrentPin->Direction == EGPD_Output) ? ControlRigIOMapping->GetOutputVariables().Find(CurrentPin->GetFName()) : nullptr;
470               Если (RigVMExternalVariable != nullptr && RigVMExternalVariable->IsValid())
472                 Объявляет — FControlRigAssetStrongReference AssetReference = GetTargetAssetReference();
473                 Если (AssetReference.IsValid())
475                   Объявляет — const FName& PropertyName = CurrentPin->GetFName();
476                   Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = AssetReference.GetExternalVariables();
477                   Перебор — for (FRigVMExternalVariable& ExternalVariable : ExternalVariables)
479                     Объявляет — const FProperty* Property = ExternalVariable.GetProperty();
480                     Если (Property->GetFName() == PropertyName)
484                       Вызывает FBlueprintEditorUtils::PropertyValueToString_Direct(Property, RigVMExternalVariable->GetMemory(), DefaultValue, this)
485                       Выходит из ближайшего цикла или switch — break;
491               Вызывает AnimGraphDefaultSchema->SetPinAutogeneratedDefaultValue(CurrentPin, DefaultValue)
492               Вызывает AnimGraphDefaultSchema->TrySetDefaultValue(*CurrentPin, DefaultValue)
500 Вызывает Super::PostReconstructNode()
```

<a id="sym-43385"></a>

## UAnimGraphNode_ControlRig::PreloadRequiredAssets

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 503 · function

```
void UAnimGraphNode_ControlRig::PreloadRequiredAssets()
```

AST с фрагментами · строки 503–528

```
505 Вызывает Super::PreloadRequiredAssets()
507 Если (UObject* CDO = Node.ControlRigAssetReference.Get())
509   Вызывает PreloadObject(CDO)
510   Объявляет — const FModularRigModel& Model = Node.ControlRigAssetReference.GetModularRigModel();
511   Вызывает Model.ForEachModule([this](const FRigModuleReference* Module) -> bool { // Need to make sure rig modules are loaded before compiling the AnimBP PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!Module->Class_DEPRECATED.IsNull()) { (void)Module->Class_DEPRECATED.LoadSynchronous(); } PRAGMA_ENABLE_DEPRECATION_WARNINGS else if (Module->ControlRigAssetReference.IsValid()) { constexpr bool bForceLoad = true; (void)Module->ControlRigAssetReference.LoadSynchronous(bForceLoad); } return true; })
```

<a id="sym-43386"></a>

## UAnimGraphNode_ControlRig::PreloadRequiredAssets::__anona4cfd5c90202

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 512 · function

```
bool UAnimGraphNode_ControlRig::PreloadRequiredAssets::__anona4cfd5c90202(const FRigModuleReference* Module)
```

Лямбда AST с фрагментами · строки 512–526

```
511 Захват лямбды — [this]
514 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!Module->Class_DEPRECATED.IsNull())
517 Операция — (void)Module->Class_DEPRECATED.LoadSynchronous()
519 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS else if (Module->ControlRigAssetReference.IsValid())
522 Объявляет — constexpr bool bForceLoad = true;
523 Операция — (void)Module->ControlRigAssetReference.LoadSynchronous(bForceLoad)
525 Возвращает true
```

<a id="sym-43387"></a>

## UAnimGraphNode_ControlRig::GetJumpTargetForDoubleClick

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 530 · function

```
UObject * UAnimGraphNode_ControlRig::GetJumpTargetForDoubleClick() const
```

AST · строки 530–539

```
532 Объявляет — const FControlRigAssetStrongReference& RigSource = GetTargetAssetReference();
533 Если (RigSource.IsValid())
535   Возвращает RigSource.GetEditorAsset()
538 Возвращает nullptr
```

<a id="sym-43388"></a>

## UAnimGraphNode_ControlRig::GetTargetSkeletonStruct

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 541 · function

```
UStruct * UAnimGraphNode_ControlRig::GetTargetSkeletonStruct() const
```

AST · строки 541–568

```
543 Объявляет — FControlRigAssetStrongReference RigSource = GetTargetAssetReference();
544 Если (RigSource.IsValid())
546   Если (RigSource.GetBlueprintClass())
548     Объявляет — UClass* GeneratedClass = RigSource.GetBlueprintClass();
549     Если (GeneratedClass && GeneratedClass->ClassGeneratedBy)
551       Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(GeneratedClass->ClassGeneratedBy);
552       Если (Blueprint)
554         Если (Blueprint->SkeletonGeneratedClass)
556           Возвращает Blueprint->SkeletonGeneratedClass
561   Если (RigSource.GetControlRigAsset())
563     Возвращает RigSource.GetVariablesStruct()
567 Возвращает nullptr
```

<a id="sym-43389"></a>

## UAnimGraphNode_ControlRig::GetTargetStruct

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 570 · function

```
UStruct * UAnimGraphNode_ControlRig::GetTargetStruct() const
```

AST · строки 570–579

```
572 Объявляет — const FControlRigAssetStrongReference& RigSource = GetTargetAssetReference();
573 Если (RigSource.IsValid())
575   Возвращает RigSource.GetVariablesStruct()
578 Возвращает nullptr
```

<a id="sym-43390"></a>

## UAnimGraphNode_ControlRig::GetTargetAssetReference

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 581 · function

```
FControlRigAssetStrongReference UAnimGraphNode_ControlRig::GetTargetAssetReference() const
```

Возвращает результат Node.GetControlRigAssetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает Node.GetControlRigAssetReference()
```

<a id="sym-43391"></a>

## UAnimGraphNode_ControlRig::CustomizePinData

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 586 · function

```
void UAnimGraphNode_ControlRig::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 586–614

```
588 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
590 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ControlRig, Alpha))
592   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Float)
594   Если (!Pin->bHidden)
596     Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBias.GetFriendlyName(Node.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName))
600 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ControlRig, bAlphaBoolEnabled))
602   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Bool)
605 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ControlRig, AlphaCurveName))
607   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Curve)
609   Если (!Pin->bHidden)
611     Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-43392"></a>

## UAnimGraphNode_ControlRig::OnPropertyExposeCheckboxChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 616 · function

```
void UAnimGraphNode_ControlRig::OnPropertyExposeCheckboxChanged(ECheckBoxState NewState,FName PropertyName)
```

AST с фрагментами · строки 616–636

```
618 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
620 Вызывает FGuardValue_Bitfield(bDisableOrphanPinSaving, true)
621 Вызывает ReconstructNode()
624 Если (NewState == ECheckBoxState::Checked)
626   Объявляет — FScopedTransaction Transaction(LOCTEXT("PropertyExposedChanged", "Expose Property to Pin"));
627   Вызывает Modify()
629   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
631   Объявляет — bool bInput = ControlRigIOMapping->IsInputProperty(PropertyName);
634   Вызывает ControlRigIOMapping->SetIOMapping(bInput, PropertyName, NAME_None)
```

<a id="sym-43393"></a>

## UAnimGraphNode_ControlRig::OnVariableMappingChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 638 · function

```
void UAnimGraphNode_ControlRig::OnVariableMappingChanged(const FName & PathName,const FName & Curve,bool bInput)
```

AST · строки 638–647

```
640 Объявляет — FScopedTransaction Transaction(LOCTEXT("VariableMappingChanged", "Change Variable Mapping"));
641 Вызывает Modify()
643 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
646 Вызывает ControlRigIOMapping->SetIOMapping(bInput, PathName, Curve)
```

<a id="sym-43394"></a>

## UAnimGraphNode_ControlRig::GetTargetSkeleton

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/AnimGraphNode_ControlRig.cpp, строка 649 · function

```
USkeleton * UAnimGraphNode_ControlRig::GetTargetSkeleton() const
```

AST · строки 649–657

```
651 Объявляет — USkeleton* TargetSkeleton = nullptr;
652 Если (UAnimBlueprint* AnimBP = CastChecked<UAnimBlueprint>(GetBlueprint()))
654   Записывает в TargetSkeleton значение AnimBP->TargetSkeleton
656 Возвращает TargetSkeleton
```

<a id="sym-43395"></a>

## FControlRigBlueprintCompiler::CanCompile

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintCompiler.cpp, строка 8 · function

```
bool FControlRigBlueprintCompiler::CanCompile(const UBlueprint * Blueprint)
```

AST с фрагментами · строки 8–18

```
10 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
12 Если (Blueprint && Blueprint->ParentClass && Blueprint->ParentClass->IsChildOf(UControlRig::StaticClass()))
14   Возвращает true
17 Возвращает false
```

<a id="sym-43396"></a>

## FControlRigBlueprintCompiler::Compile

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintCompiler.cpp, строка 20 · function

```
void FControlRigBlueprintCompiler::Compile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions,FCompilerResultsLog & Results)
```

AST с фрагментами · строки 20–26

```
22 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
24 Объявляет — FControlRigBlueprintCompilerContext Compiler(Blueprint, Results, CompileOptions);
25 Вызывает Compiler.Compile()
```

<a id="sym-43397"></a>

## FControlRigBlueprintCompilerContext::SpawnNewClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintCompiler.cpp, строка 28 · function

```
void FControlRigBlueprintCompilerContext::SpawnNewClass(const FString & NewClassName)
```

AST с фрагментами · строки 28–44

```
30 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
32 Записывает в NewRigVMBlueprintGeneratedClass значение FindObject<UControlRigBlueprintGeneratedClass>(Blueprint->GetOutermost(), *NewClassName)
34 Если (NewRigVMBlueprintGeneratedClass == nullptr)
36   Записывает в NewRigVMBlueprintGeneratedClass значение NewObject<UControlRigBlueprintGeneratedClass>(Blueprint->GetOutermost(), FName(*NewClassName), RF_Public | RF_Transactional)
38 Иначе
41   Вызывает FBlueprintCompileReinstancer::Create(NewRigVMBlueprintGeneratedClass)
43 Записывает в NewClass значение NewRigVMBlueprintGeneratedClass
```

<a id="sym-43398"></a>

## FControlRigBlueprintCompilerContext::CopyTermDefaultsToDefaultObject

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintCompiler.cpp, строка 46 · function

```
void FControlRigBlueprintCompilerContext::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

AST с фрагментами · строки 46–82

```
48 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
50 Вызывает FRigVMBlueprintCompilerContext::CopyTermDefaultsToDefaultObject(DefaultObject)
52 Объявляет — UControlRigBlueprint* ControlRigBlueprint = Cast<UControlRigBlueprint>(Blueprint);
53 Если (ControlRigBlueprint)
58   Объявляет — UControlRig* ControlRig = CastChecked<UControlRig>(DefaultObject);
62   Объявляет — TGuardValue<bool> Guard(ControlRig->GetHierarchy()->GetSuspendNotificationsFlag(), false);
63   Вызывает ControlRig->GetHierarchy()->CopyHierarchy(ControlRigBlueprint->Hierarchy)
64   Вызывает ControlRig->GetHierarchy()->ResetPoseToInitial(ERigElementType::All)
66   Ветка препроцессора — #if WITH_EDITOR
70     Вызывает ControlRigBlueprint->Hierarchy->ClearListeningHierarchy()
71     Вызывает ControlRigBlueprint->Hierarchy->RegisterListeningHierarchy(ControlRig->GetHierarchy())
76   Вызывает ControlRig->GetHierarchy()->Notify(ERigHierarchyNotification::HierarchyReset, {})
78   Записывает в ControlRig->DrawContainer значение ControlRigBlueprint->URigVMBlueprint::GetDrawContainer()
79   Записывает в ControlRig->Influences значение ControlRigBlueprint->Influences
80   Записывает в ControlRig->RigModuleSettings значение ControlRigBlueprint->RigModuleSettings
```

<a id="sym-43399"></a>

## UControlRigBlueprint::UControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 48 · function

```
UControlRigBlueprint::UControlRigBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 48–59

```
49 Инициализирует — : URigVMBlueprint(ObjectInitializer)
51 Ветка препроцессора — #if WITH_EDITORONLY_DATA
52   Записывает в GizmoLibrary_DEPRECATED значение nullptr
55 Если (GetClass() == UControlRigBlueprint::StaticClass())
57   Вызывает IControlRigEditorAssetInterface::CommonInitialization(ObjectInitializer)
```

<a id="sym-43400"></a>

## UControlRigBlueprint::UControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 61 · function

```
UControlRigBlueprint::UControlRigBlueprint()
```

Выполняет присваивание ModulesRecompilationBracket из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в ModulesRecompilationBracket значение 0
```

<a id="sym-43401"></a>

## UControlRigBlueprint::GetPreloadDependencies

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 66 · function

```
void UControlRigBlueprint::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 66–70

```
68 Вызывает URigVMBlueprint::GetPreloadDependencies(OutDeps)
69 Вызывает IControlRigEditorAssetInterface::GetPreloadDependencies(OutDeps)
```

<a id="sym-43402"></a>

## UControlRigBlueprint::Serialize

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 72 · function

```
void UControlRigBlueprint::Serialize(FArchive & Ar)
```

AST · строки 72–84

```
74 Вызывает IControlRigEditorAssetInterface::Serialize(Ar)
76 Если (Ar.IsLoading())
78   Если (Model_DEPRECATED || FunctionLibrary_DEPRECATED)
80     Объявляет — TGuardValue<bool> DisableClientNotifs(RigVMClient.bSuspendNotifications, true);
81     Вызывает RigVMClient.SetFromDeprecatedData(Model_DEPRECATED, FunctionLibrary_DEPRECATED)
```

<a id="sym-43403"></a>

## UControlRigBlueprint::RegenerateClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 86 · function

```
UClass * UControlRigBlueprint::RegenerateClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

AST · строки 86–104

```
88 Объявляет — UClass* Result = URigVMBlueprint::RegenerateClass(ClassToRegenerate, PreviousCDO);
89 Вызывает OnRegeneratedClass(ClassToRegenerate, PreviousCDO)
90 Если (UControlRigBlueprintGeneratedClass* Generated = Cast<UControlRigBlueprintGeneratedClass>(Result))
92   Записывает в Generated->PreviewSkeletalMesh значение PreviewSkeletalMesh.ToSoftObjectPath()
93   Записывает в Generated->bAllowMultipleInstances значение bAllowMultipleInstances
94   Записывает в Generated->bExposesAnimatableControls значение bExposesAnimatableControls
95   Записывает в Generated->ControlRigType значение ControlRigType
96   Записывает в Generated->ItemTypeDisplayName значение ItemTypeDisplayName
97   Записывает в Generated->RigModuleSettings значение RigModuleSettings
98   Записывает в Generated->ModuleReferenceData значение ModuleReferenceData
99   Записывает в Generated->CustomThumbnail значение CustomThumbnail
100   Записывает в Generated->bSupportsInversion значение bSupportsInversion
101   Записывает в Generated->bSupportsControls значение bSupportsControls
103 Возвращает Result
```

<a id="sym-43404"></a>

## UControlRigBlueprint::PreSave

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 106 · function

```
void UControlRigBlueprint::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 106–124

```
108 Вызывает URigVMBlueprint::PreSave(ObjectSaveContext)
109 Вызывает IControlRigEditorAssetInterface::PreSave(ObjectSaveContext)
111 Если (UControlRigBlueprintGeneratedClass* Generated = Cast<UControlRigBlueprintGeneratedClass>(GeneratedClass))
113   Записывает в Generated->PreviewSkeletalMesh значение PreviewSkeletalMesh.ToSoftObjectPath()
114   Записывает в Generated->bAllowMultipleInstances значение bAllowMultipleInstances
115   Записывает в Generated->bExposesAnimatableControls значение bExposesAnimatableControls
116   Записывает в Generated->ControlRigType значение ControlRigType
117   Записывает в Generated->ItemTypeDisplayName значение ItemTypeDisplayName
118   Записывает в Generated->RigModuleSettings значение RigModuleSettings
119   Записывает в Generated->ModuleReferenceData значение ModuleReferenceData
120   Записывает в Generated->CustomThumbnail значение CustomThumbnail
121   Записывает в Generated->bSupportsInversion значение bSupportsInversion
122   Записывает в Generated->bSupportsControls значение bSupportsControls
```

<a id="sym-43405"></a>

## UControlRigBlueprint::PostLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 126 · function

```
void UControlRigBlueprint::PostLoad()
```

AST · строки 126–251

```
128 Вызывает URigVMBlueprint::PostLoad()
131 Ветка препроцессора — #if WITH_EDITOR
134   Если (GetLinkerCustomVersion(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::ControlOffsetTransform)
136     Вызывает HierarchyContainer_DEPRECATED.ControlHierarchy.PostLoad()
137     Если (HierarchyContainer_DEPRECATED.ControlHierarchy.Num() > 0)
139       Вызывает MarkDirtyDuringLoad()
142     Перебор — for (FRigControl& Control : HierarchyContainer_DEPRECATED.ControlHierarchy)
144       Объявляет — const FTransform PreviousOffsetTransform = Control.GetTransformFromValue(ERigControlValueType::Initial);
145       Записывает в Control.OffsetTransform значение PreviousOffsetTransform
146       Записывает в Control.InitialValue значение Control.Value
148       Если (Control.ControlType == ERigControlType::Transform)
150         Записывает в Control.InitialValue значение FRigControlValue::Make<FTransform>(FTransform::Identity)
152       Иначе
152         Если (Control.ControlType == ERigControlType::TransformNoScale)
154           Записывает в Control.InitialValue значение FRigControlValue::Make<FTransformNoScale>(FTransformNoScale::Identity)
156         Иначе
156           Если (Control.ControlType == ERigControlType::EulerTransform)
158             Записывает в Control.InitialValue значение FRigControlValue::Make<FEulerTransform>(FEulerTransform::Identity)
164   Если (GetLinkerCustomVersion(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::RigHierarchyV2)
166     Вызывает UBlueprint::Modify()
168     Объявляет — TGuardValue<bool> SuspendNotifGuard(GetHierarchy()->GetSuspendNotificationsFlag(), true);
170     Вызывает GetHierarchy()->Reset()
171     Вызывает GetHierarchyController()->ImportFromHierarchyContainer(HierarchyContainer_DEPRECATED, false)
175   Объявляет — TArray<URigVMGraph*> GraphsToValidate = GetAllModels();
176   Цикл — for (int32 GraphIndex = 0; GraphIndex < GraphsToValidate.Num(); GraphIndex++)
178     Объявляет — URigVMGraph* GraphToValidate = GraphsToValidate[GraphIndex];
179     Если (GraphToValidate == nullptr)
181       Переходит к следующей итерации — continue;
184     Перебор — for(URigVMNode* Node : GraphToValidate->GetNodes())
186       Объявляет — TArray<URigVMPin*> Pins = Node->GetAllPinsRecursively();
187       Перебор — for(URigVMPin* Pin : Pins)
189         Если (Pin->GetCPPTypeObject() == StaticEnum<ERigElementType>())
191           Если (Pin->GetDefaultValue() == TEXT("Space"))
193             Если (URigVMController* Controller = GetController(GraphToValidate))
195               Объявляет — FRigVMControllerNotifGuard NotifGuard(Controller, true);
196               Объявляет — FRigVMDefaultValueTypeGuard _(Controller, ERigVMPinDefaultValueType::Override);
197               Вызывает Controller->SetPinDefaultValue(Pin->GetPinPath(), TEXT("Null"), false, false, false)
209 Если (!GizmoLibrary_DEPRECATED.IsNull() || GetLinkerCustomVersion(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::RenameGizmoToShape)
213   Вызывает GetShapeLibraries().Reset()
215   Если (!GizmoLibrary_DEPRECATED.IsNull())
217     Вызывает ShapeLibrariesToLoadOnPackageLoaded.Add(GizmoLibrary_DEPRECATED.ToString())
219   Иначе
221     Объявляет — static const FString DefaultGizmoLibraryPath = TEXT("/ControlRig/Controls/DefaultGizmoLibrary.DefaultGizmoLibrary");
222     Вызывает ShapeLibrariesToLoadOnPackageLoaded.Add(DefaultGizmoLibraryPath)
225   Объявляет — TArray<UObject*> ArchetypeInstances = GetArchetypeInstances(true, true);
226   Перебор — for (UObject* Instance : ArchetypeInstances)
228     Если (UControlRig* InstanceRig = Cast<UControlRig>(Instance))
230       Вызывает InstanceRig->ShapeLibraries.Reset()
231       Вызывает InstanceRig->GizmoLibrary_DEPRECATED.Reset()
236 Если (GetArrayConnectionMap().IsEmpty() && !ConnectionMap_DEPRECATED.IsEmpty())
238   Перебор — for(const TPair<FRigElementKey, FRigElementKey>& Pair : ConnectionMap_DEPRECATED)
240     Вызывает GetArrayConnectionMap().Add(Pair.Key, FRigElementKeyCollection({Pair.Value}))
245 Если (DrawContainer_DEPRECATED.Num() > 0)
247   Записывает в DrawContainer значение DrawContainer_DEPRECATED
250 Вызывает IControlRigEditorAssetInterface::PostLoad()
```

<a id="sym-43406"></a>

## UControlRigBlueprint::PostTransacted

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 253 · function

```
void UControlRigBlueprint::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 253–257

```
255 Вызывает URigVMBlueprint::PostTransacted(TransactionEvent)
256 Вызывает IControlRigEditorAssetInterface::PostTransacted(TransactionEvent)
```

<a id="sym-43407"></a>

## UControlRigBlueprint::PostDuplicate

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 259 · function

```
void UControlRigBlueprint::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 259–263

```
261 Вызывает URigVMBlueprint::PostDuplicate(bDuplicateForPIE)
262 Возвращает IControlRigEditorAssetInterface::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-43408"></a>

## UControlRigBlueprint::PostRename

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 265 · function

```
void UControlRigBlueprint::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 265–269

```
267 Вызывает URigVMBlueprint::PostRename(OldOuter, OldName)
268 Вызывает IControlRigEditorAssetInterface::PostRename(OldOuter, OldName)
```

<a id="sym-43409"></a>

## UControlRigBlueprint::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 271 · function

```
void UControlRigBlueprint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 271–275

```
273 Вызывает URigVMBlueprint::PostEditChangeProperty(PropertyChangedEvent)
274 Вызывает IControlRigEditorAssetInterface::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-43410"></a>

## UControlRigBlueprint::PostEditChangeChainProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 277 · function

```
void UControlRigBlueprint::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 277–281

```
279 Вызывает URigVMBlueprint::PostEditChangeChainProperty(PropertyChangedEvent)
280 Вызывает IControlRigEditorAssetInterface::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-43411"></a>

## UControlRigBlueprint::CopyBlueprintToAsset

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 284 · function

```
bool UControlRigBlueprint::CopyBlueprintToAsset(UControlRigBlueprint * InBlueprint,UControlRigRuntimeAsset * InAsset)
```

AST · строки 284–309

```
286 Вызывает Super::CopyBlueprintToAsset(InBlueprint, InAsset)
288 Вызывает InAsset->Hierarchy->CopyHierarchy(InBlueprint->Hierarchy)
289 Записывает в InAsset->HierarchySettings значение InBlueprint->HierarchySettings
290 Записывает в InAsset->ModularRigModel значение InBlueprint->ModularRigModel
291 Записывает в InAsset->ModularRigSettings значение InBlueprint->ModularRigSettings
292 Записывает в InAsset->RigModuleSettings значение InBlueprint->RigModuleSettings
293 Записывает в InAsset->ControlRigType значение InBlueprint->ControlRigType
294 Записывает в InAsset->ItemTypeDisplayName значение InBlueprint->ItemTypeDisplayName
295 Записывает в InAsset->SourceHierarchyImport значение InBlueprint->SourceHierarchyImport
296 Записывает в InAsset->SourceCurveImport значение InBlueprint->SourceCurveImport
297 Записывает в InAsset->PreviewSkeletalMesh значение InBlueprint->PreviewSkeletalMesh
298 Записывает в InAsset->ModuleReferenceData значение InBlueprint->ModuleReferenceData
299 Записывает в InAsset->ArrayConnectionMap значение InBlueprint->ArrayConnectionMap
300 Записывает в InAsset->Influences значение InBlueprint->Influences
301 Записывает в InAsset->bSupportsInversion значение InBlueprint->bSupportsInversion
302 Записывает в InAsset->bSupportsControls значение InBlueprint->bSupportsControls
303 Записывает в InAsset->bExposesAnimatableControls значение InBlueprint->bExposesAnimatableControls
304 Записывает в InAsset->bAllowMultipleInstances значение InBlueprint->bAllowMultipleInstances
305 Записывает в InAsset->CustomThumbnail значение InBlueprint->CustomThumbnail
306 Записывает в InAsset->ShapeLibraries значение InBlueprint->ShapeLibraries
308 Возвращает true
```

<a id="sym-43412"></a>

## UControlRigBlueprint::GetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 312 · function

```
UClass * UControlRigBlueprint::GetControlRigClass() const
```

AST с фрагментами · строки 312–317

```
314 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IControlRigEditorAssetInterface::GetControlRigClass();
316 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-43413"></a>

## UControlRigBlueprint::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 319 · function

```
FControlRigAssetStrongReference UControlRigBlueprint::GetControlRigAssetReference() const
```

AST · строки 319–325

```
321 Объявляет — UClass* Class = GetRigVMGeneratedClass();
322 Объявляет — FControlRigAssetStrongReference Source;
323 Вызывает Source.Set(TSubclassOf<UControlRig>(Class))
324 Возвращает Source
```

<a id="sym-43414"></a>

## UControlRigBlueprint::SetPreviewMeshImpl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 327 · function

```
void UControlRigBlueprint::SetPreviewMeshImpl(USkeletalMesh * PreviewMesh)
```

Выполняет присваивание PreviewSkeletalMesh из PreviewMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–330

```
329 Записывает в PreviewSkeletalMesh значение PreviewMesh
```

<a id="sym-43415"></a>

## UControlRigBlueprint::GetCurrentlyOpenRigBlueprints

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 333 · function

```
TArray<UControlRigBlueprint * > UControlRigBlueprint::GetCurrentlyOpenRigBlueprints()
```

AST · строки 333–342

```
335 Объявляет — TArray<UControlRigBlueprint*> Blueprints;
336 Объявляет — TArray<FControlRigAssetInterfacePtr> Assets = GetCurrentlyOpenRigAssets();
337 Вызывает Algo::Transform(Assets, Blueprints, [](const FControlRigAssetInterfacePtr& Asset) { return Cast<UControlRigBlueprint>(Asset.GetObject()); })
341 Возвращает Blueprints
```

<a id="sym-43416"></a>

## UControlRigBlueprint::GetCurrentlyOpenRigBlueprints::__anonc67fe5170102

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 338 · function

```
UControlRigBlueprint::GetCurrentlyOpenRigBlueprints::__anonc67fe5170102(const FControlRigAssetInterfacePtr& Asset)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — []
339 Возвращает Cast<UControlRigBlueprint>(Asset.GetObject())
```

<a id="sym-43417"></a>

## UControlRigBlueprint::GetBackwardsCompatibilityPublicFunctions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 344 · function

```
void UControlRigBlueprint::GetBackwardsCompatibilityPublicFunctions(TArray<FName> & BackwardsCompatiblePublicFunctions,TMap<URigVMLibraryNode *,FRigVMGraphFunctionHeader> & OldHeaders)
```

AST · строки 344–382

```
346 Если (GetLinkerCustomVersion(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::StoreFunctionsInGeneratedClass)
348   Перебор — for (const FRigVMOldPublicFunctionData& OldPublicFunction : PublicFunctions_DEPRECATED)
350     Вызывает BackwardsCompatiblePublicFunctions.Add(OldPublicFunction.Name)
353 Иначе
355   Если (GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::RigVMSaveFunctionAccessInModel)
357     Если (const TScriptInterface<IRigVMGraphFunctionHost> FunctionHost = GetRigVMClientHost()->GetRigVMGraphFunctionHost())
359       Объявляет — FRigVMGraphFunctionStore* Store = FunctionHost->GetRigVMGraphFunctionStore();
360       Перебор — for (const FRigVMGraphFunctionData& FunctionData : Store->PublicFunctions)
362         Вызывает BackwardsCompatiblePublicFunctions.Add(FunctionData.Header.Name)
363         Объявляет — URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(FunctionData.Header.LibraryPointer.GetNodeSoftPath().ResolveObject());
364         Вызывает OldHeaders.Add(LibraryNode, FunctionData.Header)
371 Объявляет — URigVMFunctionLibrary* FunctionLibrary = GetLocalFunctionLibrary();
372 Если (FunctionLibrary)
374   Если (PublicGraphFunctions.Num() > FunctionLibrary->PublicFunctionNames.Num())
376     Перебор — for (const FRigVMGraphFunctionHeader& PublicHeader : PublicGraphFunctions)
378       Вызывает BackwardsCompatiblePublicFunctions.Add(PublicHeader.Name)
```

<a id="sym-43418"></a>

## UControlRigBlueprint::PatchVariableNodesOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 384 · function

```
void UControlRigBlueprint::PatchVariableNodesOnLoad()
```

AST · строки 384–388

```
386 Вызывает IControlRigEditorAssetInterface::PatchVariableNodesOnLoad()
387 Вызывает URigVMBlueprint::PatchVariableNodesOnLoad()
```

<a id="sym-43419"></a>

## UControlRigBlueprint::GeneratePythonContextCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigBlueprintLegacy.cpp, строка 390 · function

```
TArray<FString> UControlRigBlueprint::GeneratePythonContextCommands(const FString InNewBlueprintName,bool bCreateAsset)
```

AST · строки 390–414

```
392 Объявляет — TArray<FString> InternalCommands;
393 Вызывает InternalCommands.Add(TEXT("import unreal"))
394 Вызывает InternalCommands.Add(TEXT("unreal.load_module('ControlRigDeveloper')"))
396 Если (bCreateAsset)
398   Вызывает InternalCommands.Add(TEXT("factory = unreal.ControlRigBlueprintFactory"))
399   Вызывает InternalCommands.Add(FString::Printf(TEXT("asset = factory.create_new_control_rig_asset(desired_package_path = '%s')"), *InNewBlueprintName))
401 Иначе
403   Вызывает InternalCommands.Add(FString::Printf(TEXT("asset = unreal.load_object(name = '%s', outer = None)"), *InNewBlueprintName))
406 Вызывает InternalCommands.Add(TEXT("hierarchy = asset.hierarchy"))
407 Вызывает InternalCommands.Add(TEXT("hierarchy_controller = hierarchy.get_controller()"))
409 Вызывает InternalCommands.Add(TEXT("library = asset.get_local_function_library()"))
410 Вызывает InternalCommands.Add(TEXT("library_controller = asset.get_controller(library)"))
411 Вызывает InternalCommands.Add(TEXT("asset.set_auto_vm_recompile(False)"))
413 Возвращает InternalCommands
```

<a id="sym-43420"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogControlRigDeveloper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-43421"></a>

## FControlRigDeveloperModule::StartupModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 17 · prototype

```
void FControlRigDeveloperModule::StartupModule()
```

[Разбор связанной реализации](symbols-0044.md#sym-43427)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-43422"></a>

## FControlRigDeveloperModule::ShutdownModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 18 · prototype

```
void FControlRigDeveloperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0044.md#sym-43428)

<a id="sym-43423"></a>

## FControlRigDeveloperModule::GetControlRigCompiler

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 23 · prototype

```
TSharedPtr<FKismetCompilerContext> FControlRigDeveloperModule::GetControlRigCompiler(UBlueprint * BP,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompileOptions)
```

[Разбор связанной реализации](symbols-0044.md#sym-43429)

<a id="sym-43424"></a>

## FControlRigDeveloperModule::RegisterPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 25 · prototype

```
void FControlRigDeveloperModule::RegisterPinTypeColor(UStruct * Struct,const FLinearColor Color)
```

[Разбор связанной реализации](symbols-0044.md#sym-43430)

<a id="sym-43425"></a>

## FControlRigDeveloperModule::UnRegisterPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 27 · prototype

```
void FControlRigDeveloperModule::UnRegisterPinTypeColor(UStruct * Struct)
```

[Разбор связанной реализации](symbols-0044.md#sym-43431)

<a id="sym-43426"></a>

## FControlRigDeveloperModule::FindPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 29 · prototype

```
const FLinearColor * FControlRigDeveloperModule::FindPinTypeColor(UStruct * Struct) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43432)

<a id="sym-43427"></a>

## FControlRigDeveloperModule::StartupModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 36 · function

```
void FControlRigDeveloperModule::StartupModule()
```

AST · строки 36–49

```
39 Вызывает FKismetCompilerContext::RegisterCompilerForBP(UControlRigBlueprint::StaticClass(), &FControlRigDeveloperModule::GetControlRigCompiler)
40 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
41 Вызывает KismetCompilerModule.GetCompilers().Add(&ControlRigBlueprintCompiler)
43 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
44 Объявляет — FMessageLogInitializationOptions InitOptions;
45 Записывает в InitOptions.bShowFilters значение true
46 Записывает в InitOptions.bShowPages значение false
47 Записывает в InitOptions.bAllowClear значение true
48 Вызывает MessageLogModule.RegisterLogListing("ControlRigLog", LOCTEXT("ControlRigLog", "Control Rig Log"), InitOptions)
```

<a id="sym-43428"></a>

## FControlRigDeveloperModule::ShutdownModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 51 · function

```
void FControlRigDeveloperModule::ShutdownModule()
```

AST · строки 51–61

```
53 Объявляет — IKismetCompilerInterface* KismetCompilerModule = FModuleManager::GetModulePtr<IKismetCompilerInterface>("KismetCompiler");
54 Если (KismetCompilerModule)
56   Вызывает KismetCompilerModule->GetCompilers().Remove(&ControlRigBlueprintCompiler)
59 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
60 Вызывает MessageLogModule.UnregisterLogListing("ControlRigLog")
```

<a id="sym-43429"></a>

## FControlRigDeveloperModule::GetControlRigCompiler

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 63 · function

```
TSharedPtr<FKismetCompilerContext> FControlRigDeveloperModule::GetControlRigCompiler(UBlueprint * BP,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompileOptions)
```

AST · строки 63–66

```
65 Возвращает TSharedPtr<FKismetCompilerContext>(new FControlRigBlueprintCompilerContext(BP, InMessageLog, InCompileOptions))
```

<a id="sym-43430"></a>

## FControlRigDeveloperModule::RegisterPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 68 · function

```
void FControlRigDeveloperModule::RegisterPinTypeColor(UStruct * Struct,const FLinearColor Color)
```

AST · строки 68–74

```
70 Если (Struct)
72   Записывает в PinTypeColorMap.FindOrAdd(Struct) значение Color
```

<a id="sym-43431"></a>

## FControlRigDeveloperModule::UnRegisterPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 76 · function

```
void FControlRigDeveloperModule::UnRegisterPinTypeColor(UStruct * Struct)
```

Передаёт управление PinTypeColorMap.Remove с аргументами Struct. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает PinTypeColorMap.Remove(Struct)
```

<a id="sym-43432"></a>

## FControlRigDeveloperModule::FindPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigDeveloper.cpp, строка 81 · function

```
const FLinearColor * FControlRigDeveloperModule::FindPinTypeColor(UStruct * Struct) const
```

Возвращает результат PinTypeColorMap.Find с аргументами Struct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает PinTypeColorMap.Find(Struct)
```

<a id="sym-43433"></a>

## IControlRigEditorAssetInterface::GetInterfaceOuter

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 55 · function

```
FControlRigAssetInterfacePtr IControlRigEditorAssetInterface::GetInterfaceOuter(const UObject * InObject)
```

AST · строки 55–65

```
57 Если (FRigVMEditorAssetInterfacePtr RigVMAsset = IRigVMEditorAssetInterface::GetInterfaceOuter(InObject))
59   Если (RigVMAsset.GetObject()->Implements<UControlRigEditorAssetInterface>())
61     Возвращает RigVMAsset.GetObject()
64 Возвращает nullptr
```

<a id="sym-43434"></a>

## IControlRigEditorAssetInterface::FindAllImplementingClasses

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 67 · function

```
TArray<UClass * > IControlRigEditorAssetInterface::FindAllImplementingClasses()
```

AST · строки 67–78

```
69 Объявляет — TArray<UClass*> Result;
70 Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
72   Если (ClassIterator->ImplementsInterface(UControlRigEditorAssetInterface::StaticClass()))
74     Вызывает Result.AddUnique(*ClassIterator)
77 Возвращает Result
```

<a id="sym-43435"></a>

## IControlRigEditorAssetInterface::IsAControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 80 · function

```
bool IControlRigEditorAssetInterface::IsAControlRigAsset(UObject * InObject)
```

AST · строки 80–84

```
83 Возвращает InObject->Implements<UControlRigEditorAssetInterface>() || InObject->Implements<UControlRigRuntimeAssetInterface>()
```

<a id="sym-43436"></a>

## IControlRigEditorAssetInterface::GetRuntimeAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 86 · function

```
TScriptInterface<IControlRigRuntimeAssetInterface> IControlRigEditorAssetInterface::GetRuntimeAssetInterface() const
```

AST · строки 86–96

```
88 Если (FRigVMEditorAssetInterfacePtr RigVMAssetInterface = GetRigVMAssetInterface())
90   Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeRigVM = RigVMAssetInterface->GetRuntimeAssetInterface())
92     Возвращает RuntimeRigVM.GetObject()
95 Возвращает nullptr
```

<a id="sym-43437"></a>

## IControlRigEditorAssetInterface::GetRigVMClient

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 98 · function

```
FRigVMClient * IControlRigEditorAssetInterface::GetRigVMClient()
```

AST · строки 98–101

```
100 Возвращает GetRigVMAssetInterface()->GetRigVMClient()
```

<a id="sym-43438"></a>

## IControlRigEditorAssetInterface::CommonInitialization

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 103 · function

```
void IControlRigEditorAssetInterface::CommonInitialization(const FObjectInitializer & ObjectInitializer)
```

AST · строки 103–132

```
105 Объявляет — FControlRigAssetInterfacePtr Asset = ObjectInitializer.GetObj();
106 Ветка препроцессора — #if WITH_EDITORONLY_DATA
107   Вызывает Asset->GetShapeLibraries().Add(UControlRigSettings::Get()->DefaultShapeLibrary)
110 Записывает в Asset->GetValidator() значение ObjectInitializer.CreateDefaultSubobject<UControlRigValidator>(Asset.GetObject(), TEXT("ControlRigValidator"))
111 Записывает в Asset->GetDebugBoneRadius() значение 1.f
113 Записывает в Asset->GetExposesAnimatableControls() значение false
115 Объявляет — UObject* FoundHierarchy = StaticFindObjectFastInternal( /*Class=*/ URigHierarchy::StaticClass(), Asset->GetDefaultHierarchyOuter(), TEXT("Hierarchy"), EFindObjectFlags::ExactClass );
116 Если (!FoundHierarchy)
118   Вызывает Asset->SetHierarchy(ObjectInitializer.CreateDefaultSubobject<URigHierarchy>(Asset->GetDefaultHierarchyOuter(), TEXT("Hierarchy")))
120 Если (URigHierarchy* Hierarchy = Asset->GetHierarchy())
122   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
124   Вызывает Controller->OnModified().AddRaw(Asset.GetInterface(), &IControlRigEditorAssetInterface::HandleHierarchyModified)
127 Вызывает Asset->GetRigVMAssetInterface()->IRigVMEditorAssetInterface::CommonInitialization(ObjectInitializer)
129 Вызывает Asset->GetModularRigModel().SetOuterModelHost(Asset->GetOuterForModularModel())
130 Объявляет — UModularRigController* ModularController = Asset->GetModularRigModel().GetController();
131 Вызывает ModularController->OnModified().AddRaw(Asset.GetInterface(), &IControlRigEditorAssetInterface::HandleRigModulesModified)
```

<a id="sym-43439"></a>

## IControlRigEditorAssetInterface::IControlRigEditorAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 134 · function

```
IControlRigEditorAssetInterface::IControlRigEditorAssetInterface()
```

Выполняет присваивание ModulesRecompilationBracket из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в ModulesRecompilationBracket значение 0
```

<a id="sym-43440"></a>

## IControlRigEditorAssetInterface::OnRegeneratedClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 139 · function

```
void IControlRigEditorAssetInterface::OnRegeneratedClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

AST · строки 139–143

```
141 Вызывает GetHierarchy()->CleanupInvalidCaches()
142 Вызывает PropagateHierarchyFromBPToInstances()
```

<a id="sym-43441"></a>

## IControlRigEditorAssetInterface::RequiresForceLoadMembers

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 145 · function

```
bool IControlRigEditorAssetInterface::RequiresForceLoadMembers(UObject * InObject) const
```

AST · строки 145–154

```
148 Если (GetObject()->GetLinkerCustomVersion(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::RemoveParameters)
150   Возвращает RequiresForceLoadMembersSuper(InObject)
153 Возвращает GetRigVMAssetInterface()->IRigVMEditorAssetInterface::RequiresForceLoadMembers(InObject)
```

<a id="sym-43442"></a>

## IControlRigEditorAssetInterface::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 156 · function

```
void IControlRigEditorAssetInterface::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 156–179

```
159 Объявляет — TArray<FRigVMGraphVariableDescription> Variables = GetRigVMAssetInterface()->GetAssetVariables();
160 Если (Variables.ContainsByPredicate([&PropertyChangedEvent](const FRigVMGraphVariableDescription& Variable) { return Variable.Name == PropertyChangedEvent.GetMemberPropertyName(); }))
165   Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(GetObjectBeingDebugged()))
167     Если (const FProperty* PropertyOnRig = DebuggedControlRig->GetAssetReference().FindVariablePropertyByName(PropertyChangedEvent.MemberProperty->GetFName()))
169       Если (PropertyOnRig->SameType(PropertyChangedEvent.MemberProperty))
171         Объявляет — const uint8* SourceMemory = PropertyOnRig->ContainerPtrToValuePtr<uint8>(DebuggedControlRig->GetAssetReference().GetVariablesMemory());
172         Объявляет — uint8* TargetMemory = PropertyOnRig->ContainerPtrToValuePtr<uint8>(DebuggedControlRig);
173         Вызывает PropertyOnRig->CopyCompleteValue(TargetMemory, SourceMemory)
176     Вызывает DebuggedControlRig->RequestConstruction()
```

<a id="sym-43443"></a>

## IControlRigEditorAssetInterface::PostEditChangeProperty::__anond1a355940102

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 161 · function

```
IControlRigEditorAssetInterface::PostEditChangeProperty::__anond1a355940102(const FRigVMGraphVariableDescription& Variable)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&PropertyChangedEvent]
162 Возвращает Variable.Name == PropertyChangedEvent.GetMemberPropertyName()
```

<a id="sym-43444"></a>

## IControlRigEditorAssetInterface::PostEditChangeChainProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 181 · function

```
void IControlRigEditorAssetInterface::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 181–197

```
184 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == TEXT("ShapeLibraries"))
186   Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(true, true);
189   Перебор — for (UObject* Instance : ArchetypeInstances)
191     Если (UControlRig* InstanceRig = Cast<UControlRig>(Instance))
193       Записывает в InstanceRig->ShapeLibraries значение GetShapeLibraries()
```

<a id="sym-43445"></a>

## IControlRigEditorAssetInterface::GetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 199 · function

```
UClass * IControlRigEditorAssetInterface::GetControlRigClass() const
```

AST · строки 199–206

```
201 Если (const UControlRigBlueprint* Blueprint = Cast<UControlRigBlueprint>(GetObject()))
203   Возвращает Blueprint->GetRigVMBlueprintGeneratedClass()
205 Возвращает nullptr
```

<a id="sym-43446"></a>

## IControlRigEditorAssetInterface::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 208 · function

```
bool IControlRigEditorAssetInterface::IsModularRig() const
```

AST · строки 208–221

```
210 Если (FRigVMEditorAssetInterfacePtr RigVMAssetInterface = GetRigVMAssetInterface())
212   Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAssetInterface = RigVMAssetInterface->GetRuntimeAssetInterface())
214     Если (const UClass* Class = RuntimeAssetInterface->GetRigVMHostClass())
216       Возвращает Class->IsChildOf(UModularRig::StaticClass())
220 Возвращает false
```

<a id="sym-43447"></a>

## IControlRigEditorAssetInterface::CreateControlRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 223 · function

```
UControlRig * IControlRigEditorAssetInterface::CreateControlRig()
```

AST · строки 223–226

```
225 Возвращает Cast<UControlRig>( GetRigVMAssetInterface()->CreateRigVMHostImpl())
```

<a id="sym-43448"></a>

## IControlRigEditorAssetInterface::GetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 228 · function

```
USkeletalMesh * IControlRigEditorAssetInterface::GetPreviewMesh() const
```

AST с фрагментами · строки 228–242

```
230 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
232 Ветка препроцессора — #if WITH_EDITORONLY_DATA
233   Если (!GetPreviewSkeletalMesh().IsValid())
235     Операция — (void)GetPreviewSkeletalMesh().LoadSynchronous()
238   Возвращает GetPreviewSkeletalMesh().Get()
239   Ветка препроцессора — #else
240     Возвращает nullptr
```

<a id="sym-43449"></a>

## IControlRigEditorAssetInterface::IsControlRigModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 244 · function

```
bool IControlRigEditorAssetInterface::IsControlRigModule() const
```

AST · строки 244–247

```
246 Возвращает GetRigModuleSettings().Identifier.IsValid()
```

<a id="sym-43450"></a>

## IControlRigEditorAssetInterface::CanTurnIntoControlRigModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 251 · function

```
bool IControlRigEditorAssetInterface::CanTurnIntoControlRigModule(bool InAutoConvertHierarchy,FString * OutErrorMessage) const
```

AST · строки 251–316

```
253 Если (IsControlRigModule())
255   Если (OutErrorMessage)
257     Объявляет — static const FString Message = TEXT("This asset is already a Control Rig Module.");
258     Записывает в *OutErrorMessage значение Message
260   Возвращает false
263 Если (GetControlRigType() == EControlRigType::ModularRig)
265   Если (OutErrorMessage)
267     Объявляет — static const FString Message = TEXT("This asset is a Modular Rig.");
268     Записывает в *OutErrorMessage значение Message
270   Возвращает false
273 Если (GetHierarchy() == nullptr)
275   Если (OutErrorMessage)
277     Объявляет — static const FString Message = TEXT("This asset contains no hierarchy.");
278     Записывает в *OutErrorMessage значение Message
280   Возвращает false
283 Объявляет — const TArray<FRigElementKey> Keys = GetHierarchy()->GetAllKeys(true);
284 Перебор — for(const FRigElementKey& Key : Keys)
286   Если (!InAutoConvertHierarchy)
288     Если (Key.Type != ERigElementType::Bone && Key.Type != ERigElementType::Curve && Key.Type != ERigElementType::Connector)
292       Если (OutErrorMessage)
294         Объявляет — static constexpr TCHAR Format[] = TEXT("The hierarchy contains elements other than bones (for example '%s'). Modules only allow imported bones and user authored connectors.");
295         Записывает в *OutErrorMessage значение FString::Printf(Format, *Key.ToString())
297       Возвращает false
300     Если (Key.Type == ERigElementType::Bone)
302       Если (GetHierarchy()->FindChecked<FRigBoneElement>(Key)->BoneType != ERigBoneType::Imported)
304         Если (OutErrorMessage)
306           Объявляет — static constexpr TCHAR Format[] = TEXT("The hierarchy contains a user defined bone ('%s') - only imported bones are allowed.");
307           Записывает в *OutErrorMessage значение FString::Printf(Format, *Key.ToString())
309         Возвращает false
315 Возвращает true
```

<a id="sym-43451"></a>

## IControlRigEditorAssetInterface::TurnIntoControlRigModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 318 · function

```
bool IControlRigEditorAssetInterface::TurnIntoControlRigModule(bool InAutoConvertHierarchy,FString * OutErrorMessage)
```

AST · строки 318–397

```
320 Если (!CanTurnIntoControlRigModule(InAutoConvertHierarchy, OutErrorMessage))
322   Возвращает false
325 Объявляет — FScopedTransaction Transaction(LOCTEXT("TurnIntoControlRigModule", "Turn Rig into Module"));
327 Вызывает GetRigVMAssetInterface()->GetObject()->Modify()
328 Записывает в GetRigModuleSettings().Identifier значение FRigModuleIdentifier()
329 Записывает в GetRigModuleSettings().Identifier.Name значение GetRigVMAssetInterface()->GetObject()->GetName()
331 Если (GetHierarchy())
333   Вызывает GetHierarchy()->Modify()
334   Объявляет — URigHierarchyController* Controller = GetHierarchy()->GetController(true);
337   Объявляет — URigHierarchy* CopyOfHierarchy = NewObject<URigHierarchy>(GetTransientPackage());
338   Вызывает CopyOfHierarchy->CopyHierarchy(GetHierarchy())
341   Объявляет — URigHierarchy* PreviewMeshHierarchy = NewObject<URigHierarchy>(GetTransientPackage());
342   Если (GetPreviewSkeletalMesh())
344     Вызывает PreviewMeshHierarchy->GetController(true)->ImportBones(GetPreviewSkeletalMesh()->GetSkeleton())
345     Вызывает PreviewMeshHierarchy->GetController(true)->ImportSocketsFromSkeletalMesh(GetPreviewSkeletalMesh().Get(), NAME_None, false, false, false, false, false)
345     Операция — ;
350   Объявляет — FRigVMBlueprintCompileScope CompileScope(GetRigVMAssetInterface());
353   Вызывает GetHierarchy()->Reset()
355   Объявляет — const TArray<FRigElementKey> AllKeys = CopyOfHierarchy->GetAllKeys(true);
356   Объявляет — TArray<FRigElementKey> KeysToSpawn;
358   Перебор — for(const FRigElementKey& Key : AllKeys)
360     Если (Key.Type == ERigElementType::Curve)
362       Переходит к следующей итерации — continue;
364     Если (Key.Type == ERigElementType::Bone)
366       Если (PreviewMeshHierarchy->Contains(Key))
368         Переходит к следующей итерации — continue;
371     Если (Key.Type == ERigElementType::Null)
374       Если (PreviewMeshHierarchy->Contains(Key))
376         Переходит к следующей итерации — continue;
379     Вызывает KeysToSpawn.Add(Key)
382   Операция — (void)ConvertHierarchyElementsToSpawnerNodes(CopyOfHierarchy, KeysToSpawn, false)
384   Если (GetHierarchy()->Num(ERigElementType::Connector) == 0)
386     Объявляет — static const FName RootName = TEXT("Root");
387     Объявляет — static const FString RootDescription = TEXT("This is the default temporary socket used for the root connection.");
388     Объявляет — const FRigElementKey ConnectorKey = Controller->AddConnector(RootName);
389     Объявляет — const FRigElementKey SocketKey = Controller->AddSocket(RootName, FRigElementKey(), FTransform::Identity, false, FRigSocketElement::SocketDefaultColor, RootDescription, false);
390     Операция — (void)ResolveConnector(ConnectorKey, SocketKey)
395 Вызывает OnRigTypeChangedDelegate.Broadcast(GetControlRigAssetInterface().GetObject())
396 Возвращает true
```

<a id="sym-43452"></a>

## IControlRigEditorAssetInterface::CanTurnIntoStandaloneRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 399 · function

```
bool IControlRigEditorAssetInterface::CanTurnIntoStandaloneRig(FString * OutErrorMessage) const
```

Возвращает результат IsControlRigModule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает IsControlRigModule()
```

<a id="sym-43453"></a>

## IControlRigEditorAssetInterface::TurnIntoStandaloneRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 404 · function

```
bool IControlRigEditorAssetInterface::TurnIntoStandaloneRig(FString * OutErrorMessage)
```

AST · строки 404–429

```
406 Если (!CanTurnIntoStandaloneRig(OutErrorMessage))
408   Возвращает false
411 Объявляет — FScopedTransaction Transaction(LOCTEXT("TurnIntoStandaloneRig", "Turn Module into Rig"));
413 Вызывает GetObject()->Modify()
414 Записывает в GetRigModuleSettings() значение FRigModuleSettings()
416 Если (GetHierarchy())
418   Вызывает GetHierarchy()->Modify()
419   Вызывает GetHierarchy()->Reset()
420   Если (GetPreviewSkeletalMesh())
422     Вызывает GetHierarchy()->GetController(true)->ImportBones(GetPreviewSkeletalMesh()->GetSkeleton())
423     Вызывает GetHierarchy()->GetController(true)->ImportSocketsFromSkeletalMesh(GetPreviewSkeletalMesh().Get(), NAME_None, false, false, false, false, false)
427 Вызывает OnRigTypeChangedDelegate.Broadcast(GetControlRigAssetInterface()->GetObject())
428 Возвращает true
```

<a id="sym-43454"></a>

## IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 431 · function

```
TArray<URigVMNode * > IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes(URigHierarchy * InHierarchy,TArray<FRigElementKey> InKeys,bool bRemoveElements)
```

AST · строки 431–889

```
433 Объявляет — TArray<URigVMNode*> SpawnerNodes;
436 Объявляет — const URigVMNode* EventNode = nullptr;
437 Перебор — for(const URigVMGraph* Graph : GetRigVMClient()->GetAllModels(false, false))
439   Перебор — for(const URigVMNode* Node : Graph->GetNodes())
441     Если (Node->IsEvent() && Node->GetEventName() == FRigUnit_PrepareForExecution::EventName)
443       Записывает в EventNode значение Node
444       Выходит из ближайшего цикла или switch — break;
447   Если (EventNode)
449     Выходит из ближайшего цикла или switch — break;
453 Объявляет — FVector2D NodePosition = FVector2D::ZeroVector;
454 Объявляет — const FVector2D NodePositionIncrement = FVector2D(400, 0);
457 Если (EventNode == nullptr)
459   Объявляет — const URigVMGraph* ConstructionGraph = GetRigVMClient()->AddModel(TEXT("ConstructionGraph"), true);
460   Объявляет — URigVMController* GraphController = GetRigVMClient()->GetOrCreateController(ConstructionGraph);
461   Записывает в EventNode значение GraphController->AddUnitNode(FRigUnit_PrepareForExecution::StaticStruct(), FRigUnit::GetMethodName(), NodePosition)
462   Обновляет NodePosition операцией += с NodePositionIncrement
465 Объявляет — const URigVMPin* LastPin = EventNode->FindExecutePin();
466 Если (LastPin)
469   Объявляет — bool bCarryOn = true;
470   Цикл с условием — while(bCarryOn)
472     Объявляет — static const TArray<FString> ExecutePinPaths = { FRigVMStruct::ControlFlowCompletedName.ToString(), FRigVMStruct::ExecuteContextName.ToString() };
477     Перебор — for(const FString& ExecutePinPath : ExecutePinPaths)
479       Если (const URigVMPin* ExecutePin = LastPin->GetNode()->FindPin(ExecutePinPath))
481         Объявляет — const TArray<URigVMPin*> TargetPins = ExecutePin->GetLinkedTargetPins();
482         Если (TargetPins.IsEmpty())
484           Записывает в bCarryOn значение false
485           Выходит из ближайшего цикла или switch — break;
487         Записывает в LastPin значение TargetPins[0]
488         Записывает в NodePosition значение LastPin->GetNode()->GetPosition() + NodePositionIncrement
494 Объявляет — const URigVMGraph* ConstructionGraph = EventNode->GetGraph();
495 Объявляет — URigVMController* GraphController = GetRigVMClient()->GetOrCreateController(ConstructionGraph);
497 Объявляет — auto GetParentAndTransformDefaults = [InHierarchy](const FRigElementKey& InKey, FString& OutParentDefault, FString& OutTransformDefault) { const FRigElementKey Parent = InHierarchy->GetFirstParent(InKey); OutParentDefault.Reset(); FRigElementKey::StaticStruct()->ExportText(OutParentDefault, &Parent, nullptr, nullptr, PPF_None, nullptr); const FTransform Transform = InHierarchy->GetInitialLocalTransform(InKey); OutTransformDefault.Reset(); TBaseStructure<FTransform>::Get()->ExportText(OutTransformDefault, &Transform, nullptr, nullptr, PPF_None, nullptr); };
508 Объявляет — TMap<FRigElementKey, const URigVMPin*> ParentItemPinMap;
509 Объявляет — auto AddParentItemLink = [GraphController, InHierarchy, &SpawnerNodes, &ParentItemPinMap] (const FRigElementKey& Key, URigVMNode* Node) { SpawnerNodes.Add(Node); ParentItemPinMap.Add(Key, Node->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Item))); if(const URigVMPin** SourcePin = ParentItemPinMap.Find(InHierarchy->GetFirstParent(Key))) { if(const URigVMPin* TargetPin = Node->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Parent))) { GraphController->AddLink((*SourcePin)->GetPinPath(), TargetPin->GetPinPath(), true); } } };
524 Перебор — for(const FRigElementKey& Key : InKeys)
526   Если (Key.Type == ERigElementType::Bone)
528     Объявляет — FString ParentDefault, TransformDefault;
529     Вызывает GetParentAndTransformDefaults(Key, ParentDefault, TransformDefault)
531     Объявляет — URigVMNode* AddBoneNode = GraphController->AddUnitNode(FRigUnit_HierarchyAddBone::StaticStruct(), FRigUnit::GetMethodName(), NodePosition);
532     Обновляет NodePosition операцией += с NodePositionIncrement
533     Вызывает AddParentItemLink(Key, AddBoneNode)
535     Если (LastPin)
537       Если (const URigVMPin* NextPin = AddBoneNode->FindExecutePin())
539         Вызывает GraphController->AddLink(LastPin->GetPinPath(), NextPin->GetPinPath(), true)
540         Записывает в LastPin значение NextPin
544     Вызывает GraphController->SetPinDefaultValue(AddBoneNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Name))->GetPinPath(), Key.Name.ToString(), true, true)
545     Вызывает GraphController->SetPinDefaultValue(AddBoneNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Parent))->GetPinPath(), ParentDefault, true, true)
546     Вызывает GraphController->SetPinDefaultValue(AddBoneNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddBone, Space))->GetPinPath(), TEXT("LocalSpace"), true, true)
547     Вызывает GraphController->SetPinDefaultValue(AddBoneNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddBone, Transform))->GetPinPath(), TransformDefault, true, true)
549   Иначе
549     Если (Key.Type == ERigElementType::Null)
551       Объявляет — FString ParentDefault, TransformDefault;
552       Вызывает GetParentAndTransformDefaults(Key, ParentDefault, TransformDefault)
554       Объявляет — URigVMNode* AddNullNode = GraphController->AddUnitNode(FRigUnit_HierarchyAddNull::StaticStruct(), FRigUnit::GetMethodName(), NodePosition);
555       Обновляет NodePosition операцией += с NodePositionIncrement
556       Вызывает AddParentItemLink(Key, AddNullNode)
557       Вызывает SpawnerNodes.Add(AddNullNode)
559       Если (LastPin)
561         Если (const URigVMPin* NextPin = AddNullNode->FindExecutePin())
563           Вызывает GraphController->AddLink(LastPin->GetPinPath(), NextPin->GetPinPath(), true)
564           Записывает в LastPin значение NextPin
568       Вызывает GraphController->SetPinDefaultValue(AddNullNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Name))->GetPinPath(), Key.Name.ToString(), true, true)
569       Вызывает GraphController->SetPinDefaultValue(AddNullNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Parent))->GetPinPath(), ParentDefault, true, true)
570       Вызывает GraphController->SetPinDefaultValue(AddNullNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddNull, Space))->GetPinPath(), TEXT("LocalSpace"), true, true)
571       Вызывает GraphController->SetPinDefaultValue(AddNullNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddNull, Transform))->GetPinPath(), TransformDefault, true, true)
573     Иначе
573       Если (Key.Type == ERigElementType::Control)
575         Объявляет — FRigControlElement* ControlElement = InHierarchy->FindChecked<FRigControlElement>(Key);
577         Объявляет — FString ParentDefault, TransformDefault;
578         Вызывает GetParentAndTransformDefaults(Key, ParentDefault, TransformDefault)
580         Объявляет — const FTransform OffsetTransform = InHierarchy->GetControlOffsetTransform(ControlElement, ERigTransformType::InitialLocal);
581         Объявляет — FString OffsetDefault;
582         Вызывает TBaseStructure<FTransform>::Get()->ExportText(OffsetDefault, &OffsetTransform, nullptr, nullptr, PPF_None, nullptr)
584         Если (ControlElement->Settings.AnimationType == ERigControlAnimationType::AnimationChannel)
586           Объявляет — UScriptStruct* UnitNodeStruct = nullptr;
587           Объявляет — TRigVMTypeIndex TypeIndex = INDEX_NONE;
588           Объявляет — FString InitialValue, MinimumValue, MaximumValue, SettingsValue;
589           Выбор ветви — switch(ControlElement->Settings.ControlType)
591             Ветка ERigControlType::Bool
593               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddAnimationChannelBool::StaticStruct()
594               Записывает в TypeIndex значение RigVMTypeUtils::TypeIndex::Bool
595               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<float>()
596               Записывает в MinimumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Minimum).ToString<float>()
597               Записывает в MaximumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Maximum).ToString<float>()
598               Выходит из ближайшего цикла или switch — break;
600             Ветка ERigControlType::Float
602               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddAnimationChannelFloat::StaticStruct()
603               Записывает в TypeIndex значение RigVMTypeUtils::TypeIndex::Float
604               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<float>()
605               Записывает в MinimumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Minimum).ToString<float>()
606               Записывает в MaximumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Maximum).ToString<float>()
608               Если (ControlElement->Settings.LimitEnabled.Num() == 1)
610                 Объявляет — FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings Settings;
611                 Записывает в Settings.Enabled значение ControlElement->Settings.LimitEnabled[0]
612                 Вызывает FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings::StaticStruct()->ExportText(SettingsValue, &Settings, &Settings, nullptr, PPF_None, nullptr)
614               Выходит из ближайшего цикла или switch — break;
616             Ветка ERigControlType::ScaleFloat
618               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddAnimationChannelScaleFloat::StaticStruct()
619               Записывает в TypeIndex значение RigVMTypeUtils::TypeIndex::Float
620               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<float>()
621               Записывает в MinimumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Minimum).ToString<float>()
622               Записывает в MaximumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Maximum).ToString<float>()
624               Если (ControlElement->Settings.LimitEnabled.Num() == 1)
626                 Объявляет — FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings Settings;
627                 Записывает в Settings.Enabled значение ControlElement->Settings.LimitEnabled[0]
628                 Вызывает FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings::StaticStruct()->ExportText(SettingsValue, &Settings, &Settings, nullptr, PPF_None, nullptr)
630               Выходит из ближайшего цикла или switch — break;
632             Ветка ERigControlType::Integer
634               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddAnimationChannelInteger::StaticStruct()
635               Записывает в TypeIndex значение RigVMTypeUtils::TypeIndex::Int32
636               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<int32>()
637               Записывает в MinimumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Minimum).ToString<int32>()
638               Записывает в MaximumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Maximum).ToString<int32>()
640               Если (ControlElement->Settings.LimitEnabled.Num() == 1)
642                 Объявляет — FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings Settings;
643                 Записывает в Settings.Enabled значение ControlElement->Settings.LimitEnabled[0]
644                 Вызывает FRigUnit_HierarchyAddAnimationChannelSingleLimitSettings::StaticStruct()->ExportText(SettingsValue, &Settings, &Settings, nullptr, PPF_None, nullptr)
646               Выходит из ближайшего цикла или switch — break;
648             Ветка ERigControlType::Vector2D
650               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddAnimationChannelVector2D::StaticStruct()
651               Записывает в TypeIndex значение FRigVMRegistry::Get().GetTypeIndex<FVector2D>()
652               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<FVector2D>()
653               Записывает в MinimumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Minimum).ToString<FVector2D>()
654               Записывает в MaximumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Maximum).ToString<FVector2D>()
656               Если (ControlElement->Settings.LimitEnabled.Num() == 2)
658                 Объявляет — FRigUnit_HierarchyAddAnimationChannel2DLimitSettings Settings;
659                 Записывает в Settings.X значение ControlElement->Settings.LimitEnabled[0]
660                 Записывает в Settings.Y значение ControlElement->Settings.LimitEnabled[1]
661                 Вызывает FRigUnit_HierarchyAddAnimationChannel2DLimitSettings::StaticStruct()->ExportText(SettingsValue, &Settings, &Settings, nullptr, PPF_None, nullptr)
663               Выходит из ближайшего цикла или switch — break;
665             Ветка ERigControlType::Position
667               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddAnimationChannelVector::StaticStruct()
668               Записывает в TypeIndex значение FRigVMRegistry::Get().GetTypeIndex<FVector>()
669               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<FVector>()
670               Записывает в MinimumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Minimum).ToString<FVector>()
671               Записывает в MaximumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Maximum).ToString<FVector>()
673               Если (ControlElement->Settings.LimitEnabled.Num() == 3)
675                 Объявляет — FRigUnit_HierarchyAddAnimationChannelVectorLimitSettings Settings;
676                 Записывает в Settings.X значение ControlElement->Settings.LimitEnabled[0]
677                 Записывает в Settings.Y значение ControlElement->Settings.LimitEnabled[1]
678                 Записывает в Settings.Z значение ControlElement->Settings.LimitEnabled[2]
679                 Вызывает FRigUnit_HierarchyAddAnimationChannelVectorLimitSettings::StaticStruct()->ExportText(SettingsValue, &Settings, &Settings, nullptr, PPF_None, nullptr)
681               Выходит из ближайшего цикла или switch — break;
683             Ветка ERigControlType::Scale
685               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddAnimationChannelScaleVector::StaticStruct()
686               Записывает в TypeIndex значение FRigVMRegistry::Get().GetTypeIndex<FVector>()
687               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<FVector>()
688               Записывает в MinimumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Minimum).ToString<FVector>()
689               Записывает в MaximumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Maximum).ToString<FVector>()
691               Если (ControlElement->Settings.LimitEnabled.Num() == 3)
693                 Объявляет — FRigUnit_HierarchyAddAnimationChannelVectorLimitSettings Settings;
694                 Записывает в Settings.X значение ControlElement->Settings.LimitEnabled[0]
695                 Записывает в Settings.Y значение ControlElement->Settings.LimitEnabled[1]
696                 Записывает в Settings.Z значение ControlElement->Settings.LimitEnabled[2]
697                 Вызывает FRigUnit_HierarchyAddAnimationChannelVectorLimitSettings::StaticStruct()->ExportText(SettingsValue, &Settings, &Settings, nullptr, PPF_None, nullptr)
699               Выходит из ближайшего цикла или switch — break;
701             Ветка ERigControlType::Rotator
703               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddAnimationChannelRotator::StaticStruct()
704               Записывает в TypeIndex значение FRigVMRegistry::Get().GetTypeIndex<FRotator>()
705               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<FRotator>()
706               Записывает в MinimumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Minimum).ToString<FRotator>()
707               Записывает в MaximumValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Maximum).ToString<FRotator>()
709               Если (ControlElement->Settings.LimitEnabled.Num() == 3)
711                 Объявляет — FRigUnit_HierarchyAddAnimationChannelRotatorLimitSettings Settings;
712                 Записывает в Settings.Pitch значение ControlElement->Settings.LimitEnabled[0]
713                 Записывает в Settings.Yaw значение ControlElement->Settings.LimitEnabled[1]
714                 Записывает в Settings.Roll значение ControlElement->Settings.LimitEnabled[2]
715                 Вызывает FRigUnit_HierarchyAddAnimationChannelRotatorLimitSettings::StaticStruct()->ExportText(SettingsValue, &Settings, &Settings, nullptr, PPF_None, nullptr)
717               Выходит из ближайшего цикла или switch — break;
719             Ветка default
721               Выходит из ближайшего цикла или switch — break;
725           Если (UnitNodeStruct == nullptr)
727             Переходит к следующей итерации — continue;
730           Объявляет — URigVMNode* AddControlNode = GraphController->AddUnitNode(UnitNodeStruct, FRigUnit::GetMethodName(), NodePosition);
731           Обновляет NodePosition операцией += с NodePositionIncrement
732           Вызывает AddParentItemLink(Key, AddControlNode)
734           Если (LastPin)
736             Если (const URigVMPin* NextPin = AddControlNode->FindExecutePin())
738               Вызывает GraphController->AddLink(LastPin->GetPinPath(), NextPin->GetPinPath(), true)
739               Записывает в LastPin значение NextPin
743           Вызывает GraphController->ResolveWildCardPin(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddAnimationChannelFloat, InitialValue))->GetPinPath(), TypeIndex, true)
744           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddAnimationChannelFloat, Name))->GetPinPath(), Key.Name.ToString(), true, true)
745           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddAnimationChannelFloat, Parent))->GetPinPath(), ParentDefault, true, true)
746           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddAnimationChannelFloat, InitialValue))->GetPinPath(), InitialValue, true, true)
747           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddAnimationChannelFloat, MinimumValue))->GetPinPath(), MinimumValue, true, true)
748           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddAnimationChannelFloat, MaximumValue))->GetPinPath(), MaximumValue, true, true)
750           Если (!SettingsValue.IsEmpty())
752             Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddAnimationChannelFloat, LimitsEnabled))->GetPinPath(), SettingsValue, true, true)
755         Иначе
757           Объявляет — UScriptStruct* UnitNodeStruct = nullptr;
758           Объявляет — TRigVMTypeIndex TypeIndex = INDEX_NONE;
759           Объявляет — FString InitialValue;
760           Выбор ветви — switch(ControlElement->Settings.ControlType)
762             Ветка ERigControlType::Float
763             Ветка ERigControlType::ScaleFloat
765               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddControlFloat::StaticStruct()
766               Записывает в TypeIndex значение RigVMTypeUtils::TypeIndex::Float
767               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<float>()
768               Выходит из ближайшего цикла или switch — break;
770             Ветка ERigControlType::Integer
772               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddControlInteger::StaticStruct()
773               Записывает в TypeIndex значение RigVMTypeUtils::TypeIndex::Int32
774               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<int32>()
775               Выходит из ближайшего цикла или switch — break;
777             Ветка ERigControlType::Vector2D
779               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddControlVector2D::StaticStruct()
780               Записывает в TypeIndex значение FRigVMRegistry::Get().GetTypeIndex<FVector2D>()
781               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<FVector2D>()
782               Выходит из ближайшего цикла или switch — break;
784             Ветка ERigControlType::Position
785             Ветка ERigControlType::Scale
787               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddControlVector::StaticStruct()
788               Записывает в TypeIndex значение FRigVMRegistry::Get().GetTypeIndex<FVector>()
789               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<FVector>()
790               Выходит из ближайшего цикла или switch — break;
792             Ветка ERigControlType::Rotator
794               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddControlRotator::StaticStruct()
795               Записывает в TypeIndex значение FRigVMRegistry::Get().GetTypeIndex<FRotator>()
796               Записывает в InitialValue значение InHierarchy->GetControlValue(Key, ERigControlValueType::Initial).ToString<FRotator>()
797               Выходит из ближайшего цикла или switch — break;
799             Ветка ERigControlType::Transform
800             Ветка ERigControlType::TransformNoScale
801             Ветка ERigControlType::EulerTransform
803               Записывает в UnitNodeStruct значение FRigUnit_HierarchyAddControlTransform::StaticStruct()
804               Записывает в TypeIndex значение FRigVMRegistry::Get().GetTypeIndex<FTransform>()
805               Объявляет — const FTransform InitialTransform = InHierarchy->GetInitialLocalTransform(Key);
806               Вызывает TBaseStructure<FTransform>::Get()->ExportText(InitialValue, &InitialTransform, nullptr, nullptr, PPF_None, nullptr)
807               Выходит из ближайшего цикла или switch — break;
809             Ветка default
811               Выходит из ближайшего цикла или switch — break;
815           Если (UnitNodeStruct == nullptr)
817             Переходит к следующей итерации — continue;
820           Объявляет — URigVMNode* AddControlNode = GraphController->AddUnitNode(UnitNodeStruct, FRigUnit::GetMethodName(), NodePosition);
821           Обновляет NodePosition операцией += с NodePositionIncrement
822           Вызывает AddParentItemLink(Key, AddControlNode)
824           Если (LastPin)
826             Если (const URigVMPin* NextPin = AddControlNode->FindExecutePin())
828               Вызывает GraphController->AddLink(LastPin->GetPinPath(), NextPin->GetPinPath(), true)
829               Записывает в LastPin значение NextPin
833           Вызывает GraphController->ResolveWildCardPin(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddControlInteger, InitialValue))->GetPinPath(), TypeIndex, true)
834           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Name))->GetPinPath(), Key.Name.ToString(), true, true)
835           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Parent))->GetPinPath(), ParentDefault, true, true)
836           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddControlElement, OffsetSpace))->GetPinPath(), TEXT("LocalSpace"), true, true)
837           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddControlElement, OffsetTransform))->GetPinPath(), OffsetDefault, true, true)
838           Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddControlInteger, InitialValue))->GetPinPath(), InitialValue, true, true)
840           Если (const FStructProperty* SettingsProperty = CastField<FStructProperty>(UnitNodeStruct->FindPropertyByName(TEXT("Settings"))))
842             Объявляет — UScriptStruct* SettingsStruct = CastChecked<UScriptStruct>(SettingsProperty->Struct);
843             Объявляет — FStructOnScope SettingsScope(SettingsStruct);
844             Объявляет — FRigUnit_HierarchyAddControl_Settings* Settings = (FRigUnit_HierarchyAddControl_Settings*)SettingsScope.GetStructMemory();
845             Вызывает Settings->ConfigureFrom(ControlElement, ControlElement->Settings)
846             Объявляет — FString SettingsDefault;
847             Вызывает SettingsStruct->ExportText(SettingsDefault, Settings, nullptr, nullptr, PPF_None, nullptr)
849             Вызывает GraphController->SetPinDefaultValue(AddControlNode->FindPin(SettingsProperty->GetName())->GetPinPath(), SettingsDefault, true, true)
853       Иначе
853         Если (Key.Type == ERigElementType::Socket)
855           Объявляет — FString ParentDefault, TransformDefault;
856           Вызывает GetParentAndTransformDefaults(Key, ParentDefault, TransformDefault)
858           Объявляет — URigVMNode* AddSocketNode = GraphController->AddUnitNode(FRigUnit_HierarchyAddSocket::StaticStruct(), FRigUnit::GetMethodName(), NodePosition);
859           Обновляет NodePosition операцией += с NodePositionIncrement
860           Вызывает AddParentItemLink(Key, AddSocketNode)
861           Вызывает SpawnerNodes.Add(AddSocketNode)
863           Если (LastPin)
865             Если (const URigVMPin* NextPin = AddSocketNode->FindExecutePin())
867               Вызывает GraphController->AddLink(LastPin->GetPinPath(), NextPin->GetPinPath(), true)
868               Записывает в LastPin значение NextPin
872           Вызывает GraphController->SetPinDefaultValue(AddSocketNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Name))->GetPinPath(), Key.Name.ToString(), true, true)
873           Вызывает GraphController->SetPinDefaultValue(AddSocketNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Parent))->GetPinPath(), ParentDefault, true, true)
874           Вызывает GraphController->SetPinDefaultValue(AddSocketNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddNull, Space))->GetPinPath(), TEXT("LocalSpace"), true, true)
875           Вызывает GraphController->SetPinDefaultValue(AddSocketNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddNull, Transform))->GetPinPath(), TransformDefault, true, true)
879 Если (bRemoveElements && InHierarchy)
881   Вызывает InHierarchy->Modify()
882   Перебор — for(const FRigElementKey& Key : InKeys)
884     Вызывает InHierarchy->GetController(true)->RemoveElement(Key, true)
888 Возвращает SpawnerNodes
```

<a id="sym-43455"></a>

## IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes::__anond1a355940202

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 498 · function

```
IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes::__anond1a355940202(const FRigElementKey& InKey, FString& OutParentDefault, FString& OutTransformDefault)
```

Лямбда AST · строки 498–506

```
497 Захват лямбды — [InHierarchy]
499 Объявляет — const FRigElementKey Parent = InHierarchy->GetFirstParent(InKey);
500 Вызывает OutParentDefault.Reset()
501 Вызывает FRigElementKey::StaticStruct()->ExportText(OutParentDefault, &Parent, nullptr, nullptr, PPF_None, nullptr)
503 Объявляет — const FTransform Transform = InHierarchy->GetInitialLocalTransform(InKey);
504 Вызывает OutTransformDefault.Reset()
505 Вызывает TBaseStructure<FTransform>::Get()->ExportText(OutTransformDefault, &Transform, nullptr, nullptr, PPF_None, nullptr)
```

<a id="sym-43456"></a>

## IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes::__anond1a355940302

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 511 · function

```
IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes::__anond1a355940302(const FRigElementKey& Key, URigVMNode* Node)
```

Лямбда AST · строки 511–522

```
509 Захват лямбды — [GraphController, InHierarchy, &SpawnerNodes, &ParentItemPinMap]
512 Вызывает SpawnerNodes.Add(Node)
513 Вызывает ParentItemPinMap.Add(Key, Node->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Item)))
515 Если (const URigVMPin** SourcePin = ParentItemPinMap.Find(InHierarchy->GetFirstParent(Key)))
517   Если (const URigVMPin* TargetPin = Node->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HierarchyAddElement, Parent)))
519     Вызывает GraphController->AddLink((*SourcePin)->GetPinPath(), TargetPin->GetPinPath(), true)
```

<a id="sym-43457"></a>

## IControlRigEditorAssetInterface::GetRigModuleIcon

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 893 · function

```
UTexture2D * IControlRigEditorAssetInterface::GetRigModuleIcon() const
```

AST · строки 893–903

```
895 Если (IsControlRigModule())
897   Если (UTexture2D* Icon = Cast<UTexture2D>(GetRigModuleSettings().Icon.TryLoad()))
899     Возвращает Icon
902 Возвращает nullptr
```

<a id="sym-43458"></a>

## IControlRigEditorAssetInterface::GetDebuggedControlRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 905 · function

```
UControlRig * IControlRigEditorAssetInterface::GetDebuggedControlRig()
```

AST · строки 905–908

```
907 Возвращает Cast<UControlRig>(GetRigVMAssetInterface()->GetDebuggedRigVMHost())
```

<a id="sym-43459"></a>

## IControlRigEditorAssetInterface::SetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 910 · function

```
void IControlRigEditorAssetInterface::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty)
```

AST · строки 910–926

```
912 Ветка препроцессора — #if WITH_EDITORONLY_DATA
913   Если (bMarkAsDirty)
915     Вызывает Modify()
918   Вызывает SetPreviewMeshImpl(PreviewMesh)
920   Если (IsControlRigModule())
922     Вызывает GetSourceHierarchyImport().Reset()
923     Вызывает GetSourceCurveImport().Reset()
```

<a id="sym-43460"></a>

## IControlRigEditorAssetInterface::Serialize

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 928 · function

```
void IControlRigEditorAssetInterface::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 928–993

```
930 Вызывает UE_RIGVM_ARCHIVETRACE_SCOPE(Ar, FString::Printf(TEXT("IControlRigEditorAssetInterface(%s)"), *GetName()))
932 Если (IsValidChecked(GetObject()))
934   Вызывает GetRigVMClient()->SetOuterClientHost(GetObject(), TEXT("RigVMClient"))
935   Вызывает GetModularRigModel().SetOuterModelHost(GetOuterForModularModel())
938 Вызывает GetRigVMAssetInterface()->IRigVMEditorAssetInterface::SerializeImpl(Ar)
939 Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("Super::Serialize"))
941 Если (Ar.IsObjectReferenceCollector())
943   Вызывает Ar.UsingCustomVersion(FControlRigObjectVersion::GUID)
946   Если (IsModularRig())
948     Вызывает GetModularRigModel().ForEachModule([&Ar](const FRigModuleReference* Module) { UObject* Asset = Module->ControlRigAssetReference.Get(); Ar << Asset; return true; })
956   Ветка препроцессора — #if WITH_EDITORONLY_DATA
957     Если (Ar.IsCooking() && GetRigVMAssetInterface()->IsReferencedObjectPathsStored())
959       Перебор — for (FSoftObjectPath ObjectPath : GetRigVMAssetInterface()->GetReferencedObjectPaths())
961         Вызывает ObjectPath.Serialize(Ar)
964     Фрагмент с неоднозначным синтаксисом — else
967   Объявляет — TArray<TScriptInterface<IRigVMGraphFunctionHost>> ReferencedFunctionHosts = GetRigVMAssetInterface()->GetReferencedFunctionHosts(false);
969   Перебор — for(TScriptInterface<IRigVMGraphFunctionHost> ReferencedFunctionHost : ReferencedFunctionHosts)
971     Если (TScriptInterface<IRigVMRuntimeAssetInterface> BPGeneratedClass = ReferencedFunctionHost.GetObject())
973       Операция — Ar << BPGeneratedClass
977   Перебор — for(const TSoftObjectPtr<UControlRigShapeLibrary>& ShapeLibraryPtr : GetShapeLibraries())
979     Если (ShapeLibraryPtr.IsValid())
981       Объявляет — UControlRigShapeLibrary* ShapeLibrary = ShapeLibraryPtr.Get();
982       Операция — Ar << ShapeLibrary
988 Если (Ar.IsLoading())
990   Вызывает GetModularRigModel().UpdateCachedChildren()
991   Вызывает GetModularRigModel().Connections.UpdateFromConnectionList()
```

<a id="sym-43461"></a>

## IControlRigEditorAssetInterface::Serialize::__anond1a355940402

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 949 · function

```
IControlRigEditorAssetInterface::Serialize::__anond1a355940402(const FRigModuleReference* Module)
```

Лямбда AST · строки 949–953

```
948 Захват лямбды — [&Ar]
950 Объявляет — UObject* Asset = Module->ControlRigAssetReference.Get();
951 Операция — Ar << Asset
952 Возвращает true
```

<a id="sym-43462"></a>

## IControlRigEditorAssetInterface::GetBlueprintClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 995 · function

```
UClass * IControlRigEditorAssetInterface::GetBlueprintClass() const
```

AST · строки 995–998

```
997 Возвращает GetRigVMAssetInterface()->GetRigVMGeneratedClassPrototype()
```

<a id="sym-43463"></a>

## IControlRigEditorAssetInterface::PreSave

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1000 · function

```
void IControlRigEditorAssetInterface::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1000–1058

```
1005 Записывает в GetRigVMAssetInterface()->GetVMCompileSettings().ASTSettings.bFoldAssignments значение true
1006 Записывает в GetRigVMAssetInterface()->GetVMCompileSettings().ASTSettings.bFoldLiterals значение true
1008 Записывает в GetExposesAnimatableControls() значение false
1009 Вызывает GetHierarchy()->ForEach<FRigControlElement>([this](FRigControlElement* ControlElement) -> bool { if (GetHierarchy()->IsAnimatable(ControlElement)) { GetExposesAnimatableControls() = true; return false; } return true; })
1019 Если (IsControlRigModule())
1021   Объявляет — URigHierarchy* DebuggedHierarchy = GetHierarchy();
1022   Если (UControlRig* DebuggedRig = Cast<UControlRig>(GetObjectBeingDebugged()))
1024     Записывает в DebuggedHierarchy значение DebuggedRig->GetHierarchy()
1027   Объявляет — TGuardValue<bool> SuspendNotifGuard(GetHierarchy()->GetSuspendNotificationsFlag(), true);
1028   Объявляет — TGuardValue<bool> SuspendNotifGuardOnDebuggedHierarchy(DebuggedHierarchy->GetSuspendNotificationsFlag(), true);
1030   Вызывает UpdateExposedModuleConnectors()
1032   Вызывает GetSourceHierarchyImport().Reset()
1033   Вызывает GetSourceCurveImport().Reset()
1036 Если (IsControlRigModule())
1038   Вызывает SetControlRigType(EControlRigType::RigModule)
1039   Вызывает SetItemTypeDisplayName(TEXT("Rig Module"))
1040   Вызывает SetCustomThumbnail(GetRigModuleSettings().Icon.ToString())
1042 Иначе
1042   Если (IsModularRig())
1044     Вызывает SetControlRigType(EControlRigType::ModularRig)
1045     Вызывает SetItemTypeDisplayName(TEXT("Modular Rig"))
1047   Иначе
1049     Вызывает SetControlRigType(EControlRigType::IndependentRig)
1050     Вызывает SetItemTypeDisplayName(TEXT("Control Rig"))
1053 Если (IsModularRig())
1055   Записывает в GetModuleReferenceData() значение GetModuleReferenceDataImpl()
1056   Вызывает IAssetRegistry::GetChecked().AssetTagsFinalized(*GetObject())
```

<a id="sym-43464"></a>

## IControlRigEditorAssetInterface::PreSave::__anond1a355940502

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1010 · function

```
bool IControlRigEditorAssetInterface::PreSave::__anond1a355940502(FRigControlElement* ControlElement)
```

Лямбда AST · строки 1010–1017

```
1009 Захват лямбды — [this]
1011 Если (GetHierarchy()->IsAnimatable(ControlElement))
1013   Записывает в GetExposesAnimatableControls() значение true
1014   Возвращает false
1016 Возвращает true
```

<a id="sym-43465"></a>

## IControlRigEditorAssetInterface::FindReferencesToModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1060 · function

```
TArray<FModuleReferenceData> IControlRigEditorAssetInterface::FindReferencesToModule() const
```

AST · строки 1060–1122

```
1062 Объявляет — TArray<FModuleReferenceData> Result;
1063 Если (!IsControlRigModule())
1065   Возвращает Result
1068 Объявляет — const FControlRigAssetStrongReference RigModuleSource = GetControlRigAssetReference();
1069 Если (!RigModuleSource.IsValid())
1071   Возвращает Result
1075 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1078 Объявляет — TArray<FAssetData> AssetDataList;
1079 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UControlRigEditorAssetInterface::StaticClass()->GetClassPathName(), AssetDataList, true)
1081 Объявляет — static const FLazyName ModuleReferenceDataName(TEXT("ModuleReferenceData"));
1083 Перебор — for(const FAssetData& AssetData : AssetDataList)
1085   Объявляет — UClass* AssetClass = FindObject<UClass>(AssetData.AssetClassPath);
1086   Если (!AssetClass)
1088     Переходит к следующей итерации — continue;
1091   Объявляет — FArrayProperty* ModuleReferenceDataProperty = CastField<FArrayProperty>(AssetClass->StaticClass()->FindPropertyByName(ModuleReferenceDataName));
1092   Если (!ModuleReferenceDataProperty)
1094     Переходит к следующей итерации — continue;
1098   Если (IControlRigEditorAssetInterface::GetRigType(AssetData) != EControlRigType::ModularRig)
1100     Переходит к следующей итерации — continue;
1103   Объявляет — const FString ModularRigDataString = AssetData.GetTagValueRef<FString>(ModuleReferenceDataName);
1104   Если (ModularRigDataString.IsEmpty())
1106     Переходит к следующей итерации — continue;
1109   Объявляет — TArray<FModuleReferenceData> Modules;
1110   Вызывает ModuleReferenceDataProperty->ImportText_Direct(*ModularRigDataString, &Modules, nullptr, EPropertyPortFlags::PPF_None)
1112   Перебор — for (FModuleReferenceData& Module : Modules)
1114     Если (Module.ReferencedModuleAsset == RigModuleSource.Get())
1116       Вызывает Result.Add(Module)
1121 Возвращает Result
```

<a id="sym-43466"></a>

## IControlRigEditorAssetInterface::GetRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1124 · function

```
EControlRigType IControlRigEditorAssetInterface::GetRigType(const FAssetData & InAsset)
```

AST · строки 1124–1149

```
1126 Объявляет — EControlRigType Result = EControlRigType::MAX;
1127 Объявляет — static const FLazyName ControlRigTypeName( TEXT("ControlRigType"));
1129 Объявляет — UClass* AssetClass = FindObject<UClass>(InAsset.AssetClassPath);
1130 Если (!AssetClass)
1132   Возвращает Result
1135 Объявляет — FProperty* ControlRigTypeProperty = CastField<FProperty>(AssetClass->FindPropertyByName(ControlRigTypeName));
1136 Если (!ControlRigTypeProperty)
1138   Возвращает Result
1141 Объявляет — const FString ControlRigTypeString = InAsset.GetTagValueRef<FString>(ControlRigTypeName);
1142 Если (ControlRigTypeString.IsEmpty())
1144   Возвращает Result
1147 Вызывает ControlRigTypeProperty->ImportText_Direct(*ControlRigTypeString, &Result, nullptr, EPropertyPortFlags::PPF_None)
1148 Возвращает Result
```

<a id="sym-43467"></a>

## IControlRigEditorAssetInterface::GetReferencesToRigModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1151 · function

```
TArray<FSoftObjectPath> IControlRigEditorAssetInterface::GetReferencesToRigModule(const FAssetData & InModuleAsset)
```

AST · строки 1151–1247

```
1153 Объявляет — TArray<FSoftObjectPath> Result;
1154 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1155 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.GetRegistry();
1157 Объявляет — TArray<FName> PackageDependencies;
1158 Вызывает AssetRegistry.GetReferencers(InModuleAsset.PackageName, PackageDependencies)
1160 Перебор — for (FName& DependencyPath : PackageDependencies)
1162   Объявляет — TArray<FAssetData> Assets;
1163   Вызывает AssetRegistry.GetAssetsByPackageName(DependencyPath, Assets)
1165   Перебор — for (const FAssetData& DependencyData : Assets)
1167     Если (DependencyData.IsAssetLoaded())
1169       Если (IControlRigEditorAssetInterface* Blueprint = Cast<IControlRigEditorAssetInterface>(DependencyData.GetAsset()))
1171         Если (Blueprint->IsModularRig())
1173           Объявляет — TArray<const FRigModuleReference*> Modules = Blueprint->GetModularRigModel().FindModuleInstancesOfClass(InModuleAsset);
1174           Перебор — for (const FRigModuleReference* Module : Modules)
1176             Объявляет — FSoftObjectPath ModulePath = DependencyData.GetSoftObjectPath();
1177             Вызывает ModulePath.SetSubPathString(Module->GetModulePath().GetPath())
1178             Вызывает Result.Add(ModulePath)
1182       Иначе
1182         Если (UControlRigBlueprintGeneratedClass* Generated = Cast<UControlRigBlueprintGeneratedClass>(DependencyData.GetAsset()))
1184           Если (Generated->ControlRigType == EControlRigType::ModularRig)
1186             Перебор — for (FModuleReferenceData& Module : Generated->ModuleReferenceData)
1188               Если (Module.ReferencedModuleAsset == InModuleAsset.GetClass() || Module.ReferencedModuleAsset.ToSoftObjectPath() == InModuleAsset.GetSoftObjectPath())
1190                 Объявляет — FSoftObjectPath ModulePath = DependencyData.GetSoftObjectPath();
1191                 Вызывает ModulePath.SetSubPathString(Module.ModulePath)
1192                 Вызывает Result.Add(ModulePath)
1198     Иначе
1201       Если (IControlRigEditorAssetInterface::GetRigType(DependencyData) != EControlRigType::ModularRig)
1203         Переходит к следующей итерации — continue;
1206       Объявляет — UClass* AssetClass = FindObject<UClass>(DependencyData.AssetClassPath);
1207       Если (!AssetClass)
1209         Переходит к следующей итерации — continue;
1212       Объявляет — static const FLazyName ModuleReferenceDataName(TEXT("ModuleReferenceData"));
1213       Объявляет — FArrayProperty* ModuleReferenceDataProperty = CastField<FArrayProperty>(AssetClass->StaticClass()->FindPropertyByName(ModuleReferenceDataName));
1214       Если (!ModuleReferenceDataProperty)
1216         Переходит к следующей итерации — continue;
1218       Объявляет — const FString ModularRigDataString = DependencyData.GetTagValueRef<FString>(ModuleReferenceDataName);
1219       Если (ModularRigDataString.IsEmpty())
1221         Переходит к следующей итерации — continue;
1226       Объявляет — TArray<FModuleReferenceData> Modules;
1227       Вызывает ModuleReferenceDataProperty->ImportText_Direct(*ModularRigDataString, &Modules, nullptr, EPropertyPortFlags::PPF_None)
1229       Перебор — for (const FModuleReferenceData& Module : Modules)
1231         Объявляет — FTopLevelAssetPath ModulePath = Module.ReferencedModuleAsset.ToSoftObjectPath().GetAssetPath();
1232         Объявляет — FString AssetName = ModulePath.GetAssetName().ToString();
1233         Вызывает AssetName.RemoveFromEnd(TEXT("_C"))
1234         Записывает в ModulePath значение FTopLevelAssetPath(ModulePath.GetPackageName(), *AssetName)
1235         Если (ModulePath == InModuleAsset.GetSoftObjectPath().GetAssetPath())
1237           Объявляет — FSoftObjectPath ResultModulePath = DependencyData.GetSoftObjectPath();
1238           Вызывает ResultModulePath.SetSubPathString(Module.ModulePath)
1239           Вызывает Result.Add(ResultModulePath)
1246 Возвращает Result
```

<a id="sym-43468"></a>

## IControlRigEditorAssetInterface::GetModuleReferenceDataImpl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1249 · function

```
TArray<FModuleReferenceData> IControlRigEditorAssetInterface::GetModuleReferenceDataImpl() const
```

AST · строки 1249–1259

```
1251 Объявляет — TArray<FModuleReferenceData> Result;
1252 Вызывает Result.Reserve(GetModularRigModel().Modules.Num())
1253 Вызывает GetModularRigModel().ForEachModule([&Result](const FRigModuleReference* Module) -> bool { Result.Add(Module); return true; })
1258 Возвращает Result
```

<a id="sym-43469"></a>

## IControlRigEditorAssetInterface::GetModuleReferenceDataImpl::__anond1a355940602

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1254 · function

```
bool IControlRigEditorAssetInterface::GetModuleReferenceDataImpl::__anond1a355940602(const FRigModuleReference* Module)
```

Лямбда AST · строки 1254–1257

```
1253 Захват лямбды — [&Result]
1255 Вызывает Result.Add(Module)
1256 Возвращает true
```

<a id="sym-43470"></a>

## IControlRigEditorAssetInterface::UpdateExposedModuleConnectors

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1261 · function

```
void IControlRigEditorAssetInterface::UpdateExposedModuleConnectors() const
```

AST · строки 1261–1276

```
1263 Объявляет — IControlRigEditorAssetInterface* MutableThis = ((IControlRigEditorAssetInterface*)this);
1264 Вызывает MutableThis->GetRigModuleSettings().ExposedConnectors.Reset()
1265 Вызывает GetHierarchy()->ForEach<FRigConnectorElement>([MutableThis, this](const FRigConnectorElement* ConnectorElement) -> bool { const FRigElementKey ConnectorKey = ConnectorElement->GetKey().ConvertToModuleNameFormat(&GetModularRigModel().PreviousModulePaths); FRigModuleConnector ExposedConnector; ExposedConnector.Name = ConnectorKey.Name.ToString(); ExposedConnector.Settings = ConnectorElement->Settings; MutableThis->GetRigModuleSettings().ExposedConnectors.Add(ExposedConnector); return true; })
1275 Вызывает PropagateHierarchyFromBPToInstances()
```

<a id="sym-43471"></a>

## IControlRigEditorAssetInterface::UpdateExposedModuleConnectors::__anond1a355940702

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1266 · function

```
bool IControlRigEditorAssetInterface::UpdateExposedModuleConnectors::__anond1a355940702(const FRigConnectorElement* ConnectorElement)
```

Лямбда AST · строки 1266–1274

```
1265 Захват лямбды — [MutableThis, this]
1267 Объявляет — const FRigElementKey ConnectorKey = ConnectorElement->GetKey().ConvertToModuleNameFormat(&GetModularRigModel().PreviousModulePaths);
1269 Объявляет — FRigModuleConnector ExposedConnector;
1270 Записывает в ExposedConnector.Name значение ConnectorKey.Name.ToString()
1271 Записывает в ExposedConnector.Settings значение ConnectorElement->Settings
1272 Вызывает MutableThis->GetRigModuleSettings().ExposedConnectors.Add(ExposedConnector)
1273 Возвращает true
```

<a id="sym-43472"></a>

## IControlRigEditorAssetInterface::GetOverrideSubjects

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1280 · function

```
TArray<FOverrideStatusSubject> IControlRigEditorAssetInterface::GetOverrideSubjects() const
```

AST · строки 1280–1303

```
1282 Объявляет — TArray<FOverrideStatusSubject> Subjects;
1284 Если (const UModularRig* DebuggedRig = Cast<UModularRig>(GetObjectBeingDebugged()))
1286   Вызывает GetModularRigModel().ForEachModule([&Subjects, DebuggedRig](const FRigModuleReference* ModuleReference) -> bool { if(const FRigModuleInstance* ModuleInstance = DebuggedRig->FindModule(ModuleReference->Name)) { if(const UControlRig* ModuleRig = ModuleInstance->GetRig()) { for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides) { Subjects.Add({ModuleRig, Override.ToPropertyPath()}); } } } return true; })
1302 Возвращает Subjects
```

<a id="sym-43473"></a>

## IControlRigEditorAssetInterface::GetOverrideSubjects::__anond1a355940802

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1287 · function

```
bool IControlRigEditorAssetInterface::GetOverrideSubjects::__anond1a355940802(const FRigModuleReference* ModuleReference)
```

Лямбда AST · строки 1287–1299

```
1286 Захват лямбды — [&Subjects, DebuggedRig]
1288 Если (const FRigModuleInstance* ModuleInstance = DebuggedRig->FindModule(ModuleReference->Name))
1290   Если (const UControlRig* ModuleRig = ModuleInstance->GetRig())
1292     Перебор — for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides)
1294       Вызывает Subjects.Add({ModuleRig, Override.ToPropertyPath()})
1298 Возвращает true
```

<a id="sym-43474"></a>

## IControlRigEditorAssetInterface::GetOverrideSubjectsHash

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1305 · function

```
uint32 IControlRigEditorAssetInterface::GetOverrideSubjectsHash() const
```

AST · строки 1305–1317

```
1307 Объявляет — uint32 Hash = 0;
1309 Вызывает GetModularRigModel().ForEachModule([&Hash](const FRigModuleReference* ModuleReference) -> bool { Hash = HashCombine(Hash, GetTypeHash(ModuleReference->Name)); Hash = HashCombine(Hash, GetTypeHash(ModuleReference->ConfigOverrides)); return true; })
1316 Возвращает Hash
```

<a id="sym-43475"></a>

## IControlRigEditorAssetInterface::GetOverrideSubjectsHash::__anond1a355940902

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1310 · function

```
bool IControlRigEditorAssetInterface::GetOverrideSubjectsHash::__anond1a355940902(const FRigModuleReference* ModuleReference)
```

Лямбда AST · строки 1310–1314

```
1309 Захват лямбды — [&Hash]
1311 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ModuleReference->Name))
1312 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ModuleReference->ConfigOverrides))
1313 Возвращает true
```

<a id="sym-43476"></a>

## IControlRigEditorAssetInterface::FindHostMemberVariableUniqueName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1319 · function

```
FName IControlRigEditorAssetInterface::FindHostMemberVariableUniqueName(TSharedPtr<FRigVMNameValidator> InNameValidator,const FString & InBaseName)
```

AST · строки 1319–1348

```
1321 Объявляет — FString BaseName = InBaseName;
1322 Если (InNameValidator->IsValid(BaseName, false) == EValidatorResult::ContainsInvalidCharacters)
1324   Перебор — for (TCHAR& TestChar : BaseName)
1326     Перебор — for (TCHAR BadChar : UE_BLUEPRINT_INVALID_NAME_CHARACTERS)
1328       Если (TestChar == BadChar)
1330         Записывает в TestChar значение TEXT('_')
1331         Выходит из ближайшего цикла или switch — break;
1337 Объявляет — FString KismetName = BaseName;
1339 Объявляет — int32 Suffix = 0;
1340 Цикл с условием — while (InNameValidator->IsValid(KismetName, false) != EValidatorResult::Ok)
1342   Записывает в KismetName значение FString::Printf(TEXT("%s_%d"), *BaseName, Suffix)
1343   Операция — Suffix++
1347 Возвращает *KismetName
```

<a id="sym-43477"></a>

## IControlRigEditorAssetInterface::ResolveConnector

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1352 · function

```
bool IControlRigEditorAssetInterface::ResolveConnector(const FRigElementKey & DraggedKey,const FRigElementKey & TargetKey,bool bSetupUndoRedo)
```

Возвращает результат ResolveConnectorToArray с аргументами DraggedKey, {TargetKey}, bSetupUndoRedo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1352–1355

```
1354 Возвращает ResolveConnectorToArray(DraggedKey, {TargetKey}, bSetupUndoRedo)
```

<a id="sym-43478"></a>

## IControlRigEditorAssetInterface::ResolveConnectorToArray

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1357 · function

```
bool IControlRigEditorAssetInterface::ResolveConnectorToArray(const FRigElementKey & DraggedKey,const TArray<FRigElementKey> & TargetKeys,bool bSetupUndoRedo)
```

AST · строки 1357–1441

```
1359 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResolveConnector", "Resolve connector"));
1361 Если (bSetupUndoRedo)
1363   Вызывает Modify()
1366 Объявляет — TArray<FRigElementKey> FilteredKeys = TargetKeys;
1367 Вызывает FilteredKeys.RemoveAll([](const FRigElementKey& Key) { return !Key.IsValid(); })
1372 Если (!FilteredKeys.IsEmpty())
1374   Объявляет — FRigElementKeyCollection& ExistingTargetKeys = GetArrayConnectionMap().FindOrAdd(DraggedKey);
1376   Если (ExistingTargetKeys.Num() == FilteredKeys.Num())
1378     Объявляет — bool bCompleteMatch = true;
1379     Цикл — for(int32 Index = 0; Index < ExistingTargetKeys.Num(); Index++)
1381       Если (ExistingTargetKeys[Index] != FilteredKeys[Index])
1383         Записывает в bCompleteMatch значение false
1384         Выходит из ближайшего цикла или switch — break;
1387     Если (bCompleteMatch)
1389       Возвращает false
1392   Записывает в ExistingTargetKeys.Keys значение FilteredKeys
1394   Если (IsModularRig())
1397     Если (UModularRigController* Controller = GetModularRigController())
1399       Вызывает Controller->ConnectConnectorToElements(DraggedKey, FilteredKeys, bSetupUndoRedo, GetModularRigSettings().bAutoResolve)
1402   Иначе
1404     Записывает в GetArrayConnectionMap().FindOrAdd(DraggedKey) значение ExistingTargetKeys
1407 Иначе
1409   Если (IsModularRig())
1412     Если (UModularRigController* Controller = GetModularRigController())
1414       Вызывает Controller->DisconnectConnector(DraggedKey, false, bSetupUndoRedo)
1417   Иначе
1419     Вызывает GetArrayConnectionMap().Remove(DraggedKey)
1423 Вызывает RecompileModularRig()
1425 Вызывает PropagateHierarchyFromBPToInstances()
1427 Если (UControlRig* ControlRig = Cast<UControlRig>(GetObjectBeingDebugged()))
1429   Перебор — for (UEdGraph* Graph : GetRigVMAssetInterface()->GetUberGraphs())
1431     Объявляет — UControlRigGraph* RigGraph = Cast<UControlRigGraph>(Graph);
1432     Если (RigGraph == nullptr)
1434       Переходит к следующей итерации — continue;
1436     Вызывает RigGraph->CacheNameLists(ControlRig->GetHierarchy(), &GetDrawContainer(), GetShapeLibraries())
1440 Возвращает true
```

<a id="sym-43479"></a>

## IControlRigEditorAssetInterface::ResolveConnectorToArray::__anond1a355940a02

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1368 · function

```
IControlRigEditorAssetInterface::ResolveConnectorToArray::__anond1a355940a02(const FRigElementKey& Key)
```

Лямбда AST · строки 1368–1370

```
1367 Захват лямбды — []
1369 Возвращает !Key.IsValid()
```

<a id="sym-43480"></a>

## IControlRigEditorAssetInterface::UpdateConnectionMapFromModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1443 · function

```
void IControlRigEditorAssetInterface::UpdateConnectionMapFromModel()
```

AST · строки 1443–1454

```
1445 Если (IsModularRig())
1447   Вызывает GetArrayConnectionMap().Reset()
1449   Перебор — for (const FModularRigSingleConnection& Connection : GetModularRigModel().Connections)
1451     Вызывает GetArrayConnectionMap().Add(Connection.Connector, {Connection.Targets})
```

<a id="sym-43481"></a>

## IControlRigEditorAssetInterface::PostLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1456 · function

```
void IControlRigEditorAssetInterface::PostLoad()
```

AST · строки 1456–1516

```
1458 Вызывает GetModularRigModel().PatchModelsOnLoad()
1460 Ветка препроцессора — #if WITH_EDITOR
1461   Если (IsControlRigModule() && GetHierarchy())
1464     Объявляет — TArray<FRigConnectorElement*> Connectors = GetHierarchy()->GetConnectors();
1465     Объявляет — const int32 NumPrimaryConnectors = Algo::CountIf(Connectors, [](const FRigConnectorElement* InConnector) -> bool { return InConnector->IsPrimary(); });
1469     Если (NumPrimaryConnectors > 1)
1471       Объявляет — bool bHasSeenPrimary = false;
1472       Перебор — for(FRigConnectorElement* Connector : Connectors)
1474         Если (bHasSeenPrimary)
1476           Записывает в Connector->Settings.Type значение EConnectorType::Secondary
1478         Иначе
1480           Записывает в bHasSeenPrimary значение Connector->IsPrimary()
1483       Вызывает UpdateExposedModuleConnectors()
1489 Объявляет — TMap<FRigElementKey, FRigElementKeyCollection> PreviousArrayConnectionMap;
1490 Вызывает Swap(PreviousArrayConnectionMap, GetArrayConnectionMap())
1492 Вызывает GetArrayConnectionMap().Reset()
1493 Перебор — for(TPair<FRigElementKey, FRigElementKeyCollection>& Connection : PreviousArrayConnectionMap)
1495   Объявляет — FRigElementKey Key = Connection.Key.ConvertToModuleNameFormat(&GetModularRigModel().PreviousModulePaths);
1496   Объявляет — FRigElementKeyCollection& Targets = Connection.Value;
1497   Перебор — for(FRigElementKey& TargetKey : Targets.Keys)
1499     Вызывает TargetKey.ConvertToModuleNameFormatInline(&GetModularRigModel().PreviousModulePaths)
1501   Вызывает GetArrayConnectionMap().Add(Key, Targets)
1504 Вызывает UpdateModularDependencyDelegates()
1506 Если (GetHierarchy())
1508   Вызывает GetHierarchy()->PatchElementMetadata(GetModularRigModel().PreviousModulePaths)
1509   Вызывает GetHierarchy()->PatchModularRigComponentKeys(GetModularRigModel().PreviousModulePaths)
1510   Вызывает GetHierarchy()->PatchZeroWeightAnimationChannels()
1513 Ветка препроцессора — #if WITH_EDITOR
1514   Записывает в EditorUndoClient значение MakePimpl<FControlRigEditorAssetUndoClient>(FControlRigEditorAssetUndoClient::FPrivateToken{}, GetObject())
```

<a id="sym-43482"></a>

## IControlRigEditorAssetInterface::PostLoad::__anond1a355940b02

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1466 · function

```
bool IControlRigEditorAssetInterface::PostLoad::__anond1a355940b02(const FRigConnectorElement* InConnector)
```

Лямбда AST · строки 1466–1468

```
1465 Захват лямбды — []
1467 Возвращает InConnector->IsPrimary()
```

<a id="sym-43483"></a>

## IControlRigEditorAssetInterface::HandlePackageDone

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1520 · function

```
void IControlRigEditorAssetInterface::HandlePackageDone()
```

AST · строки 1520–1557

```
1522 Если (ShapeLibrariesToLoadOnPackageLoaded.Num() > 0)
1524   Перебор — for(const FString& ShapeLibraryToLoadOnPackageLoaded : ShapeLibrariesToLoadOnPackageLoaded)
1526     Вызывает GetShapeLibraries().Add(LoadObject<UControlRigShapeLibrary>(nullptr, *ShapeLibraryToLoadOnPackageLoaded))
1529   Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(true, true);
1530   Перебор — for (UObject* Instance : ArchetypeInstances)
1532     Если (UControlRig* InstanceRig = Cast<UControlRig>(Instance))
1534       Записывает в InstanceRig->ShapeLibraries значение GetShapeLibraries()
1538   Вызывает ShapeLibrariesToLoadOnPackageLoaded.Reset()
1541 Вызывает PropagateHierarchyFromBPToInstances()
1543 Вызывает HandlePackageDoneSuper()
1545 Если (IsModularRig())
1548   Вызывает GetModularRigModel().ForEachModule([](const FRigModuleReference* Element) -> bool { (void)Element->ControlRigAssetReference.LoadSynchronous(/*bForceLoad=*/true); const_cast<FRigModuleReference*>(Element)->PatchModelsOnLoad(); return true; })
1555   Вызывает RecompileModularRig()
```

<a id="sym-43484"></a>

## IControlRigEditorAssetInterface::HandlePackageDone::__anond1a355940c02

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1549 · function

```
bool IControlRigEditorAssetInterface::HandlePackageDone::__anond1a355940c02(const FRigModuleReference* Element)
```

Лямбда AST · строки 1549–1553

```
1548 Захват лямбды — []
1550 Операция — (void)Element->ControlRigAssetReference.LoadSynchronous(/*bForceLoad=*/true)
1551 Вызывает const_cast<FRigModuleReference*>(Element)->PatchModelsOnLoad()
1552 Возвращает true
```

<a id="sym-43485"></a>

## IControlRigEditorAssetInterface::HandleConfigureRigVMController

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1559 · function

```
void IControlRigEditorAssetInterface::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

AST · строки 1559–1585

```
1561 Вызывает GetRigVMAssetInterface()->IRigVMEditorAssetInterface::HandleConfigureRigVMController(InClient, InControllerToConfigure)
1563 Объявляет — TWeakObjectPtr<UObject> WeakThis(GetObject());
1564 Вызывает InControllerToConfigure->ConfigureWorkflowOptionsDelegate.BindLambda([WeakThis](URigVMUserWorkflowOptions* Options) { if(UControlRigWorkflowOptions* ControlRigNodeWorkflowOptions = Cast<UControlRigWorkflowOptions>(Options)) { ControlRigNodeWorkflowOptions->Hierarchy = nullptr; ControlRigNodeWorkflowOptions->Selection.Reset(); if (UObject* StrongThis = WeakThis.Get()) { if (StrongThis->Implements<URigVMEditorAssetInterface>()) { FRigVMEditorAssetInterfacePtr Asset = StrongThis; if(UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged())) { ControlRigNodeWorkflowOptions->Hierarchy = ControlRig->GetHierarchy(); ControlRigNodeWorkflowOptions->Selection = ControlRig->GetHierarchy()->GetSelectedKeys(); } } } } })
```

<a id="sym-43486"></a>

## IControlRigEditorAssetInterface::HandleConfigureRigVMController::__anond1a355940d02

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1565 · function

```
IControlRigEditorAssetInterface::HandleConfigureRigVMController::__anond1a355940d02(URigVMUserWorkflowOptions* Options)
```

Лямбда AST · строки 1565–1584

```
1564 Захват лямбды — [WeakThis]
1566 Если (UControlRigWorkflowOptions* ControlRigNodeWorkflowOptions = Cast<UControlRigWorkflowOptions>(Options))
1568   Записывает в ControlRigNodeWorkflowOptions->Hierarchy значение nullptr
1569   Вызывает ControlRigNodeWorkflowOptions->Selection.Reset()
1571   Если (UObject* StrongThis = WeakThis.Get())
1573     Если (StrongThis->Implements<URigVMEditorAssetInterface>())
1575       Объявляет — FRigVMEditorAssetInterfacePtr Asset = StrongThis;
1576       Если (UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged()))
1578         Записывает в ControlRigNodeWorkflowOptions->Hierarchy значение ControlRig->GetHierarchy()
1579         Записывает в ControlRigNodeWorkflowOptions->Selection значение ControlRig->GetHierarchy()->GetSelectedKeys()
```

<a id="sym-43487"></a>

## IControlRigEditorAssetInterface::UpdateConnectionMapAfterRename

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1589 · function

```
void IControlRigEditorAssetInterface::UpdateConnectionMapAfterRename(const FString & InOldModuleName)
```

AST · строки 1589–1617

```
1591 Объявляет — const FString OldModuleName = InOldModuleName + FRigHierarchyModulePath::ModuleNameSuffix;
1592 Объявляет — const FString NewModuleName = GetRigModuleSettings().Identifier.Name + FRigHierarchyModulePath::ModuleNameSuffix;
1594 Объявляет — TMap<FRigElementKey, FRigElementKeyCollection> FixedConnectionMap;
1595 Перебор — for(const TPair<FRigElementKey, FRigElementKeyCollection>& Pair : GetArrayConnectionMap())
1597   Объявляет — auto FixUpConnectionMap = [OldModuleName, NewModuleName](const FRigElementKey& InKey) -> FRigElementKey { const FString NameString = InKey.Name.ToString(); if(NameString.StartsWith(OldModuleName, ESearchCase::CaseSensitive)) { return FRigElementKey(*(NewModuleName + NameString.Mid(OldModuleName.Len())), InKey.Type); } return InKey; };
1607   Объявляет — const FRigElementKey Key = FixUpConnectionMap(Pair.Key);
1608   Объявляет — FRigElementKeyCollection Values;
1609   Перебор — for(const FRigElementKey& OldValue : Pair.Value)
1611     Вызывает Values.Keys.Add(FixUpConnectionMap(OldValue))
1613   Записывает в FixedConnectionMap.FindOrAdd(Key) значение Values
1616 Вызывает Swap(GetArrayConnectionMap(), FixedConnectionMap)
```

<a id="sym-43488"></a>

## IControlRigEditorAssetInterface::UpdateConnectionMapAfterRename::__anond1a355940e02

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1598 · function

```
FRigElementKey IControlRigEditorAssetInterface::UpdateConnectionMapAfterRename::__anond1a355940e02(const FRigElementKey& InKey)
```

Лямбда AST · строки 1598–1605

```
1597 Захват лямбды — [OldModuleName, NewModuleName]
1599 Объявляет — const FString NameString = InKey.Name.ToString();
1600 Если (NameString.StartsWith(OldModuleName, ESearchCase::CaseSensitive))
1602   Возвращает FRigElementKey(*(NewModuleName + NameString.Mid(OldModuleName.Len())), InKey.Type)
1604 Возвращает InKey
```

<a id="sym-43489"></a>

## IControlRigEditorAssetInterface::GetRigVMEdGraphNodeClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1619 · function

```
UClass * IControlRigEditorAssetInterface::GetRigVMEdGraphNodeClass() const
```

Возвращает результат UControlRigGraphNode::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1619–1622

```
1621 Возвращает UControlRigGraphNode::StaticClass()
```

<a id="sym-43490"></a>

## IControlRigEditorAssetInterface::GetRigVMEdGraphSchemaClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1624 · function

```
UClass * IControlRigEditorAssetInterface::GetRigVMEdGraphSchemaClass() const
```

Возвращает результат UControlRigGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1624–1627

```
1626 Возвращает UControlRigGraphSchema::StaticClass()
```

<a id="sym-43491"></a>

## IControlRigEditorAssetInterface::GetRigVMEdGraphClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1629 · function

```
UClass * IControlRigEditorAssetInterface::GetRigVMEdGraphClass() const
```

Возвращает результат UControlRigGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1629–1632

```
1631 Возвращает UControlRigGraph::StaticClass()
```

<a id="sym-43492"></a>

## IControlRigEditorAssetInterface::GetRigVMEditorSettingsClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1634 · function

```
UClass * IControlRigEditorAssetInterface::GetRigVMEditorSettingsClass() const
```

Возвращает результат UControlRigEditorSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1634–1637

```
1636 Возвращает UControlRigEditorSettings::StaticClass()
```

<a id="sym-43493"></a>

## IControlRigEditorAssetInterface::GetPreloadDependencies

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1639 · function

```
void IControlRigEditorAssetInterface::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 1639–1645

```
1641 Перебор — for (FRigModuleReference& Module : GetModularRigModel().Modules)
1643   Вызывает OutDeps.Add(Module.ControlRigAssetReference.Get())
```

<a id="sym-43494"></a>

## IControlRigEditorAssetInterface::GetPanelPinFactoryName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1648 · function

```
const FLazyName & IControlRigEditorAssetInterface::GetPanelPinFactoryName() const
```

Границы Ctags · строки 1648–1651

```
1650 Возвращает ControlRigPanelNodeFactoryName
```

<a id="sym-43495"></a>

## IControlRigEditorAssetInterface::GetEditorModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1653 · function

```
IRigVMEditorModule * IControlRigEditorAssetInterface::GetEditorModule() const
```

AST · строки 1653–1656

```
1655 Возвращает &IControlRigEditorModule::Get()
```

<a id="sym-43496"></a>

## IControlRigEditorAssetInterface::GeneratePythonCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1659 · function

```
TArray<FString> IControlRigEditorAssetInterface::GeneratePythonCommands()
```

AST · строки 1659–1674

```
1661 Объявляет — TArray<FString> InternalCommands;
1664 Вызывает InternalCommands.Append(GetHierarchy()->GetController(true)->GeneratePythonCommands())
1666 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1667   Объявляет — const FString PreviewMeshPath = GetPreviewMesh()->GetPathName();
1668   Вызывает InternalCommands.Add(FString::Printf(TEXT("asset.set_preview_mesh(unreal.load_object(name='%s', outer=None))"), *PreviewMeshPath))
1672 Вызывает InternalCommands.Append(GetRigVMAssetInterface()->IRigVMEditorAssetInterface::GeneratePythonCommands())
1673 Возвращает InternalCommands
```

<a id="sym-43497"></a>

## IControlRigEditorAssetInterface::GetTypeActions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1676 · function

```
void IControlRigEditorAssetInterface::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST с фрагментами · строки 1676–1681

```
1678 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1680 Вызывает IControlRigEditorModule::Get().GetTypeActions(FRigVMEditorAssetInterfacePtr(const_cast<UObject*>(GetObject())), ActionRegistrar)
```

<a id="sym-43498"></a>

## IControlRigEditorAssetInterface::GetInstanceActions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1683 · function

```
void IControlRigEditorAssetInterface::GetInstanceActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST с фрагментами · строки 1683–1688

```
1685 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1687 Вызывает IControlRigEditorModule::Get().GetInstanceActions(FRigVMEditorAssetInterfacePtr(const_cast<UObject*>(GetObject())), ActionRegistrar)
```

<a id="sym-43499"></a>

## IControlRigEditorAssetInterface::PostTransacted

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1690 · function

```
void IControlRigEditorAssetInterface::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST с фрагментами · строки 1690–1744

```
1692 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1694 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
1696   Объявляет — TArray<FName> PropertiesChanged = TransactionEvent.GetChangedProperties();
1697   Объявляет — int32 TransactionIndex = GEditor->Trans->FindTransactionIndex(TransactionEvent.GetTransactionId());
1698   Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(TransactionIndex);
1699   Если (Transaction && Transaction->ContainsObject(GetHierarchy()))
1701     Если (Transaction->GetTitle().BuildSourceString() == TEXT("Transform Gizmo"))
1703       Вызывает PropagatePoseFromBPToInstances()
1704       Завершает вызов без значения
1707     Вызывает PropagateHierarchyFromBPToInstances()
1710     Перебор — for (UEdGraph* Graph : GetRigVMAssetInterface()->GetUberGraphs())
1712       Объявляет — UControlRigGraph* RigGraph = Cast<UControlRigGraph>(Graph);
1713       Если (RigGraph == nullptr)
1715         Переходит к следующей итерации — continue;
1717       Вызывает RigGraph->CacheNameLists(GetHierarchy(), &GetDrawContainer(), GetShapeLibraries())
1720     Вызывает GetRigVMAssetInterface()->RequestAutoVMRecompilation()
1721     Операция — (void) GetObject()->MarkPackageDirty()
1724   Если (PropertiesChanged.Contains(TEXT("ModularRigModel")))
1726     Если (IsModularRig())
1728       Вызывает GetModularRigModel().UpdateCachedChildren()
1729       Вызывает GetModularRigModel().Connections.UpdateFromConnectionList()
1730       Вызывает RecompileModularRig()
1734   Если (PropertiesChanged.Contains(TEXT("DrawContainer")))
1736     Вызывает PropagateDrawInstructionsFromBPToInstances()
1739   Если (PropertiesChanged.Contains(TEXT("ArrayConnectionMap")))
1741     Вызывает PropagateHierarchyFromBPToInstances()
```

<a id="sym-43500"></a>

## IControlRigEditorAssetInterface::PostDuplicate

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1746 · function

```
void IControlRigEditorAssetInterface::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 1746–1770

```
1748 Если (URigHierarchyController* Controller = GetHierarchy()->GetController(true))
1750   Вызывает Controller->OnModified().RemoveAll(this)
1751   Вызывает Controller->OnModified().AddRaw(this, &IControlRigEditorAssetInterface::HandleHierarchyModified)
1754 Если (UModularRigController* ModularController = GetModularRigModel().GetController())
1756   Вызывает ModularController->OnModified().RemoveAll(this)
1757   Вызывает ModularController->OnModified().AddRaw(this, &IControlRigEditorAssetInterface::HandleRigModulesModified)
1761 Если (IsControlRigModule())
1763   Объявляет — const FString OldNameSpace = GetRigModuleSettings().Identifier.Name;
1764   Записывает в GetRigModuleSettings().Identifier.Name значение URigHierarchy::GetSanitizedName(FRigName(GetObject()->GetName())).ToString()
1765   Вызывает UpdateConnectionMapAfterRename(OldNameSpace)
1768 Вызывает GetModularRigModel().UpdateCachedChildren()
1769 Вызывает GetModularRigModel().Connections.UpdateFromConnectionList()
```

<a id="sym-43501"></a>

## IControlRigEditorAssetInterface::PostRename

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1772 · function

```
void IControlRigEditorAssetInterface::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 1772–1786

```
1775 Если (IsControlRigModule())
1777   Объявляет — const FString OldNameSpace = GetRigModuleSettings().Identifier.Name;
1780   Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = GetRuntimeAssetInterface())
1782     Записывает в GetRigModuleSettings().Identifier.Name значение URigHierarchy::GetSanitizedName(FRigName(RuntimeAsset.GetObject()->GetName())).ToString()
1784   Вызывает UpdateConnectionMapAfterRename(OldNameSpace)
```

<a id="sym-43502"></a>

## IControlRigEditorAssetInterface::GetCurrentlyOpenRigAssets

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1788 · function

```
TArray<FControlRigAssetInterfacePtr> IControlRigEditorAssetInterface::GetCurrentlyOpenRigAssets()
```

AST · строки 1788–1791

```
1790 Возвращает sCurrentlyOpenedRigBlueprints
```

<a id="sym-43503"></a>

## IControlRigEditorAssetInterface::GetControlShapeByName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1795 · function

```
const FControlRigShapeDefinition * IControlRigEditorAssetInterface::GetControlShapeByName(const FName & InName) const
```

AST · строки 1795–1803

```
1797 Объявляет — TMap<FString, FString> LibraryNameMap;
1798 Если (const UControlRig* ControlRig = Cast<UControlRig>(GetObjectBeingDebugged()))
1800   Записывает в LibraryNameMap значение ControlRig->ShapeLibraryNameMap
1802 Возвращает UControlRigShapeLibrary::GetShapeByName(InName, GetShapeLibraries(), LibraryNameMap)
```

<a id="sym-43504"></a>

## IControlRigEditorAssetInterface::AddTransientControl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1805 · function

```
FName IControlRigEditorAssetInterface::AddTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget)
```

AST · строки 1805–1832

```
1807 Объявляет — TUniquePtr<FControlValueScope> ValueScope;
1808 Если (!UControlRigEditorSettings::Get()->bResetControlsOnPinValueInteraction)
1810   Записывает в ValueScope значение MakeUnique<FControlValueScope>(GetObject())
1814 Вызывает ClearTransientControls()
1816 Объявляет — FName ReturnName = NAME_None;
1817 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(false, true);
1818 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1820   Объявляет — UControlRig* InstancedControlRig = Cast<UControlRig>(ArchetypeInstance);
1821   Если (InstancedControlRig)
1823     Объявляет — FName ControlName = InstancedControlRig->AddTransientControl(InNode, InTarget);
1824     Если (ReturnName.IsEqual(NAME_None))
1826       Записывает в ReturnName значение ControlName
1831 Возвращает ReturnName
```

<a id="sym-43505"></a>

## IControlRigEditorAssetInterface::RemoveTransientControl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1834 · function

```
FName IControlRigEditorAssetInterface::RemoveTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget)
```

AST · строки 1834–1858

```
1836 Объявляет — TUniquePtr<FControlValueScope> ValueScope;
1837 Если (!UControlRigEditorSettings::Get()->bResetControlsOnPinValueInteraction)
1839   Записывает в ValueScope значение MakeUnique<FControlValueScope>(GetObject())
1842 Объявляет — FName RemovedName = NAME_None;
1843 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(false, true);
1844 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1846   Объявляет — UControlRig* InstancedControlRig = Cast<UControlRig>(ArchetypeInstance);
1847   Если (InstancedControlRig)
1849     Объявляет — FName Name = InstancedControlRig->RemoveTransientControl(InNode, InTarget);
1850     Если (RemovedName.IsEqual(NAME_None))
1852       Записывает в RemovedName значение Name
1857 Возвращает RemovedName
```

<a id="sym-43506"></a>

## IControlRigEditorAssetInterface::AddTransientControl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1860 · function

```
FName IControlRigEditorAssetInterface::AddTransientControl(const FRigElementKey & InElement)
```

AST · строки 1860–1912

```
1862 Объявляет — TUniquePtr<FControlValueScope> ValueScope;
1863 Если (!UControlRigEditorSettings::Get()->bResetControlsOnPinValueInteraction)
1865   Записывает в ValueScope значение MakeUnique<FControlValueScope>(GetObject())
1867 Объявляет — FName ReturnName = NAME_None;
1868 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(false, true);
1872 Объявляет — TMap<UObject*, FTransform> SavedElementLocalTransforms;
1873 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1875   Объявляет — UControlRig* InstancedControlRig = Cast<UControlRig>(ArchetypeInstance);
1876   Если (InstancedControlRig)
1878     Если (InstancedControlRig->DynamicHierarchy)
1880       Записывает в SavedElementLocalTransforms.FindOrAdd(InstancedControlRig) значение InstancedControlRig->DynamicHierarchy->GetLocalTransform(InElement)
1886 Вызывает ClearTransientControls()
1888 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1890   Объявляет — UControlRig* InstancedControlRig = Cast<UControlRig>(ArchetypeInstance);
1891   Если (InstancedControlRig)
1894     Если (const FTransform* SavedTransform = SavedElementLocalTransforms.Find(InstancedControlRig))
1896       Если (InstancedControlRig->DynamicHierarchy)
1898         Вызывает InstancedControlRig->DynamicHierarchy->SetLocalTransform(InElement, *SavedTransform)
1902     Объявляет — FName ControlName = InstancedControlRig->AddTransientControl(InElement);
1903     Если (ReturnName.IsEqual(NAME_None))
1905       Записывает в ReturnName значение ControlName
1910 Возвращает ReturnName
```

<a id="sym-43507"></a>

## IControlRigEditorAssetInterface::RemoveTransientControl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1914 · function

```
FName IControlRigEditorAssetInterface::RemoveTransientControl(const FRigElementKey & InElement)
```

AST · строки 1914–1938

```
1916 Объявляет — TUniquePtr<FControlValueScope> ValueScope;
1917 Если (!UControlRigEditorSettings::Get()->bResetControlsOnPinValueInteraction)
1919   Записывает в ValueScope значение MakeUnique<FControlValueScope>(GetObject())
1922 Объявляет — FName RemovedName = NAME_None;
1923 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(false, true);
1924 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1926   Объявляет — UControlRig* InstancedControlRig = Cast<UControlRig>(ArchetypeInstance);
1927   Если (InstancedControlRig)
1929     Объявляет — FName Name = InstancedControlRig->RemoveTransientControl(InElement);
1930     Если (RemovedName.IsEqual(NAME_None))
1932       Записывает в RemovedName значение Name
1937 Возвращает RemovedName
```

<a id="sym-43508"></a>

## IControlRigEditorAssetInterface::ClearTransientControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1940 · function

```
void IControlRigEditorAssetInterface::ClearTransientControls()
```

AST · строки 1940–1985

```
1942 Объявляет — bool bHasAnyTransientControls = false;
1945 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(false, true);
1946 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1948   Объявляет — UControlRig* InstancedControlRig = Cast<UControlRig>(ArchetypeInstance);
1949   Если (InstancedControlRig)
1951     Если (URigHierarchy* InstanceHierarchy = InstancedControlRig->GetHierarchy())
1953       Если (!InstanceHierarchy->GetTransientControls().IsEmpty())
1955         Записывает в bHasAnyTransientControls значение true
1956         Выходит из ближайшего цикла или switch — break;
1963 Если (!bHasAnyTransientControls)
1965   Завершает вызов без значения
1968 Объявляет — TUniquePtr<FControlValueScope> ValueScope;
1969 Если (!UControlRigEditorSettings::Get()->bResetControlsOnPinValueInteraction)
1971   Записывает в ValueScope значение MakeUnique<FControlValueScope>(GetObject())
1975 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(false, true);
1976 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1978   Объявляет — UControlRig* InstancedControlRig = Cast<UControlRig>(ArchetypeInstance);
1979   Если (InstancedControlRig)
1981     Вызывает InstancedControlRig->ClearTransientControls()
```

<a id="sym-43509"></a>

## IControlRigEditorAssetInterface::GetModularRigController

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1987 · function

```
UModularRigController * IControlRigEditorAssetInterface::GetModularRigController()
```

AST · строки 1987–1995

```
1989 Если (!GetControlRigAssetReference().IsModularRig())
1991   Возвращает nullptr
1994 Возвращает GetModularRigModel().GetController()
```

<a id="sym-43510"></a>

## IControlRigEditorAssetInterface::RecompileModularRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 1997 · function

```
void IControlRigEditorAssetInterface::RecompileModularRig()
```

AST · строки 1997–2019

```
1999 Вызывает RefreshModuleConnectors()
2000 Вызывает OnModularRigPreCompiled().Broadcast(GetRigVMAssetInterface())
2002 Объявляет — FControlRigAssetStrongReference RigSource = GetControlRigAssetReference();
2003 Если (RigSource.IsModularRig())
2005   Вызывает PropagateModuleHierarchyFromBPToInstances()
2006   Вызывает RequestConstructionOnAllModules()
2009 Вызывает UpdateModularDependencyDelegates()
2011 Ветка препроцессора — #if WITH_EDITOR
2012   Если (GetObjectBeingDebugged() == nullptr)
2014     Вызывает GetRigVMAssetInterface()->SetObjectBeingDebugged(CreateControlRig())
2018 Вызывает OnModularRigCompiled().Broadcast(GetRigVMAssetInterface())
```

<a id="sym-43511"></a>

## IControlRigEditorAssetInterface::SetupDefaultObjectDuringCompilation

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2023 · function

```
void IControlRigEditorAssetInterface::SetupDefaultObjectDuringCompilation(URigVMHost * InCDO)
```

AST · строки 2023–2027

```
2025 Вызывает GetRigVMAssetInterface()->IRigVMEditorAssetInterface::SetupDefaultObjectDuringCompilation(InCDO)
2026 Вызывает CastChecked<UControlRig>(InCDO)->GetHierarchy()->CopyHierarchy(GetHierarchy())
```

<a id="sym-43512"></a>

## IControlRigEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2029 · function

```
void IControlRigEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility()
```

AST · строки 2029–2047

```
2031 Перебор — for(URigVMGraph* Model : *GetRigVMClient())
2033   Перебор — for (URigVMNode* Node : Model->GetNodes())
2035     Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
2037       Объявляет — UScriptStruct* Struct = UnitNode->GetScriptStruct();
2038       Если (Struct == FRigUnit_SetBoneTransform::StaticStruct())
2040         Объявляет — URigVMPin* TransformPin = UnitNode->FindPin(TEXT("Transform"));
2041         Объявляет — URigVMPin* ResultPin = UnitNode->FindPin(TEXT("Result"));
2042         Вызывает GetRigVMAssetInterface()->GetOrCreateController()->AddPinRedirector(false, true, TransformPin->GetPinPath(), ResultPin->GetPinPath())
```

<a id="sym-43513"></a>

## IControlRigEditorAssetInterface::PathDomainSpecificContentOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2049 · function

```
void IControlRigEditorAssetInterface::PathDomainSpecificContentOnLoad()
```

AST · строки 2049–2053

```
2051 Вызывает PatchRigElementKeyCacheOnLoad()
2052 Вызывает PatchPropagateToChildren()
```

<a id="sym-43514"></a>

## IControlRigEditorAssetInterface::PatchRigElementKeyCacheOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2055 · function

```
void IControlRigEditorAssetInterface::PatchRigElementKeyCacheOnLoad()
```

AST · строки 2055–2093

```
2057 Если (GetObject()->GetLinkerCustomVersion(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::RigElementKeyCache)
2059   Перебор — for (URigVMGraph* Graph : GetRigVMAssetInterface()->GetAllModels())
2061     Объявляет — URigVMController* Controller = GetRigVMAssetInterface()->GetOrCreateController(Graph);
2062     Объявляет — TGuardValue<bool> DisablePinDefaultValueValidation(Controller->bValidatePinDefaults, false);
2063     Объявляет — FRigVMControllerNotifGuard NotifGuard(Controller, true);
2064     Перебор — for (URigVMNode* Node : Graph->GetNodes())
2066       Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
2068         Объявляет — UScriptStruct* ScriptStruct = UnitNode->GetScriptStruct();
2069         Объявляет — FString FunctionName = FString::Printf(TEXT("%s::%s"), *ScriptStruct->GetStructCPPName(), *UnitNode->GetMethodName().ToString());
2070         Объявляет — const FRigVMFunction* Function = FRigVMRegistry::Get().FindFunction(*FunctionName);
2071         Вызывает check(Function)
2072         Цикл — for (TFieldIterator<FProperty> It(Function->Struct); It; ++It)
2074           Если (It->GetCPPType() == TEXT("FCachedRigElement"))
2076             Если (URigVMPin* Pin = Node->FindPin(It->GetName()))
2078               Объявляет — int32 BoneIndex = FCString::Atoi(*Pin->GetDefaultValue());
2079               Объявляет — FRigElementKey Key = GetHierarchy()->GetKey(BoneIndex);
2080               Объявляет — FCachedRigElement DefaultValueElement(Key, GetHierarchy());
2081               Объявляет — FString Result;
2082               Вызывает TBaseStructure<FCachedRigElement>::Get()->ExportText(Result, &DefaultValueElement, nullptr, nullptr, PPF_None, nullptr)
2083               Объявляет — FRigVMDefaultValueTypeGuard _(Controller, ERigVMPinDefaultValueType::Override);
2084               Вызывает Controller->SetPinDefaultValue(Pin->GetPinPath(), Result, true, false, false)
2085               Вызывает GetRigVMAssetInterface()->MarkDirtyDuringLoad()
```

<a id="sym-43515"></a>

## IControlRigEditorAssetInterface::PatchPropagateToChildren

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2096 · function

```
void IControlRigEditorAssetInterface::PatchPropagateToChildren()
```

AST · строки 2096–2173

```
2099 Если (GetObject()->GetLinkerCustomVersion(FControlRigObjectVersion::GUID) >= FControlRigObjectVersion::RenameGizmoToShape)
2101   Завершает вызов без значения
2104 Объявляет — auto IsNullOrControl = [](const URigVMPin* InPin) { const bool bHasItem = InPin->GetCPPTypeObject() == FRigElementKey::StaticStruct() && InPin->GetName() == "Item"; if (!bHasItem) { return false; } if (const URigVMPin* TypePin = InPin->FindSubPin(TEXT("Type"))) { const FString& TypeValue = TypePin->GetDefaultValue(); return TypeValue == TEXT("Null") || TypeValue == TEXT("Space") || TypeValue == TEXT("Control"); } return false; };
2121 Объявляет — auto IsPropagateChildren = [](const URigVMPin* InPin) { return InPin->GetCPPType() == TEXT("bool") && InPin->GetName() == TEXT("bPropagateToChildren"); };
2126 Объявляет — auto FindPropagatePin = [IsNullOrControl, IsPropagateChildren](const URigVMNode* InNode)-> URigVMPin* { URigVMPin* PropagatePin = nullptr; URigVMPin* ItemPin = nullptr; for (URigVMPin* Pin: InNode->GetPins()) { // look for Item pin if (!ItemPin && IsNullOrControl(Pin)) { ItemPin = Pin; } // look for bPropagateToChildren pin if (!PropagatePin && IsPropagateChildren(Pin)) { PropagatePin = Pin; } // return propagation pin if both found if (ItemPin && PropagatePin) { return PropagatePin; } } return nullptr; };
2153 Перебор — for (URigVMGraph* Graph : GetRigVMAssetInterface()->GetAllModels())
2155   Объявляет — TArray< const URigVMPin* > PinsToUpdate;
2156   Перебор — for (const URigVMNode* Node : Graph->GetNodes())
2158     Если (const URigVMPin* PropagatePin = FindPropagatePin(Node))
2160       Вызывает PinsToUpdate.Add(PropagatePin)
2164   Если (URigVMController* Controller = GetRigVMAssetInterface()->GetOrCreateController(Graph))
2166     Объявляет — FRigVMControllerNotifGuard NotifGuard(Controller, true);
2167     Перебор — for (const URigVMPin* Pin: PinsToUpdate)
2169       Вызывает Controller->SetPinDefaultValue(Pin->GetPinPath(), TEXT("True"), false, false, false)
```

<a id="sym-43516"></a>

## IControlRigEditorAssetInterface::PatchPropagateToChildren::__anond1a355940f02

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2105 · function

```
IControlRigEditorAssetInterface::PatchPropagateToChildren::__anond1a355940f02(const URigVMPin* InPin)
```

Лямбда AST · строки 2105–2119

```
2104 Захват лямбды — []
2106 Объявляет — const bool bHasItem = InPin->GetCPPTypeObject() == FRigElementKey::StaticStruct() && InPin->GetName() == "Item";
2107 Если (!bHasItem)
2109   Возвращает false
2112 Если (const URigVMPin* TypePin = InPin->FindSubPin(TEXT("Type")))
2114   Объявляет — const FString& TypeValue = TypePin->GetDefaultValue();
2115   Возвращает TypeValue == TEXT("Null") || TypeValue == TEXT("Space") || TypeValue == TEXT("Control")
2118 Возвращает false
```

<a id="sym-43517"></a>

## IControlRigEditorAssetInterface::PatchPropagateToChildren::__anond1a355941002

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2122 · function

```
IControlRigEditorAssetInterface::PatchPropagateToChildren::__anond1a355941002(const URigVMPin* InPin)
```

Лямбда AST · строки 2122–2124

```
2121 Захват лямбды — []
2123 Возвращает InPin->GetCPPType() == TEXT("bool") && InPin->GetName() == TEXT("bPropagateToChildren")
```

<a id="sym-43518"></a>

## IControlRigEditorAssetInterface::PatchPropagateToChildren::__anond1a355941102

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2127 · function

```
URigVMPin * IControlRigEditorAssetInterface::PatchPropagateToChildren::__anond1a355941102(const URigVMNode* InNode)
```

Лямбда AST · строки 2127–2151

```
2126 Захват лямбды — [IsNullOrControl, IsPropagateChildren]
2128 Объявляет — URigVMPin* PropagatePin = nullptr;
2129 Объявляет — URigVMPin* ItemPin = nullptr;
2130 Перебор — for (URigVMPin* Pin: InNode->GetPins())
2133   Если (!ItemPin && IsNullOrControl(Pin))
2135     Записывает в ItemPin значение Pin
2139   Если (!PropagatePin && IsPropagateChildren(Pin))
2141     Записывает в PropagatePin значение Pin
2145   Если (ItemPin && PropagatePin)
2147     Возвращает PropagatePin
2150 Возвращает nullptr
```

<a id="sym-43519"></a>

## IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2175 · function

```
void IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad()
```

AST · строки 2175–2319

```
2177 Ветка препроцессора — #if WITH_EDITOR
2179   Объявляет — const int32 LinkerVersion = GetObject()->GetLinkerCustomVersion(FControlRigObjectVersion::GUID);
2180   Если (LinkerVersion < FControlRigObjectVersion::SwitchedToRigVM)
2184     Объявляет — TGuardValue<FRigVMReportDelegate> SuspendReportDelegate(GetRigVMAssetInterface()->GetVMCompileSettings().ASTSettings.ReportDelegate, FRigVMReportDelegate::CreateLambda([](EMessageSeverity::Type, UObject*, const FString&) { // do nothing }) );
2190     Вызывает GetRigVMAssetInterface()->InitializeModelIfRequired()
2193   Вызывает GetRigVMAssetInterface()->AddedMemberVariableMap.Reset()
2195   Цикл — for (int32 VariableIndex = 0; VariableIndex < GetRigVMAssetInterface()->GetAssetVariables().Num(); VariableIndex++)
2197     Вызывает GetRigVMAssetInterface()->AddedMemberVariableMap.Add(GetRigVMAssetInterface()->GetAssetVariables()[VariableIndex].Name, VariableIndex)
2200   Если (GetRigVMClient()->Num() == 0)
2202     Завершает вызов без значения
2206   Если (GetObject()->GetLinkerCustomVersion(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::BlueprintVariableSupport)
2209     Объявляет — TSharedPtr<FRigVMNameValidator> NameValidator = MakeShareable(new FRigVMNameValidator(GetRigVMAssetInterface(), nullptr));
2211     Объявляет — auto CreateVariable = [this, NameValidator](const URigVMVariableNode* InVariableNode) { if (!InVariableNode) { return; } static const FString VariableString = TEXT("Variable"); if (URigVMPin* VariablePin = InVariableNode->FindPin(VariableString)) { if (VariablePin->GetDirection() != ERigVMPinDirection::Visible) { return; } } const FRigVMGraphVariableDescription Description = InVariableNode->GetVariableDescription(); if (GetRigVMAssetInterface()->AddedMemberVariableMap.Contains(Description.Name)) { return; } const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromRigVMVariableDescription(Description); if (!PinType.PinCategory.IsValid()) { return; } const FName VarName = FindHostMemberVariableUniqueName(NameValidator, Description.Name.ToString()); const FName ResultName = GetRigVMAssetInterface()->AddAssetVariableFromPinType(VarName, PinType, false, false, FString()); if (ResultName != NAME_None) { TArray<FRigVMGraphVariableDescription> Variables = GetRigVMAssetInterface()->GetAssetVariables(); for (int32 VariableIndex = 0; VariableIndex < Variables.Num(); VariableIndex++) { if (Variables[VariableIndex].Name == ResultName) { GetRigVMAssetInterface()->AddedMemberVariableMap.Add(Description.Name, VariableIndex); GetRigVMAssetInterface()->MarkDirtyDuringLoad(); break; } } } };
2256     Объявляет — auto CreateParameter = [this, NameValidator](const URigVMParameterNode* InParameterNode) { if (!InParameterNode) { return; } static const FString ParameterString = TEXT("Parameter"); if (const URigVMPin* ParameterPin = InParameterNode->FindPin(ParameterString)) { if (ParameterPin->GetDirection() != ERigVMPinDirection::Visible) { return; } } const FRigVMGraphParameterDescription Description = InParameterNode->GetParameterDescription(); if (GetRigVMAssetInterface()->AddedMemberVariableMap.Contains(Description.Name)) { return; } const FName VarName = FindHostMemberVariableUniqueName(NameValidator, Description.Name.ToString()); FRigVMExternalVariable ExternalVariable = Description.ToExternalVariable(); ExternalVariable.SetName(VarName); ExternalVariable.SetIsPublic(true); // parameters get this set by default const FName ResultName = GetRigVMAssetInterface()->AddHostMemberVariableFromExternal(ExternalVariable, FString()); if (!ResultName.IsNone()) { TArray<FRigVMGraphVariableDescription> Variables = GetRigVMAssetInterface()->GetAssetVariables(); for (int32 VariableIndex = 0; VariableIndex < Variables.Num(); VariableIndex++) { if (Variables[VariableIndex].Name == ResultName) { GetRigVMAssetInterface()->AddedMemberVariableMap.Add(Description.Name, VariableIndex); GetRigVMAssetInterface()->MarkDirtyDuringLoad(); break; } } } };
2298     Перебор — for (const URigVMGraph* Model : *GetRigVMClient())
2300       Объявляет — const TArray<URigVMNode*>& Nodes = Model->GetNodes();
2301       Перебор — for (const URigVMNode* Node : Nodes)
2303         Если (const URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(Node))
2305           Вызывает CreateVariable(VariableNode)
2310         Иначе
2310           Если (const URigVMParameterNode* ParameterNode = Cast<URigVMParameterNode>(Node))
2312             Вызывает CreateParameter(ParameterNode)
```

<a id="sym-43520"></a>

## IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad::__anond1a355941202

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2186 · function

```
IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad::__anond1a355941202(EMessageSeverity::Type, UObject*, const FString&)
```

Лямбда AST · строки 2186–2188

```
2185 Захват лямбды — []
2186 Пустое тело функции.
```

<a id="sym-43521"></a>

## IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad::__anond1a355941302

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2212 · function

```
IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad::__anond1a355941302(const URigVMVariableNode* InVariableNode)
```

Лямбда AST · строки 2212–2254

```
2211 Захват лямбды — [this, NameValidator]
2213 Если (!InVariableNode)
2215   Завершает вызов без значения
2218 Объявляет — static const FString VariableString = TEXT("Variable");
2219 Если (URigVMPin* VariablePin = InVariableNode->FindPin(VariableString))
2221   Если (VariablePin->GetDirection() != ERigVMPinDirection::Visible)
2223     Завершает вызов без значения
2227 Объявляет — const FRigVMGraphVariableDescription Description = InVariableNode->GetVariableDescription();
2228 Если (GetRigVMAssetInterface()->AddedMemberVariableMap.Contains(Description.Name))
2230   Завершает вызов без значения
2233 Объявляет — const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromRigVMVariableDescription(Description);
2234 Если (!PinType.PinCategory.IsValid())
2236   Завершает вызов без значения
2239 Объявляет — const FName VarName = FindHostMemberVariableUniqueName(NameValidator, Description.Name.ToString());
2240 Объявляет — const FName ResultName = GetRigVMAssetInterface()->AddAssetVariableFromPinType(VarName, PinType, false, false, FString());
2241 Если (ResultName != NAME_None)
2243   Объявляет — TArray<FRigVMGraphVariableDescription> Variables = GetRigVMAssetInterface()->GetAssetVariables();
2244   Цикл — for (int32 VariableIndex = 0; VariableIndex < Variables.Num(); VariableIndex++)
2246     Если (Variables[VariableIndex].Name == ResultName)
2248       Вызывает GetRigVMAssetInterface()->AddedMemberVariableMap.Add(Description.Name, VariableIndex)
2249       Вызывает GetRigVMAssetInterface()->MarkDirtyDuringLoad()
2250       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-43522"></a>

## IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad::__anond1a355941402

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2257 · function

```
IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad::__anond1a355941402(const URigVMParameterNode* InParameterNode)
```

Лямбда AST · строки 2257–2296

```
2256 Захват лямбды — [this, NameValidator]
2258 Если (!InParameterNode)
2260   Завершает вызов без значения
2263 Объявляет — static const FString ParameterString = TEXT("Parameter");
2264 Если (const URigVMPin* ParameterPin = InParameterNode->FindPin(ParameterString))
2266   Если (ParameterPin->GetDirection() != ERigVMPinDirection::Visible)
2268     Завершает вызов без значения
2272 Объявляет — const FRigVMGraphParameterDescription Description = InParameterNode->GetParameterDescription();
2273 Если (GetRigVMAssetInterface()->AddedMemberVariableMap.Contains(Description.Name))
2275   Завершает вызов без значения
2278 Объявляет — const FName VarName = FindHostMemberVariableUniqueName(NameValidator, Description.Name.ToString());
2279 Объявляет — FRigVMExternalVariable ExternalVariable = Description.ToExternalVariable();
2280 Вызывает ExternalVariable.SetName(VarName)
2281 Вызывает ExternalVariable.SetIsPublic(true)
2282 Объявляет — const FName ResultName = GetRigVMAssetInterface()->AddHostMemberVariableFromExternal(ExternalVariable, FString());
2283 Если (!ResultName.IsNone())
2285   Объявляет — TArray<FRigVMGraphVariableDescription> Variables = GetRigVMAssetInterface()->GetAssetVariables();
2286   Цикл — for (int32 VariableIndex = 0; VariableIndex < Variables.Num(); VariableIndex++)
2288     Если (Variables[VariableIndex].Name == ResultName)
2290       Вызывает GetRigVMAssetInterface()->AddedMemberVariableMap.Add(Description.Name, VariableIndex)
2291       Вызывает GetRigVMAssetInterface()->MarkDirtyDuringLoad()
2292       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-43523"></a>

## IControlRigEditorAssetInterface::PatchVariableNodesOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2321 · function

```
void IControlRigEditorAssetInterface::PatchVariableNodesOnLoad()
```

AST · строки 2321–2394

```
2323 Ветка препроцессора — #if WITH_EDITOR
2326   Если (GetObject()->GetLinkerCustomVersion(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::BlueprintVariableSupport)
2328     Объявляет — TGuardValue<bool> GuardNotifsSelf(GetRigVMAssetInterface()->bSuspendModelNotificationsForSelf, true);
2330     Вызывает check(GetRigVMClient()->GetDefaultModel())
2332     Объявляет — auto PatchVariableNode = [this](const URigVMVariableNode* InVariableNode) { if (!InVariableNode) { return; } const FRigVMGraphVariableDescription Description = InVariableNode->GetVariableDescription(); if (!GetRigVMAssetInterface()->AddedMemberVariableMap.Contains(Description.Name)) { return; } const int32 VariableIndex = GetRigVMAssetInterface()->AddedMemberVariableMap.FindChecked(Description.Name); const FName VarName = GetRigVMAssetInterface()->GetAssetVariables()[VariableIndex].Name; GetRigVMAssetInterface()->GetOrCreateController()->RefreshVariableNode( InVariableNode->GetFName(), VarName, Description.CPPType, Description.CPPTypeObject, false); GetRigVMAssetInterface()->MarkDirtyDuringLoad(); };
2354     Объявляет — auto PatchParameterNode = [this](const URigVMParameterNode* InParameterNode) { if (!InParameterNode) { return; } const FRigVMGraphParameterDescription Description = InParameterNode->GetParameterDescription(); if (!GetRigVMAssetInterface()->AddedMemberVariableMap.Contains(Description.Name)) { return; } const int32 VariableIndex = GetRigVMAssetInterface()->AddedMemberVariableMap.FindChecked(Description.Name); const FName VarName = GetRigVMAssetInterface()->GetAssetVariables()[VariableIndex].Name; GetRigVMAssetInterface()->GetOrCreateController()->ReplaceParameterNodeWithVariable( InParameterNode->GetFName(), VarName, Description.CPPType, Description.CPPTypeObject, false); GetRigVMAssetInterface()->MarkDirtyDuringLoad(); };
2376     Перебор — for(const URigVMGraph* Model : *GetRigVMClient())
2378       Объявляет — TArray<URigVMNode*> Nodes = Model->GetNodes();
2379       Перебор — for (URigVMNode* Node : Nodes)
2381         Если (const URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(Node))
2383           Вызывает PatchVariableNode(VariableNode)
2385         Иначе
2385           Если (const URigVMParameterNode* ParameterNode = Cast<URigVMParameterNode>(Node))
2387             Вызывает PatchParameterNode(ParameterNode)
```

<a id="sym-43524"></a>

## IControlRigEditorAssetInterface::PatchVariableNodesOnLoad::__anond1a355941502

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2333 · function

```
IControlRigEditorAssetInterface::PatchVariableNodesOnLoad::__anond1a355941502(const URigVMVariableNode* InVariableNode)
```

Лямбда AST · строки 2333–2352

```
2332 Захват лямбды — [this]
2334 Если (!InVariableNode)
2336   Завершает вызов без значения
2339 Объявляет — const FRigVMGraphVariableDescription Description = InVariableNode->GetVariableDescription();
2340 Если (!GetRigVMAssetInterface()->AddedMemberVariableMap.Contains(Description.Name))
2342   Завершает вызов без значения
2345 Объявляет — const int32 VariableIndex = GetRigVMAssetInterface()->AddedMemberVariableMap.FindChecked(Description.Name);
2346 Объявляет — const FName VarName = GetRigVMAssetInterface()->GetAssetVariables()[VariableIndex].Name;
2348 Вызывает GetRigVMAssetInterface()->GetOrCreateController()->RefreshVariableNode( InVariableNode->GetFName(), VarName, Description.CPPType, Description.CPPTypeObject, false)
2351 Вызывает GetRigVMAssetInterface()->MarkDirtyDuringLoad()
```

<a id="sym-43525"></a>

## IControlRigEditorAssetInterface::PatchVariableNodesOnLoad::__anond1a355941602

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2355 · function

```
IControlRigEditorAssetInterface::PatchVariableNodesOnLoad::__anond1a355941602(const URigVMParameterNode* InParameterNode)
```

Лямбда AST · строки 2355–2374

```
2354 Захват лямбды — [this]
2356 Если (!InParameterNode)
2358   Завершает вызов без значения
2361 Объявляет — const FRigVMGraphParameterDescription Description = InParameterNode->GetParameterDescription();
2362 Если (!GetRigVMAssetInterface()->AddedMemberVariableMap.Contains(Description.Name))
2364   Завершает вызов без значения
2367 Объявляет — const int32 VariableIndex = GetRigVMAssetInterface()->AddedMemberVariableMap.FindChecked(Description.Name);
2368 Объявляет — const FName VarName = GetRigVMAssetInterface()->GetAssetVariables()[VariableIndex].Name;
2370 Вызывает GetRigVMAssetInterface()->GetOrCreateController()->ReplaceParameterNodeWithVariable( InParameterNode->GetFName(), VarName, Description.CPPType, Description.CPPTypeObject, false)
2373 Вызывает GetRigVMAssetInterface()->MarkDirtyDuringLoad()
```

<a id="sym-43526"></a>

## IControlRigEditorAssetInterface::UpdateElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2396 · function

```
void IControlRigEditorAssetInterface::UpdateElementKeyRedirector(UControlRig * InControlRig) const
```

AST · строки 2396–2416

```
2398 Если (InControlRig)
2400   Записывает в InControlRig->HierarchySettings значение GetHierarchySettings()
2401   Записывает в InControlRig->RigModuleSettings значение GetRigModuleSettings()
2402   Если (URigHierarchy* RigHierarchy = InControlRig->GetHierarchy())
2404     Объявляет — const FRigHierarchyNameSpaceWarningBracket SuspendNameSpaceWarnings(RigHierarchy);
2405     Записывает в InControlRig->ElementKeyRedirector значение FRigElementKeyRedirector(GetArrayConnectionMap(), RigHierarchy)
2408 Иначе
2408   Если (URigHierarchy* RigHierarchy = GetHierarchy())
2410     Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
2412       Объявляет — const FRigHierarchyNameSpaceWarningBracket SuspendNameSpaceWarnings(RigHierarchy);
2413       Записывает в RuntimeAsset->GetElementKeyRedirector() значение FRigElementKeyRedirector(GetArrayConnectionMap(), RigHierarchy)
```

<a id="sym-43527"></a>

## IControlRigEditorAssetInterface::PropagatePoseFromInstanceToBP

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2418 · function

```
void IControlRigEditorAssetInterface::PropagatePoseFromInstanceToBP(UControlRig * InControlRig) const
```

AST · строки 2418–2425

```
2420 Вызывает check(InControlRig)
2424 Вызывает GetHierarchy()->CopyPose(InControlRig->GetHierarchy(), false, true, false, true)
```

<a id="sym-43528"></a>

## IControlRigEditorAssetInterface::PropagatePoseFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2427 · function

```
void IControlRigEditorAssetInterface::PropagatePoseFromBPToInstances() const
```

AST · строки 2427–2441

```
2429 Объявляет — TArray<UObject*> Instances = GetRigVMAssetInterface()->GetArchetypeInstances(true, true);
2430 Перебор — for (UObject* ArchetypeInstance : Instances)
2432   Если (UControlRig* InstanceRig = Cast<UControlRig>(ArchetypeInstance))
2434     Вызывает InstanceRig->PostInitInstanceIfRequired()
2435     Если (!InstanceRig->IsRigModuleInstance())
2437       Вызывает InstanceRig->GetHierarchy()->CopyPose(GetHierarchy(), true, true, true)
```

<a id="sym-43529"></a>

## IControlRigEditorAssetInterface::PropagateHierarchyFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2443 · function

```
void IControlRigEditorAssetInterface::PropagateHierarchyFromBPToInstances() const
```

AST · строки 2443–2471

```
2445 Вызывает UpdateElementKeyRedirector(nullptr)
2446 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(true, true);
2447 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
2449   Если (UControlRig* InstanceRig = Cast<UControlRig>(ArchetypeInstance))
2451     Если (InstanceRig->IsRigModuleInstance())
2453       Если (UModularRig* ModularRig = Cast<UModularRig>(InstanceRig->GetOuter()))
2455         Вызывает ModularRig->RequestInit()
2458     Иначе
2460       Если (InstanceRig->HasAnyFlags(RF_ClassDefaultObject))
2462         Вызывает InstanceRig->PostInitInstanceIfRequired()
2463         Вызывает InstanceRig->GetHierarchy()->CopyHierarchy(GetHierarchy())
2464         Записывает в InstanceRig->HierarchySettings значение GetHierarchySettings()
2465         Вызывает UpdateElementKeyRedirector(InstanceRig)
2467       Вызывает InstanceRig->Initialize(true)
```

<a id="sym-43530"></a>

## IControlRigEditorAssetInterface::PropagateDrawInstructionsFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2473 · function

```
void IControlRigEditorAssetInterface::PropagateDrawInstructionsFromBPToInstances() const
```

AST · строки 2473–2495

```
2475 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(true, true);
2476 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
2478   Если (UControlRig* InstanceRig = Cast<UControlRig>(ArchetypeInstance))
2480     Записывает в InstanceRig->DrawContainer значение GetDrawContainer()
2486 Перебор — for (UEdGraph* Graph : GetRigVMAssetInterface()->GetUberGraphs())
2488   Объявляет — UControlRigGraph* RigGraph = Cast<UControlRigGraph>(Graph);
2489   Если (RigGraph == nullptr)
2491     Переходит к следующей итерации — continue;
2493   Вызывает RigGraph->CacheNameLists(GetHierarchy(), &GetDrawContainer(), GetShapeLibraries())
```

<a id="sym-43531"></a>

## IControlRigEditorAssetInterface::PropagatePropertyFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2497 · function

```
void IControlRigEditorAssetInterface::PropagatePropertyFromBPToInstances(FRigElementKey InRigElement,const FProperty * InProperty) const
```

AST · строки 2497–2517

```
2499 Объявляет — int32 ElementIndex = GetHierarchy()->GetIndex(InRigElement);
2500 Вызывает ensure(ElementIndex != INDEX_NONE)
2501 Вызывает check(InProperty)
2503 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(false, true);
2504 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
2506   Объявляет — const int32 PropertyOffset = InProperty->GetOffset_ReplaceWith_ContainerPtrToValuePtr();
2507   Объявляет — const int32 PropertySize = InProperty->GetSize();
2509   Объявляет — uint8* Source = ((uint8*)GetHierarchy()->Get(ElementIndex)) + PropertyOffset;
2510   Если (UControlRig* InstanceRig = Cast<UControlRig>(ArchetypeInstance))
2512     Вызывает InstanceRig->PostInitInstanceIfRequired()
2513     Объявляет — uint8* Dest = ((uint8*)InstanceRig->GetHierarchy()->Get(ElementIndex)) + PropertyOffset;
2514     Вызывает FMemory::Memcpy(Dest, Source, PropertySize)
```

<a id="sym-43532"></a>

## IControlRigEditorAssetInterface::PropagatePropertyFromInstanceToBP

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2519 · function

```
void IControlRigEditorAssetInterface::PropagatePropertyFromInstanceToBP(FRigElementKey InRigElement,const FProperty * InProperty,UControlRig * InInstance) const
```

AST · строки 2519–2530

```
2521 Объявляет — const int32 ElementIndex = GetHierarchy()->GetIndex(InRigElement);
2522 Вызывает ensure(ElementIndex != INDEX_NONE)
2523 Вызывает check(InProperty)
2525 Объявляет — const int32 PropertyOffset = InProperty->GetOffset_ReplaceWith_ContainerPtrToValuePtr();
2526 Объявляет — const int32 PropertySize = InProperty->GetSize();
2527 Объявляет — uint8* Source = ((uint8*)InInstance->GetHierarchy()->Get(ElementIndex)) + PropertyOffset;
2528 Объявляет — uint8* Dest = ((uint8*)GetHierarchy()->Get(ElementIndex)) + PropertyOffset;
2529 Вызывает FMemory::Memcpy(Dest, Source, PropertySize)
```

<a id="sym-43533"></a>

## IControlRigEditorAssetInterface::PropagateModuleHierarchyFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2532 · function

```
void IControlRigEditorAssetInterface::PropagateModuleHierarchyFromBPToInstances() const
```

AST · строки 2532–2562

```
2534 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(true, true);
2535 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
2537   Если (UModularRig* ModularInstance = Cast<UModularRig>(ArchetypeInstance))
2539     Если (ModularInstance->HasAnyFlags(RF_ClassDefaultObject))
2544       Вызывает ModularInstance->ResetModules()
2551       Записывает в ModularInstance->ModularRigModel значение GetModularRigModel()
2552       Вызывает ModularInstance->ModularRigModel.SetOuterModelHost(ModularInstance)
2553       Записывает в ModularInstance->ModularRigSettings значение GetModularRigSettings()
2556   Иначе
2556     Если (UControlRig* ControlRigInstance = Cast<UControlRig>(ArchetypeInstance))
2559       Вызывает ControlRigInstance->Initialize(true)
```

<a id="sym-43534"></a>

## IControlRigEditorAssetInterface::UpdateModularDependencyDelegates

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2564 · function

```
void IControlRigEditorAssetInterface::UpdateModularDependencyDelegates()
```

AST · строки 2564–2588

```
2566 Объявляет — TArray<FControlRigAssetInterfacePtr> VisitList;
2567 Вызывает GetModularRigModel().ForEachModule([&VisitList, this](const FRigModuleReference* Element) -> bool { if(FControlRigAssetInterfacePtr ModuleBlueprint = Element->ControlRigAssetReference.LoadStrongReference().GetEditorAsset()) { if(!VisitList.Contains(ModuleBlueprint)) { ModuleBlueprint->GetRigVMAssetInterface()->OnVMCompiled().RemoveAll(GetObject()); ModuleBlueprint->OnModularRigCompiled().RemoveAll(GetObject()); ModuleBlueprint->GetRigVMAssetInterface()->OnVMCompiled().AddWeakLambda(GetObject(), [this](UObject* InModuleBlueprint, URigVM* InVM, FRigVMExtendedExecuteContext& InExecuteContext) { OnModularDependencyVMCompiled(InModuleBlueprint, InVM, InExecuteContext); }); ModuleBlueprint->OnModularRigCompiled().AddWeakLambda(GetObject(), [this](FRigVMEditorAssetInterfacePtr InModuleBlueprint) { OnModularDependencyChanged(InModuleBlueprint); }); VisitList.Add(ModuleBlueprint); } } return true; })
```

<a id="sym-43535"></a>

## IControlRigEditorAssetInterface::UpdateModularDependencyDelegates::__anond1a355941702

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2568 · function

```
bool IControlRigEditorAssetInterface::UpdateModularDependencyDelegates::__anond1a355941702(const FRigModuleReference* Element)
```

Лямбда AST · строки 2568–2587

```
2567 Захват лямбды — [&VisitList, this]
2569 Если (FControlRigAssetInterfacePtr ModuleBlueprint = Element->ControlRigAssetReference.LoadStrongReference().GetEditorAsset())
2571   Если (!VisitList.Contains(ModuleBlueprint))
2573     Вызывает ModuleBlueprint->GetRigVMAssetInterface()->OnVMCompiled().RemoveAll(GetObject())
2574     Вызывает ModuleBlueprint->OnModularRigCompiled().RemoveAll(GetObject())
2575     Вызывает ModuleBlueprint->GetRigVMAssetInterface()->OnVMCompiled().AddWeakLambda(GetObject(), [this](UObject* InModuleBlueprint, URigVM* InVM, FRigVMExtendedExecuteContext& InExecuteContext) { OnModularDependencyVMCompiled(InModuleBlueprint, InVM, InExecuteContext); })
2579     Вызывает ModuleBlueprint->OnModularRigCompiled().AddWeakLambda(GetObject(), [this](FRigVMEditorAssetInterfacePtr InModuleBlueprint) { OnModularDependencyChanged(InModuleBlueprint); })
2583     Вызывает VisitList.Add(ModuleBlueprint)
2586 Возвращает true
```

<a id="sym-43536"></a>

## IControlRigEditorAssetInterface::UpdateModularDependencyDelegates::__anond1a355941702::__anond1a355941802

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2576 · function

```
IControlRigEditorAssetInterface::UpdateModularDependencyDelegates::__anond1a355941702::__anond1a355941802(UObject* InModuleBlueprint, URigVM* InVM, FRigVMExtendedExecuteContext& InExecuteContext)
```

Лямбда AST · строки 2576–2578

```
2575 Захват лямбды — [this]
2577 Вызывает OnModularDependencyVMCompiled(InModuleBlueprint, InVM, InExecuteContext)
```

<a id="sym-43537"></a>

## IControlRigEditorAssetInterface::UpdateModularDependencyDelegates::__anond1a355941702::__anond1a355941902

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2580 · function

```
IControlRigEditorAssetInterface::UpdateModularDependencyDelegates::__anond1a355941702::__anond1a355941902(FRigVMEditorAssetInterfacePtr InModuleBlueprint)
```

Лямбда AST · строки 2580–2582

```
2579 Захват лямбды — [this]
2581 Вызывает OnModularDependencyChanged(InModuleBlueprint)
```

<a id="sym-43538"></a>

## IControlRigEditorAssetInterface::OnModularDependencyVMCompiled

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2590 · function

```
void IControlRigEditorAssetInterface::OnModularDependencyVMCompiled(UObject * InModuleBlueprint,URigVM * InVM,FRigVMExtendedExecuteContext & InExecuteContext)
```

AST · строки 2590–2596

```
2592 Если (FRigVMAssetInterfacePtr EditorAsset = InModuleBlueprint)
2594   Вызывает OnModularDependencyChanged(EditorAsset)
```

<a id="sym-43539"></a>

## IControlRigEditorAssetInterface::OnModularDependencyChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2598 · function

```
void IControlRigEditorAssetInterface::OnModularDependencyChanged(FRigVMEditorAssetInterfacePtr InModuleBlueprint)
```

AST · строки 2598–2603

```
2600 Вызывает RefreshModuleVariables()
2601 Вызывает RefreshModuleConnectors()
2602 Вызывает RecompileModularRig()
```

<a id="sym-43540"></a>

## IControlRigEditorAssetInterface::RequestConstructionOnAllModules

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2605 · function

```
void IControlRigEditorAssetInterface::RequestConstructionOnAllModules()
```

AST · строки 2605–2621

```
2608 Вызывает check(IsModularRig())
2610 Объявляет — TArray<UObject*> ArchetypeInstances = GetRigVMAssetInterface()->GetArchetypeInstances(false, true);
2613 Перебор — for (UObject* Instance : ArchetypeInstances)
2615   Если (UModularRig* InstanceRig = Cast<UModularRig>(Instance))
2617     Вызывает InstanceRig->RequestConstruction()
```

<a id="sym-43541"></a>

## IControlRigEditorAssetInterface::RefreshModuleVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2623 · function

```
void IControlRigEditorAssetInterface::RefreshModuleVariables()
```

AST · строки 2623–2634

```
2625 Если (!IsModularRig())
2627   Завершает вызов без значения
2630 Если (UModularRigController* Controller = GetModularRigController())
2632   Вызывает Controller->RefreshModuleVariables(false)
```

<a id="sym-43542"></a>

## IControlRigEditorAssetInterface::RefreshModuleConnectors

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2636 · function

```
void IControlRigEditorAssetInterface::RefreshModuleConnectors()
```

AST · строки 2636–2654

```
2638 Если (!IsModularRig())
2640   Завершает вызов без значения
2643 Если (UModularRigController* Controller = GetModularRigController())
2645   Объявляет — TGuardValue<bool> NotificationsGuard(Controller->bSuspendNotifications, true);
2646   Вызывает GetModularRigModel().ForEachModule([this](const FRigModuleReference* Element) -> bool { RefreshModuleConnectors(Element, false); return true; })
2653 Вызывает PropagateHierarchyFromBPToInstances()
```

<a id="sym-43543"></a>

## IControlRigEditorAssetInterface::RefreshModuleConnectors::__anond1a355941a02

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2647 · function

```
bool IControlRigEditorAssetInterface::RefreshModuleConnectors::__anond1a355941a02(const FRigModuleReference* Element)
```

Лямбда AST · строки 2647–2650

```
2646 Захват лямбды — [this]
2648 Вызывает RefreshModuleConnectors(Element, false)
2649 Возвращает true
```

<a id="sym-43544"></a>

## IControlRigEditorAssetInterface::RefreshModuleConnectors

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2656 · function

```
void IControlRigEditorAssetInterface::RefreshModuleConnectors(const FRigModuleReference * InModule,bool bPropagateHierarchy)
```

AST · строки 2656–2752

```
2658 Если (!IsModularRig())
2660   Завершает вызов без значения
2664 Если (!InModule->ControlRigAssetReference.IsValid())
2666   Завершает вызов без значения
2669 Объявляет — const bool bRemoveAllConnectors = !GetModularRigModel().FindModule(InModule->Name);
2671 Если (URigHierarchyController* Controller = GetHierarchyController())
2673   Объявляет — FControlRigAssetStrongReference RigSource = GetControlRigAssetReference();
2674   Если (RigSource.IsValid())
2676     Объявляет — const TArray<FRigElementKey> AllConnectors = GetHierarchy()->GetKeysOfType<FRigConnectorElement>();
2677     Объявляет — TArray<FRigElementKey> ExistingConnectors = AllConnectors.FilterByPredicate([InModule, this](const FRigElementKey& ConnectorKey) -> bool { const FRigElementKey PatchedKey = ConnectorKey.ConvertToModuleNameFormat(&GetModularRigModel().PreviousModulePaths); const FRigHierarchyModulePath ConnectorModulePath(PatchedKey.Name); return ConnectorModulePath.HasModuleName(InModule->Name); });
2686     Объявляет — FRigVMExtendedExecuteContext& Context = RigSource.GetRigVMExtendedExecuteContext();
2687     Объявляет — FControlRigExecuteContext& PublicContext = Context.GetPublicDataSafe<FControlRigExecuteContext>();
2688     Объявляет — const TArray<FRigModuleConnector>& ExpectedConnectors = InModule->ControlRigAssetReference.LoadStrongReference().GetRigModuleSettings().ExposedConnectors;
2691     Перебор — for(FRigElementKey& ConnectorKey : ExistingConnectors)
2693       Объявляет — const FRigElementKey PatchedKey = ConnectorKey.ConvertToModuleNameFormat(&GetModularRigModel().PreviousModulePaths);
2694       Если (ConnectorKey != PatchedKey)
2696         Записывает в ConnectorKey значение Controller->RenameElement(ConnectorKey, PatchedKey.Name)
2701     Перебор — for(const FRigElementKey& ConnectorKey : ExistingConnectors)
2703       Объявляет — const FRigHierarchyModulePath ConnectorModulePath(ConnectorKey.Name);
2704       Объявляет — const bool bConnectorExpected = ExpectedConnectors.ContainsByPredicate( [&ConnectorModulePath](const FRigModuleConnector& ExpectedConnector) -> bool { return ConnectorModulePath.HasElementName(ExpectedConnector.Name); } );
2711       Если (bRemoveAllConnectors || !bConnectorExpected)
2713         Вызывает GetHierarchy()->Modify()
2714         Операция — (void)Controller->RemoveElement(ConnectorKey)
2715         Вызывает GetArrayConnectionMap().Remove(ConnectorKey)
2720     Если (!bRemoveAllConnectors)
2722       Перебор — for (const FRigModuleConnector& Connector : ExpectedConnectors)
2724         Объявляет — const FName ConnectorName = *Connector.Name;
2725         Объявляет — const FRigHierarchyModulePath ConnectorModulePath(InModule->Name.ToString(), Connector.Name);
2726         Объявляет — const FRigElementKey CombinedConnectorKey(ConnectorModulePath.GetPathFName(), ERigElementType::Connector);
2727         Если (!GetHierarchy()->Contains(CombinedConnectorKey))
2729           Объявляет — const FString ModulePrefix = InModule->GetElementPrefix();
2730           Объявляет — const FString ParentModulePrefix = InModule->GetParentModule() ? InModule->GetParentModule()->GetElementPrefix() : ModulePrefix;
2731           Объявляет — const FString RootModulePrefix = InModule->GetRootModule() ? InModule->GetRootModule()->GetElementPrefix() : ModulePrefix;
2732           Объявляет — FRigHierarchyExecuteContextBracket HierarchyContextGuard(GetHierarchy(), &Context);
2733           Объявляет — FControlRigExecuteContextRigModuleGuard RigModuleGuard(PublicContext, ModulePrefix, ParentModulePrefix, RootModulePrefix);
2734           Вызывает GetHierarchy()->Modify()
2735           Операция — (void)Controller->AddConnector(ConnectorName, Connector.Settings)
2737         Иначе
2740           Объявляет — FRigConnectorElement* ExistingConnector = GetHierarchy()->FindChecked<FRigConnectorElement>(CombinedConnectorKey);
2741           Записывает в ExistingConnector->Settings значение Connector.Settings
2746     Если (bPropagateHierarchy)
2748       Вызывает PropagateHierarchyFromBPToInstances()
```

<a id="sym-43545"></a>

## IControlRigEditorAssetInterface::RefreshModuleConnectors::__anond1a355941b02

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2678 · function

```
bool IControlRigEditorAssetInterface::RefreshModuleConnectors::__anond1a355941b02(const FRigElementKey& ConnectorKey)
```

Лямбда AST · строки 2678–2682

```
2677 Захват лямбды — [InModule, this]
2679 Объявляет — const FRigElementKey PatchedKey = ConnectorKey.ConvertToModuleNameFormat(&GetModularRigModel().PreviousModulePaths);
2680 Объявляет — const FRigHierarchyModulePath ConnectorModulePath(PatchedKey.Name);
2681 Возвращает ConnectorModulePath.HasModuleName(InModule->Name)
```

<a id="sym-43546"></a>

## IControlRigEditorAssetInterface::RefreshModuleConnectors::__anond1a355941c02

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2706 · function

```
bool IControlRigEditorAssetInterface::RefreshModuleConnectors::__anond1a355941c02(const FRigModuleConnector& ExpectedConnector)
```

Лямбда AST · строки 2706–2708

```
2705 Захват лямбды — [&ConnectorModulePath]
2707 Возвращает ConnectorModulePath.HasElementName(ExpectedConnector.Name)
```

<a id="sym-43547"></a>

## IControlRigEditorAssetInterface::HandleHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2754 · function

```
void IControlRigEditorAssetInterface::HandleHierarchyModified(ERigHierarchyNotification InNotification,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 2754–2876

```
2756 Ветка препроцессора — #if WITH_EDITOR
2758   Если (GetRigVMAssetInterface()->bSuspendAllNotifications)
2760     Завершает вызов без значения
2763   Объявляет — const FRigBaseElement* InElement = InSubject.Element;
2764   Объявляет — const FRigBaseComponent* InComponent = InSubject.Component;
2766   Выбор ветви — switch(InNotification)
2768     Ветка ERigHierarchyNotification::ElementRemoved
2770       Вызывает Modify()
2771       Вызывает GetInfluences().OnKeyRemoved(InElement->GetKey())
2772       Вызывает PropagateHierarchyFromBPToInstances()
2773       Выходит из ближайшего цикла или switch — break;
2775     Ветка ERigHierarchyNotification::ElementRenamed
2777       Вызывает Modify()
2778       Если (InElement)
2780         Объявляет — const FName PreviousName = InHierarchy->GetPreviousHierarchyName(InElement->GetKey());
2781         Объявляет — const FRigElementKey OldKey(PreviousName, InElement->GetType());
2782         Вызывает HandleHierarchyElementKeyChanged(OldKey, InElement->GetKey())
2784       Выходит из ближайшего цикла или switch — break;
2786     Ветка ERigHierarchyNotification::ElementAdded
2787     Ветка ERigHierarchyNotification::ParentChanged
2788     Ветка ERigHierarchyNotification::ElementReordered
2789     Ветка ERigHierarchyNotification::HierarchyReset
2790     Ветка ERigHierarchyNotification::ComponentAdded
2791     Ветка ERigHierarchyNotification::ComponentRemoved
2792     Ветка ERigHierarchyNotification::ComponentContentChanged
2794       Вызывает Modify()
2795       Вызывает PropagateHierarchyFromBPToInstances()
2796       Выходит из ближайшего цикла или switch — break;
2798     Ветка ERigHierarchyNotification::ComponentRenamed
2800       Вызывает Modify()
2801       Если (InComponent)
2803         Объявляет — const FName PreviousName = InHierarchy->GetPreviousHierarchyName(InComponent->GetKey());
2804         Объявляет — const FRigComponentKey OldKey(InComponent->GetElementKey(), PreviousName);
2805         Вызывает HandleHierarchyComponentKeyChanged(OldKey, InComponent->GetKey())
2807       Выходит из ближайшего цикла или switch — break;
2809     Ветка ERigHierarchyNotification::ComponentReparented
2811       Вызывает Modify()
2812       Если (InComponent)
2814         Объявляет — const FRigHierarchyKey PreviousParent = InHierarchy->GetPreviousHierarchyParent(InComponent->GetKey());
2815         Если (PreviousParent.IsElement())
2817           Объявляет — const FRigComponentKey OldKey(PreviousParent.GetElement(), InComponent->GetFName());
2818           Вызывает HandleHierarchyComponentKeyChanged(OldKey, InComponent->GetKey())
2821       Выходит из ближайшего цикла или switch — break;
2823     Ветка ERigHierarchyNotification::ElementSelected
2825       Объявляет — bool bClearTransientControls = true;
2826       Если (const FRigControlElement* ControlElement = Cast<FRigControlElement>(InElement))
2828         Если (ControlElement->Settings.bIsTransientControl)
2830           Записывает в bClearTransientControls значение false
2834       Если (bClearTransientControls)
2836         Если (UControlRig* RigBeingDebugged = Cast<UControlRig>(GetObjectBeingDebugged()))
2838           Объявляет — const FName TransientControlName = UControlRig::GetNameForTransientControl(InElement->GetKey());
2839           Объявляет — const FRigElementKey TransientControlKey(TransientControlName, ERigElementType::Control);
2840           Если (const FRigControlElement* ControlElement = RigBeingDebugged->GetHierarchy()->Find<FRigControlElement>(TransientControlKey))
2842             Если (ControlElement->Settings.bIsTransientControl)
2844               Записывает в bClearTransientControls значение false
2850       Если (bClearTransientControls)
2852         Вызывает ClearTransientControls()
2854       Выходит из ближайшего цикла или switch — break;
2856     Ветка ERigHierarchyNotification::ElementDeselected
2858       Если (const FRigControlElement* ControlElement = Cast<FRigControlElement>(InElement))
2860         Если (ControlElement->Settings.bIsTransientControl)
2862           Вызывает ClearTransientControls()
2865       Выходит из ближайшего цикла или switch — break;
2867     Ветка default
2869       Выходит из ближайшего цикла или switch — break;
2873   Вызывает HierarchyModifiedEvent.Broadcast(InNotification, InHierarchy, InElement)
```

<a id="sym-43548"></a>

## IControlRigEditorAssetInterface::HandleHierarchyElementKeyChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2878 · function

```
void IControlRigEditorAssetInterface::HandleHierarchyElementKeyChanged(const FRigElementKey & InOldKey,const FRigElementKey & InNewKey)
```

AST · строки 2878–2966

```
2880 Если (InOldKey == InNewKey)
2882   Завершает вызов без значения
2885 Объявляет — static UEnum* RigElementTypeEnum = StaticEnum<ERigElementType>();
2886 Вызывает check(RigElementTypeEnum)
2888 Объявляет — const FString OldNameStr = InOldKey.Name.ToString();
2889 Объявляет — const FString NewNameStr = InNewKey.Name.ToString();
2890 Объявляет — const ERigElementType ElementType = InNewKey.Type;
2893 Объявляет — TArray<UEdGraph*> EdGraphs;
2894 Вызывает GetRigVMAssetInterface()->GetAllEdGraphs(EdGraphs)
2895 Перебор — for (UEdGraph* Graph : EdGraphs)
2897   Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(Graph);
2898   Если (RigGraph == nullptr)
2900     Переходит к следующей итерации — continue;
2903   Объявляет — URigVMController* Controller = RigGraph->GetController();
2904   Если (Controller == nullptr)
2906     Переходит к следующей итерации — continue;
2910   Объявляет — FRigVMBlueprintCompileScope CompileScope(GetObject());
2911   Перебор — for (UEdGraphNode* Node : RigGraph->Nodes)
2913     Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(Node))
2915       Если (URigVMNode* ModelNode = RigNode->GetModelNode())
2917         Объявляет — TArray<URigVMPin*> ModelPins = ModelNode->GetAllPinsRecursively();
2918         Перебор — for (URigVMPin * ModelPin : ModelPins)
2920           Если (ModelPin->GetCPPType() == RigVMTypeUtils::FNameType)
2922             Если ((ModelPin->GetCustomWidgetName() == TEXT("BoneName") && ElementType == ERigElementType::Bone) || (ModelPin->GetCustomWidgetName() == TEXT("ControlName") && ElementType == ERigElementType::Control) || (ModelPin->GetCustomWidgetName() == TEXT("SpaceName") && ElementType == ERigElementType::Null) || (ModelPin->GetCustomWidgetName() == TEXT("CurveName") && ElementType == ERigElementType::Curve) || (ModelPin->GetCustomWidgetName() == TEXT("ConnectorName") && ElementType == ERigElementType::Connector))
2928               Если (ModelPin->GetDefaultValue() == OldNameStr)
2930                 Вызывает Controller->SetPinDefaultValue(ModelPin->GetPinPath(), NewNameStr, false)
2934           Иначе
2934             Если (ModelPin->GetCPPTypeObject() == FRigElementKey::StaticStruct())
2936               Объявляет — const FString OldDefaultValueString = ModelPin->GetDefaultValue();
2937               Объявляет — FRigElementKey OldDefaultKey;
2938               Вызывает FRigElementKey::StaticStruct()->ImportText(*OldDefaultValueString, &OldDefaultKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true)
2940               Если (OldDefaultKey == InOldKey)
2942                 Объявляет — FString NewDefaultKeyString;
2943                 Вызывает FRigElementKey::StaticStruct()->ExportText(NewDefaultKeyString, &InNewKey, nullptr, nullptr, PPF_ExternalEditor, nullptr)
2944                 Вызывает Controller->SetPinDefaultValue(ModelPin->GetPinPath(), NewDefaultKeyString, false)
2955 Вызывает GetInfluences().OnKeyRenamed(InOldKey, InNewKey)
2956 Если (IsControlRigModule() && InNewKey.Type == ERigElementType::Connector)
2958   Если (FRigElementKeyCollection* Targets = GetArrayConnectionMap().Find(InOldKey))
2960     Вызывает GetArrayConnectionMap().FindOrAdd(InNewKey, *Targets)
2961     Вызывает GetArrayConnectionMap().Remove(InOldKey)
2965 Вызывает PropagateHierarchyFromBPToInstances()
```

<a id="sym-43549"></a>

## IControlRigEditorAssetInterface::HandleHierarchyComponentKeyChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 2968 · function

```
void IControlRigEditorAssetInterface::HandleHierarchyComponentKeyChanged(const FRigComponentKey & InOldKey,const FRigComponentKey & InNewKey)
```

AST · строки 2968–3024

```
2970 Если (InOldKey == InNewKey)
2972   Завершает вызов без значения
2976 Объявляет — TArray<UEdGraph*> EdGraphs;
2977 Вызывает GetRigVMAssetInterface()->GetAllEdGraphs(EdGraphs)
2978 Перебор — for (UEdGraph* Graph : EdGraphs)
2980   Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(Graph);
2981   Если (RigGraph == nullptr)
2983     Переходит к следующей итерации — continue;
2986   Объявляет — URigVMController* Controller = RigGraph->GetController();
2987   Если (Controller == nullptr)
2989     Переходит к следующей итерации — continue;
2993   Объявляет — FRigVMBlueprintCompileScope CompileScope(GetObject());
2994   Перебор — for (UEdGraphNode* Node : RigGraph->Nodes)
2996     Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(Node))
2998       Если (URigVMNode* ModelNode = RigNode->GetModelNode())
3000         Объявляет — TArray<URigVMPin*> ModelPins = ModelNode->GetAllPinsRecursively();
3001         Перебор — for (URigVMPin * ModelPin : ModelPins)
3003           Если (ModelPin->GetCPPTypeObject() == FRigComponentKey::StaticStruct())
3005             Объявляет — const FString OldDefaultValueString = ModelPin->GetDefaultValue();
3006             Объявляет — FRigComponentKey OldDefaultKey;
3007             Вызывает FRigComponentKey::StaticStruct()->ImportText(*OldDefaultValueString, &OldDefaultKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigComponentKey::StaticStruct()->GetName(), true)
3009             Если (OldDefaultKey == InOldKey)
3011               Объявляет — FString NewDefaultKeyString;
3012               Вызывает FRigComponentKey::StaticStruct()->ExportText(NewDefaultKeyString, &InNewKey, nullptr, nullptr, PPF_ExternalEditor, nullptr)
3013               Вызывает Controller->SetPinDefaultValue(ModelPin->GetPinPath(), NewDefaultKeyString, false)
3023 Вызывает PropagateHierarchyFromBPToInstances()
```

<a id="sym-43550"></a>

## IControlRigEditorAssetInterface::HandleRigModulesModified

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3026 · function

```
void IControlRigEditorAssetInterface::HandleRigModulesModified(EModularRigNotification InNotification,const FRigModuleReference * InModule)
```

AST · строки 3026–3212

```
3028 Объявляет — bool bRecompile = true;
3029 Выбор ветви — switch (InNotification)
3031   Ветка EModularRigNotification::ModuleAdded
3033     Если (InModule)
3035       Вызывает RefreshModuleConnectors(InModule)
3036       Вызывает UpdateModularDependencyDelegates()
3038     Выходит из ближайшего цикла или switch — break;
3040   Ветка EModularRigNotification::ModuleRenamed
3041   Ветка EModularRigNotification::ModuleReparented
3042   Ветка EModularRigNotification::ModuleReordered
3044     Если (InModule)
3046       Если (URigHierarchyController* Controller = GetHierarchyController())
3048         Объявляет — FControlRigAssetStrongReference RigSource = GetControlRigAssetReference();
3049         Если (RigSource.IsValid())
3051           Вызывает GetHierarchy()->Modify()
3053           Операция — struct ConnectionInfo { FString NewPath; FRigElementKeyCollection TargetConnections; FRigConnectorSettings Settings; }
3059           Объявляет — const FName OldModuleName = InModule->PreviousName;
3060           Объявляет — const FName NewModuleName = InModule->Name;
3062           Объявляет — TArray<FRigElementKey> Connectors = Controller->GetHierarchy()->GetKeysOfType<FRigConnectorElement>();
3063           Объявляет — TMap<FRigElementKey, ConnectionInfo> RenamedConnectors;
3064           Перебор — for (const FRigElementKey& Connector : Connectors)
3066             Объявляет — const FRigHierarchyModulePath ConnectorModulePath(Connector.Name);
3067             Если (ConnectorModulePath.HasModuleName(OldModuleName))
3069               Объявляет — ConnectionInfo& Info = RenamedConnectors.FindOrAdd(Connector);
3070               Записывает в Info.NewPath значение ConnectorModulePath.ReplaceModuleName(NewModuleName)
3071               Записывает в Info.Settings значение CastChecked<FRigConnectorElement>(Controller->GetHierarchy()->FindChecked(Connector))->Settings
3072               Если (FRigElementKeyCollection* TargetKeys = GetArrayConnectionMap().Find(Connector))
3074                 Записывает в Info.TargetConnections значение *TargetKeys
3080           Перебор — for (TPair<FRigElementKey, ConnectionInfo>& Pair : RenamedConnectors)
3082             Вызывает Controller->RemoveElement(Pair.Key)
3087           Объявляет — FRigVMExtendedExecuteContext& Context = RigSource.GetRigVMExtendedExecuteContext();
3088           Объявляет — FRigHierarchyExecuteContextBracket HierarchyContextGuard(Controller->GetHierarchy(), &Context);
3089           Объявляет — FControlRigExecuteContext& PublicContext = Context.GetPublicDataSafe<FControlRigExecuteContext>();
3090           Перебор — for (TPair<FRigElementKey, ConnectionInfo>& Pair : RenamedConnectors)
3092             Объявляет — const FName ConnectorName = FRigHierarchyModulePath(Pair.Value.NewPath).GetElementFName();
3093             Объявляет — const FString ModulePrefix = InModule->GetElementPrefix();
3094             Объявляет — const FString ParentModulePrefix = InModule->GetParentModule() ? InModule->GetParentModule()->GetElementPrefix() : ModulePrefix;
3095             Объявляет — const FString RootModulePrefix = InModule->GetRootModule() ? InModule->GetRootModule()->GetElementPrefix() : ModulePrefix;
3097             Объявляет — FControlRigExecuteContextRigModuleGuard RigModuleGuard(PublicContext, ModulePrefix, ParentModulePrefix, RootModulePrefix);
3098             Объявляет — const TGuardValue<bool> DisableErrors(Controller->bReportWarningsAndErrors, false);
3099             Вызывает Controller->AddConnector(ConnectorName, Pair.Value.Settings)
3104           Объявляет — TMap<FRigElementKey, FRigElementKeyCollection> PreviousArrayConnectionMap;
3105           Вызывает Swap(PreviousArrayConnectionMap, GetArrayConnectionMap())
3106           Вызывает GetArrayConnectionMap().Reset()
3107           Перебор — for(TPair<FRigElementKey, FRigElementKeyCollection>& Connection : PreviousArrayConnectionMap)
3109             Объявляет — FRigElementKey ConnectorKey = Connection.Key;
3110             Объявляет — FRigElementKeyCollection& TargetKeys = Connection.Value;
3112             Объявляет — FRigHierarchyModulePath ConnectorPath(ConnectorKey.Name);
3113             Если (ConnectorPath.ReplaceModuleNameInline(OldModuleName, NewModuleName))
3115               Записывает в ConnectorKey.Name значение ConnectorPath.GetPathFName()
3118             Перебор — for(FRigElementKey& TargetKey : TargetKeys.Keys)
3120               Объявляет — FRigHierarchyModulePath TargetPath(TargetKey.Name);
3121               Если (TargetPath.ReplaceModuleNameInline(OldModuleName, NewModuleName))
3123                 Записывает в TargetKey.Name значение TargetPath.GetPathFName()
3126             Вызывает GetArrayConnectionMap().Add(ConnectorKey, TargetKeys)
3130           Перебор — for(TPair<FRigHierarchyModulePath,FName>& ModulePathToName : GetModularRigModel().PreviousModulePaths)
3132             Если (ModulePathToName.Value == OldModuleName)
3134               Вызывает Modify()
3135               Записывает в ModulePathToName.Value значение NewModuleName
3139           Вызывает UpdateConnectionMapFromModel()
3140           Вызывает PropagateHierarchyFromBPToInstances()
3144     Выходит из ближайшего цикла или switch — break;
3146   Ветка EModularRigNotification::ModuleRemoved
3148     Если (InModule)
3150       Вызывает RefreshModuleConnectors(InModule)
3151       Вызывает UpdateConnectionMapFromModel()
3152       Вызывает UpdateModularDependencyDelegates()
3154     Выходит из ближайшего цикла или switch — break;
3156   Ветка EModularRigNotification::ConnectionChanged
3158     Вызывает GetHierarchy()->Modify()
3160     Вызывает UpdateConnectionMapFromModel()
3161     Вызывает HierarchyModifiedEvent.Broadcast(ERigHierarchyNotification::HierarchyReset, GetHierarchy(), {})
3162     Выходит из ближайшего цикла или switch — break;
3164   Ветка EModularRigNotification::ModuleClassChanged
3166     Если (InModule)
3168       Вызывает RefreshModuleConnectors(InModule)
3169       Вызывает UpdateConnectionMapFromModel()
3171     Выходит из ближайшего цикла или switch — break;
3173   Ветка EModularRigNotification::ModuleShortNameChanged
3175     Записывает в bRecompile значение false
3176     Выходит из ближайшего цикла или switch — break;
3178   Ветка EModularRigNotification::ModuleConfigValueChanged
3180     Записывает в bRecompile значение false
3181     Вызывает PropagateModuleHierarchyFromBPToInstances()
3182     Вызывает RequestConstructionOnAllModules()
3183     Выходит из ближайшего цикла или switch — break;
3185   Ветка EModularRigNotification::InteractionBracketOpened
3187     Операция — ModulesRecompilationBracket++
3188     Выходит из ближайшего цикла или switch — break;
3190   Ветка EModularRigNotification::InteractionBracketClosed
3191   Ветка EModularRigNotification::InteractionBracketCanceled
3193     Операция — ModulesRecompilationBracket--
3194     Выходит из ближайшего цикла или switch — break;
3196   Ветка EModularRigNotification::ModuleSelected
3197   Ветка EModularRigNotification::ModuleDeselected
3200     Завершает вызов без значения
3202   Ветка default
3204     Выходит из ближайшего цикла или switch — break;
3208 Если (bRecompile && ModulesRecompilationBracket == 0)
3210   Вызывает RecompileModularRig()
```

<a id="sym-43551"></a>

## IControlRigEditorAssetInterface::FControlValueScope::FControlValueScope

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3214 · function

```
IControlRigEditorAssetInterface::FControlValueScope::FControlValueScope(FControlRigAssetInterfacePtr InBlueprint)
```

Границы Ctags · строки 3214–3229

```
3217 Ветка препроцессора — #if WITH_EDITOR
3218   Вызывает check(Blueprint)
3220   Если (UControlRig* CR = Cast<UControlRig>(Blueprint->GetObjectBeingDebugged()))
3222     Объявляет — TArray<FRigControlElement*> Controls = CR->AvailableControls();
3223     Перебор — for (FRigControlElement* ControlElement : Controls)
3225       Вызывает ControlValues.Add(ControlElement->GetFName(), CR->GetControlValue(ControlElement->GetFName()))
```

<a id="sym-43552"></a>

## IControlRigEditorAssetInterface::FControlValueScope::~FControlValueScope

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3231 · function

```
IControlRigEditorAssetInterface::FControlValueScope::~FControlValueScope()
```

Границы Ctags · строки 3231–3247

```
3233 Ветка препроцессора — #if WITH_EDITOR
3234   Вызывает check(Blueprint)
3236   Если (UControlRig* CR = Cast<UControlRig>(Blueprint->GetObjectBeingDebugged()))
3238     Перебор — for (const TPair<FName, FRigControlValue>& Pair : ControlValues)
3240       Если (CR->FindControl(Pair.Key))
3242         Вызывает CR->SetControlValue(Pair.Key, Pair.Value)
```

<a id="sym-43553"></a>

## UControlRigEditorAsset::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3249 · function

```
URigHierarchy * UControlRigEditorAsset::GetHierarchy() const
```

AST · строки 3249–3257

```
3251 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3253   Возвращает RuntimeAsset->GetHierarchy()
3255 Возвращает nullptr
```

<a id="sym-43554"></a>

## UControlRigEditorAsset::PreSave

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3259 · function

```
void UControlRigEditorAsset::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 3259–3263

```
3261 Вызывает URigVMEditorAsset::PreSave(SaveContext)
3262 Вызывает IControlRigEditorAssetInterface::PreSave(SaveContext)
```

<a id="sym-43555"></a>

## UControlRigEditorAsset::PostRename

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3265 · function

```
void UControlRigEditorAsset::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 3265–3269

```
3267 Вызывает URigVMEditorAsset::PostRename(OldOuter, OldName)
3268 Вызывает IControlRigEditorAssetInterface::PostRename(OldOuter, OldName)
```

<a id="sym-43556"></a>

## UControlRigEditorAsset::SetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3271 · function

```
void UControlRigEditorAsset::SetHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

AST · строки 3271–3277

```
3273 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3275   Возвращает RuntimeAsset->SetHierarchy(InHierarchy)
```

<a id="sym-43557"></a>

## UControlRigEditorAsset::CompileBlueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3279 · function

```
FCompilerResultsLog UControlRigEditorAsset::CompileBlueprint()
```

AST · строки 3279–3301

```
3283 Вызывает RecompileVM()
3285 Вызывает GetHierarchy()->ResetPoseToInitial(ERigElementType::All)
3289 Вызывает GetHierarchy()->ComputeAllTransforms()
3290 Ветка препроцессора — #if WITH_EDITOR
3291   Вызывает GetHierarchy()->ClearListeningHierarchy()
3293 Вызывает GetHierarchy()->Notify(ERigHierarchyNotification::HierarchyReset, {})
3296 Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GIsGCingAfterBlueprintCompile, true);
3297 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
3300 Возвращает CompileLog
```

<a id="sym-43558"></a>

## UControlRigEditorAsset::GetModularRigSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3303 · function

```
FModularRigSettings & UControlRigEditorAsset::GetModularRigSettings()
```

Границы Ctags · строки 3303–3311

```
3305 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3307   Возвращает RuntimeAsset->GetModularRigSettings()
3309 Объявляет — static FModularRigSettings EmptySettings;
3310 Возвращает EmptySettings
```

<a id="sym-43559"></a>

## UControlRigEditorAsset::GetHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3313 · function

```
FRigHierarchySettings & UControlRigEditorAsset::GetHierarchySettings()
```

Границы Ctags · строки 3313–3321

```
3315 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3317   Возвращает RuntimeAsset->GetHierarchySettings()
3319 Объявляет — static FRigHierarchySettings EmptySettings;
3320 Возвращает EmptySettings
```

<a id="sym-43560"></a>

## UControlRigEditorAsset::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3323 · function

```
FRigModuleSettings & UControlRigEditorAsset::GetRigModuleSettings()
```

Границы Ctags · строки 3323–3331

```
3325 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3327   Возвращает RuntimeAsset->GetRigModuleSettings()
3329 Объявляет — static FRigModuleSettings EmptySettings;
3330 Возвращает EmptySettings
```

<a id="sym-43561"></a>

## UControlRigEditorAsset::SetCustomThumbnail

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3333 · function

```
void UControlRigEditorAsset::SetCustomThumbnail(FString InThumbnail)
```

AST · строки 3333–3340

```
3335 Если (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(GetRuntimeAsset()))
3337   Вызывает RuntimeAsset->Modify()
3338   Вызывает RuntimeAsset->SetCustomThumbnail(InThumbnail)
```

<a id="sym-43562"></a>

## UControlRigEditorAsset::GetCustomThumbnail

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3342 · function

```
FString UControlRigEditorAsset::GetCustomThumbnail() const
```

AST · строки 3342–3349

```
3344 Если (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(GetRuntimeAsset()))
3346   Возвращает RuntimeAsset->GetCustomThumbnail()
3348 Возвращает FString()
```

<a id="sym-43563"></a>

## UControlRigEditorAsset::GetModuleReferenceData

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3351 · function

```
TArray<FModuleReferenceData> & UControlRigEditorAsset::GetModuleReferenceData()
```

Границы Ctags · строки 3351–3359

```
3353 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3355   Возвращает RuntimeAsset->GetModuleReferenceData()
3357 Объявляет — static TArray<FModuleReferenceData> EmptyModuleReferenceData;
3358 Возвращает EmptyModuleReferenceData
```

<a id="sym-43564"></a>

## UControlRigEditorAsset::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3361 · function

```
TMap<FRigElementKey,FRigElementKeyCollection> & UControlRigEditorAsset::GetArrayConnectionMap()
```

Границы Ctags · строки 3361–3369

```
3363 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3365   Возвращает RuntimeAsset->GetArrayConnectionMap()
3367 Объявляет — static TMap<FRigElementKey, FRigElementKeyCollection> EmptyArrayConnectionMap;
3368 Возвращает EmptyArrayConnectionMap
```

<a id="sym-43565"></a>

## UControlRigEditorAsset::GetInfluences

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3371 · function

```
FRigInfluenceMapPerEvent & UControlRigEditorAsset::GetInfluences()
```

Границы Ctags · строки 3371–3379

```
3373 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3375   Возвращает RuntimeAsset->GetInfluences()
3377 Объявляет — static FRigInfluenceMapPerEvent EmptyInfluences;
3378 Возвращает EmptyInfluences
```

<a id="sym-43566"></a>

## UControlRigEditorAsset::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3381 · function

```
FModularRigModel & UControlRigEditorAsset::GetModularRigModel()
```

Границы Ctags · строки 3381–3389

```
3383 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3385   Возвращает RuntimeAsset->GetModularRigModel()
3387 Объявляет — static FModularRigModel EmptyModel;
3388 Возвращает EmptyModel
```

<a id="sym-43567"></a>

## UControlRigEditorAsset::SetControlRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3391 · function

```
void UControlRigEditorAsset::SetControlRigType(EControlRigType InType)
```

AST · строки 3391–3397

```
3393 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3395   Возвращает RuntimeAsset->SetControlRigType(InType)
```

<a id="sym-43568"></a>

## UControlRigEditorAsset::GetControlRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3399 · function

```
EControlRigType UControlRigEditorAsset::GetControlRigType() const
```

AST · строки 3399–3407

```
3401 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3403   Возвращает RuntimeAsset->GetControlRigType()
3405 Объявляет — static EControlRigType EmptyType = EControlRigType::MAX;
3406 Возвращает EmptyType
```

<a id="sym-43569"></a>

## UControlRigEditorAsset::SetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3409 · function

```
void UControlRigEditorAsset::SetItemTypeDisplayName(FName InName)
```

AST · строки 3409–3415

```
3411 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3413   Возвращает RuntimeAsset->SetItemTypeDisplayName(InName)
```

<a id="sym-43570"></a>

## UControlRigEditorAsset::GetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3417 · function

```
FName UControlRigEditorAsset::GetItemTypeDisplayName() const
```

AST · строки 3417–3425

```
3419 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3421   Возвращает RuntimeAsset->GetItemTypeDisplayName()
3423 Объявляет — static FName EmptyDisplayName;
3424 Возвращает EmptyDisplayName
```

<a id="sym-43571"></a>

## UControlRigEditorAsset::GetSupportsInversion

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3427 · function

```
bool & UControlRigEditorAsset::GetSupportsInversion()
```

Границы Ctags · строки 3427–3435

```
3429 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3431   Возвращает RuntimeAsset->GetSupportsInversion()
3433 Объявляет — static bool bSupportsInversion = false;
3434 Возвращает bSupportsInversion
```

<a id="sym-43572"></a>

## UControlRigEditorAsset::GetSupportsControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3437 · function

```
bool & UControlRigEditorAsset::GetSupportsControls()
```

Границы Ctags · строки 3437–3445

```
3439 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3441   Возвращает RuntimeAsset->GetSupportsControls()
3443 Объявляет — static bool bSupportsControls = false;
3444 Возвращает bSupportsControls
```

<a id="sym-43573"></a>

## UControlRigEditorAsset::GetPreviewSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3447 · function

```
TSoftObjectPtr<USkeletalMesh> UControlRigEditorAsset::GetPreviewSkeletalMesh() const
```

AST · строки 3447–3454

```
3449 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3451   Возвращает RuntimeAsset->GetPreviewSkeletalMesh()
3453 Возвращает nullptr
```

<a id="sym-43574"></a>

## UControlRigEditorAsset::GetSourceHierarchyImport

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3456 · function

```
TSoftObjectPtr<UObject> & UControlRigEditorAsset::GetSourceHierarchyImport()
```

Границы Ctags · строки 3456–3464

```
3458 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3460   Возвращает RuntimeAsset->GetSourceHierarchyImport()
3462 Объявляет — static TSoftObjectPtr<UObject> EmptySourceHierarchyImport;
3463 Возвращает EmptySourceHierarchyImport
```

<a id="sym-43575"></a>

## UControlRigEditorAsset::GetSourceCurveImport

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3466 · function

```
TSoftObjectPtr<UObject> & UControlRigEditorAsset::GetSourceCurveImport()
```

Границы Ctags · строки 3466–3474

```
3468 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3470   Возвращает RuntimeAsset->GetSourceCurveImport()
3472 Объявляет — static TSoftObjectPtr<UObject> EmptySourceCurveImport;
3473 Возвращает EmptySourceCurveImport
```

<a id="sym-43576"></a>

## UControlRigEditorAsset::GetExposesAnimatableControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3476 · function

```
bool & UControlRigEditorAsset::GetExposesAnimatableControls()
```

Границы Ctags · строки 3476–3484

```
3478 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3480   Возвращает RuntimeAsset->GetExposesAnimatableControls()
3482 Объявляет — static bool bExposesAnimatableControls = false;
3483 Возвращает bExposesAnimatableControls
```

<a id="sym-43577"></a>

## UControlRigEditorAsset::GetAllowMultipleInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3486 · function

```
bool & UControlRigEditorAsset::GetAllowMultipleInstances()
```

Границы Ctags · строки 3486–3494

```
3488 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3490   Возвращает RuntimeAsset->GetAllowMultipleInstances()
3492 Объявляет — static bool bAllowMultipleInstances = false;
3493 Возвращает bAllowMultipleInstances
```

<a id="sym-43578"></a>

## UControlRigEditorAsset::GetValidator

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3496 · function

```
TObjectPtr<UControlRigValidator> & UControlRigEditorAsset::GetValidator()
```

Границы Ctags · строки 3496–3499

```
3498 Возвращает Validator
```

<a id="sym-43579"></a>

## UControlRigEditorAsset::GetDebugBoneRadius

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3501 · function

```
float & UControlRigEditorAsset::GetDebugBoneRadius()
```

Границы Ctags · строки 3501–3504

```
3503 Возвращает DebugBoneRadius
```

<a id="sym-43580"></a>

## UControlRigEditorAsset::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3506 · function

```
TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & UControlRigEditorAsset::GetShapeLibraries()
```

Границы Ctags · строки 3506–3514

```
3508 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3510   Возвращает RuntimeAsset->GetShapeLibraries()
3512 Объявляет — static TArray<TSoftObjectPtr<UControlRigShapeLibrary>> EmtpyShapeLibraries;
3513 Возвращает EmtpyShapeLibraries
```

<a id="sym-43581"></a>

## UControlRigEditorAsset::GetDefaultHierarchyOuter

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3516 · function

```
UObject * UControlRigEditorAsset::GetDefaultHierarchyOuter()
```

AST · строки 3516–3523

```
3518 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3520   Возвращает RuntimeAsset.GetObject()
3522 Возвращает this
```

<a id="sym-43582"></a>

## UControlRigEditorAsset::SetPreviewMeshImpl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3526 · function

```
void UControlRigEditorAsset::SetPreviewMeshImpl(USkeletalMesh * PreviewMesh)
```

AST · строки 3526–3532

```
3528 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = IControlRigEditorAssetInterface::GetRuntimeAssetInterface())
3530   Вызывает RuntimeAsset->SetPreviewSkeletalMesh(PreviewMesh)
```

<a id="sym-43583"></a>

## UControlRigEditorAsset::GeneratePythonContextCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3534 · function

```
TArray<FString> UControlRigEditorAsset::GeneratePythonContextCommands(const FString InNewBlueprintName,bool bCreateAsset)
```

AST · строки 3534–3552

```
3536 Объявляет — TArray<FString> InternalCommands;
3537 Вызывает InternalCommands.Add(TEXT("import unreal"))
3538 Вызывает InternalCommands.Add(TEXT("unreal.load_module('ControlRigDeveloper')"))
3539 Если (bCreateAsset)
3541   Вызывает InternalCommands.Add(TEXT("factory = unreal.ControlRigAssetFactory"))
3542   Вызывает InternalCommands.Add(FString::Printf(TEXT("runtime_asset = factory.create_new_control_rig_asset(desired_package_path = '%s')"), *InNewBlueprintName))
3544 Иначе
3546   Вызывает InternalCommands.Add(FString::Printf(TEXT("runtime_asset = unreal.load_object(name = '%s', outer = None)"), *InNewBlueprintName))
3548 Вызывает InternalCommands.Add(TEXT("asset = runtime_asset.get_editor_asset()"))
3549 Вызывает InternalCommands.Add(TEXT("hierarchy = asset.get_hierarchy()"))
3550 Вызывает InternalCommands.Add(TEXT("hierarchy_controller = hierarchy.get_controller()"))
3551 Возвращает InternalCommands
```

<a id="sym-43584"></a>

## UControlRigEditorAsset::GetEditorModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3554 · function

```
IRigVMEditorModule * UControlRigEditorAsset::GetEditorModule() const
```

AST · строки 3554–3557

```
3556 Возвращает &FControlRigEditorModule::Get()
```

<a id="sym-43585"></a>

## UControlRigEditorAsset::UControlRigEditorAsset

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAsset.cpp, строка 3560 · function

```
UControlRigEditorAsset::UControlRigEditorAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3560–3567

```
3561 Инициализирует — : URigVMEditorAsset(ObjectInitializer)
3563 Если (GetClass() == UControlRigEditorAsset::StaticClass())
3565   Вызывает IControlRigEditorAssetInterface::CommonInitialization(ObjectInitializer)
```

<a id="sym-43586"></a>

## FControlRigEditorAssetUndoClient::FControlRigEditorAssetUndoClient

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAssetUndoClient.cpp, строка 9 · function

```
FControlRigEditorAssetUndoClient::FControlRigEditorAssetUndoClient(FPrivateToken,const FControlRigAssetInterfacePtr & InOwner)
```

AST · строки 9–13

```
12 Инициализирует — : WeakOwner(InOwner)
13 Пустое тело функции.
```

<a id="sym-43587"></a>

## FControlRigEditorAssetUndoClient::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAssetUndoClient.cpp, строка 15 · function

```
void FControlRigEditorAssetUndoClient::PostUndo(bool bSuccess)
```

AST · строки 15–21

```
17 Если (WeakOwner.IsValid())
19   Вызывает WeakOwner->GetModularRigModel().PatchModelsOnLoad()
```

<a id="sym-43588"></a>

## FControlRigEditorAssetUndoClient::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAssetUndoClient.cpp, строка 23 · function

```
void FControlRigEditorAssetUndoClient::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 23–27

```
26 Вызывает PostUndo(bSuccess)
```

<a id="sym-43589"></a>

## FControlRigEditorAssetUndoClient::FPrivateToken::FPrivateToken

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAssetUndoClient.h, строка 24 · prototype

```
FControlRigEditorAssetUndoClient::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-43590"></a>

## FControlRigEditorAssetUndoClient::FControlRigEditorAssetUndoClient

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAssetUndoClient.h, строка 27 · prototype

```
FControlRigEditorAssetUndoClient::FControlRigEditorAssetUndoClient(FPrivateToken,const FControlRigAssetInterfacePtr & InOwner)
```

[Разбор связанной реализации](symbols-0044.md#sym-43586)

<a id="sym-43591"></a>

## FControlRigEditorAssetUndoClient::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAssetUndoClient.h, строка 31 · prototype

```
void FControlRigEditorAssetUndoClient::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0044.md#sym-43587)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-43592"></a>

## FControlRigEditorAssetUndoClient::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigEditorAssetUndoClient.h, строка 32 · prototype

```
void FControlRigEditorAssetUndoClient::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0044.md#sym-43588)

<a id="sym-43593"></a>

## FControlRigIOMapping::FControlRigIOMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 14 · function

```
FControlRigIOMapping::FControlRigIOMapping(TMap<FName,FName> & InInputMapping,TMap<FName,FName> & InOutputMapping,TArray<FOptionalPinFromProperty> & InCustomPinProperties)
```

AST · строки 14–19

```
15 Инициализирует — : InputMapping(InInputMapping) , OutputMapping(InOutputMapping) , CustomPinProperties(InCustomPinProperties)
18 Пустое тело функции.
```

<a id="sym-43594"></a>

## FControlRigIOMapping::~FControlRigIOMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 21 · function

```
FControlRigIOMapping::~FControlRigIOMapping()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-43595"></a>

## FControlRigIOMapping::CreateVariableMappingWidget

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 25 · function

```
bool FControlRigIOMapping::CreateVariableMappingWidget(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 25–79

```
27 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
30 Если (DetailBuilder.GetSelectedObjects().Num() > 1)
32   Возвращает false
35 Если (!GetTargetAssetReference().IsValid())
37   Возвращает false
41 Вызывает RebuildExposedProperties()
43 Объявляет — IDetailCategoryBuilder& InputCategoryBuilder = DetailBuilder.EditCategory(FName(TEXT("Input")));
45 Объявляет — FDetailWidgetRow& InputWidgetRow = InputCategoryBuilder.AddCustomRow(FText::FromString(TEXT("Input")));
46 Ветка препроцессора — #if WITH_EDITOR
47   Операция — InputWidgetRow.WholeRowContent() [ SNew(SRigVMVariableMappingWidget) .OnVariableMappingChanged(FOnRigVMVariableMappingChanged::CreateSP(this, &FControlRigIOMapping::OnVariableMappingChanged, true)) .OnGetVariableMapping(FOnRigVMGetVariableMapping::CreateSP(this, &FControlRigIOMapping::GetVariableMapping, true)) .OnGetAvailableMapping(FOnRigVMGetAvailableMapping::CreateSP(this, &FControlRigIOMapping::GetAvailableMapping, true)) .OnCreateVariableMapping(FOnRigVMCreateVariableMapping::CreateSP(this, &FControlRigIOMapping::CreateVariableMapping, true)) .OnVariableOptionAvailable(FOnRigVMVarOptionAvailable::CreateSP(this, &FControlRigIOMapping::IsAvailableToMapToCurve, true)) .OnPinGetCheckState(FOnRigVMPinGetCheckState::CreateSP(this, &FControlRigIOMapping::IsPropertyExposed)) .OnPinCheckStateChanged(FOnRigVMPinCheckStateChanged::CreateSP(this, &FControlRigIOMapping::OnPropertyExposeCheckboxChanged)) .OnPinIsEnabledCheckState(FOnRigVMPinIsCheckEnabled::CreateSP(this, &FControlRigIOMapping::IsPropertyExposeEnabled)) ]
61 Объявляет — IDetailCategoryBuilder& OutputCategoryBuilder = DetailBuilder.EditCategory(FName(TEXT("Output")));
62 Объявляет — FDetailWidgetRow& OutputWidgetRow = OutputCategoryBuilder.AddCustomRow(FText::FromString(TEXT("Output")));
63 Ветка препроцессора — #if WITH_EDITOR
64   Операция — OutputWidgetRow.WholeRowContent() [ SNew(SRigVMVariableMappingWidget) .OnVariableMappingChanged(FOnRigVMVariableMappingChanged::CreateSP(this, &FControlRigIOMapping::OnVariableMappingChanged, false)) .OnGetVariableMapping(FOnRigVMGetVariableMapping::CreateSP(this, &FControlRigIOMapping::GetVariableMapping, false)) .OnGetAvailableMapping(FOnRigVMGetAvailableMapping::CreateSP(this, &FControlRigIOMapping::GetAvailableMapping, false)) .OnCreateVariableMapping(FOnRigVMCreateVariableMapping::CreateSP(this, &FControlRigIOMapping::CreateVariableMapping, false)) .OnVariableOptionAvailable(FOnRigVMVarOptionAvailable::CreateSP(this, &FControlRigIOMapping::IsAvailableToMapToCurve, false)) .OnPinGetCheckState(FOnRigVMPinGetCheckState::CreateSP(this, &FControlRigIOMapping::IsPropertyExposed)) .OnPinCheckStateChanged(FOnRigVMPinCheckStateChanged::CreateSP(this, &FControlRigIOMapping::OnPropertyExposeCheckboxChanged)) .OnPinIsEnabledCheckState(FOnRigVMPinIsCheckEnabled::CreateSP(this, &FControlRigIOMapping::IsPropertyExposeEnabled)) ]
78 Возвращает true
```

<a id="sym-43596"></a>

## FControlRigIOMapping::RebuildExposedProperties

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 81 · function

```
void FControlRigIOMapping::RebuildExposedProperties()
```

AST с фрагментами · строки 81–158

```
83 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() const
85 Объявляет — FControlRigAssetStrongReference RigSource = GetTargetAssetReference();
86 Если (!RigSource.IsValid())
88   Завершает вызов без значения
91 Если (UObject* EditorAsset = RigSource.GetEditorAsset())
93   Если (EditorAsset->HasAllFlags(RF_NeedPostLoad))
95     Завершает вызов без значения
99 Объявляет — TSet<FName> OldOptionalPinNames;
100 Объявляет — TSet<FName> OldExposedPinNames;
101 Перебор — for (const FOptionalPinFromProperty& OptionalPin : CustomPinProperties)
103   Вызывает OldOptionalPinNames.Add(OptionalPin.PropertyName)
105   Если (OptionalPin.bShowPin)
107     Вызывает OldExposedPinNames.Add(OptionalPin.PropertyName)
110 Вызывает CustomPinProperties.Reset()
113 Вызывает GetVariables(RigSource, true, bIgnoreVariablesWithNoMemory, InputVariables)
116 Вызывает GetVariables(RigSource, false, bIgnoreVariablesWithNoMemory, OutputVariables)
119 Объявляет — auto ClearInvalidMapping = [](const TMap<FName, FRigVMExternalVariable>& InVariables, TMap<FName, FName>& InOutMapping) { TArray<FName> KeyArray; InOutMapping.GenerateKeyArray(KeyArray); for (int32 Index = 0; Index < KeyArray.Num(); ++Index) { // if this input doesn't exist anymore if (!InVariables.Contains(KeyArray[Index])) { InOutMapping.Remove(KeyArray[Index]); } } };
134 Вызывает ClearInvalidMapping(InputVariables, InputMapping)
135 Вызывает ClearInvalidMapping(OutputVariables, OutputMapping)
137 Объявляет — auto MakeOptionalPin = [&OldExposedPinNames](FName InPinName)-> FOptionalPinFromProperty { FOptionalPinFromProperty OptionalPin; OptionalPin.PropertyName = InPinName; OptionalPin.bShowPin = OldExposedPinNames.Contains(InPinName); OptionalPin.bCanToggleVisibility = true; OptionalPin.bIsOverrideEnabled = false; return OptionalPin; };
147 Цикл — for (auto Iter = InputVariables.CreateConstIterator(); Iter; ++Iter)
149   Вызывает CustomPinProperties.Add(MakeOptionalPin(Iter.Key()))
153 Объявляет — const TArray<FControlsInfo>& Controls = GetControls();
154 Перебор — for (const FControlsInfo& ControlInfo : Controls)
156   Вызывает CustomPinProperties.Add(MakeOptionalPin(ControlInfo.Name))
```

<a id="sym-43597"></a>

## FControlRigIOMapping::RebuildExposedProperties::__anon1803d9d10102

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 120 · function

```
FControlRigIOMapping::RebuildExposedProperties::__anon1803d9d10102(const TMap<FName, FRigVMExternalVariable>& InVariables, TMap<FName, FName>& InOutMapping)
```

Лямбда AST · строки 120–132

```
119 Захват лямбды — []
121 Объявляет — TArray<FName> KeyArray;
122 Вызывает InOutMapping.GenerateKeyArray(KeyArray)
124 Цикл — for (int32 Index = 0; Index < KeyArray.Num(); ++Index)
127   Если (!InVariables.Contains(KeyArray[Index]))
129     Вызывает InOutMapping.Remove(KeyArray[Index])
```

<a id="sym-43598"></a>

## FControlRigIOMapping::RebuildExposedProperties::__anon1803d9d10202

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 138 · function

```
FOptionalPinFromProperty FControlRigIOMapping::RebuildExposedProperties::__anon1803d9d10202(FName InPinName)
```

Лямбда AST · строки 138–145

```
137 Захват лямбды — [&OldExposedPinNames]
139 Объявляет — FOptionalPinFromProperty OptionalPin;
140 Записывает в OptionalPin.PropertyName значение InPinName
141 Записывает в OptionalPin.bShowPin значение OldExposedPinNames.Contains(InPinName)
142 Записывает в OptionalPin.bCanToggleVisibility значение true
143 Записывает в OptionalPin.bIsOverrideEnabled значение false
144 Возвращает OptionalPin
```

<a id="sym-43599"></a>

## FControlRigIOMapping::IsInputProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 160 · function

```
bool FControlRigIOMapping::IsInputProperty(const FName & PropertyName) const
```

AST с фрагментами · строки 160–166

```
162 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
165 Возвращает InputVariables.Contains(PropertyName) || !OutputVariables.Contains(PropertyName)
```

<a id="sym-43600"></a>

## FControlRigIOMapping::SetIOMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 168 · function

```
void FControlRigIOMapping::SetIOMapping(bool bInput,const FName & SourceProperty,const FName & TargetCurve)
```

AST с фрагментами · строки 168–198

```
170 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() const
172 Объявляет — FControlRigAssetStrongReference& TargetSource = GetTargetAssetReference();
173 Если (TargetSource.IsValid())
175   Объявляет — TMap<FName, FName>& MappingData = (bInput) ? InputMapping : OutputMapping;
176   Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = TargetSource.GetExternalVariables();
177   Объявляет — FRigVMExternalVariable* Variable = ExternalVariables.FindByPredicate([SourceProperty](const FRigVMExternalVariable& Variable) { return Variable.GetName() == SourceProperty; });
181   Если (Variable)
184     Объявляет — bool bIsReadOnly = Variable->IsReadOnly();
185     Если (!bInput || !bIsReadOnly)
187       Если (TargetCurve == NAME_None)
189         Вызывает MappingData.Remove(SourceProperty)
191       Иначе
193         Записывает в MappingData.FindOrAdd(SourceProperty) значение TargetCurve
```

<a id="sym-43601"></a>

## FControlRigIOMapping::SetIOMapping::__anon1803d9d10302

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 178 · function

```
FControlRigIOMapping::SetIOMapping::__anon1803d9d10302(const FRigVMExternalVariable& Variable)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [SourceProperty]
179 Возвращает Variable.GetName() == SourceProperty
```

<a id="sym-43602"></a>

## FControlRigIOMapping::GetIOMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 200 · function

```
FName FControlRigIOMapping::GetIOMapping(bool bInput,const FName & SourceProperty) const
```

AST с фрагментами · строки 200–211

```
202 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() const
204 Объявляет — TMap<FName, FName>& MappingData = (bInput) ? InputMapping : OutputMapping;
205 Если (const FName* NameFound = MappingData.Find(SourceProperty))
207   Возвращает *NameFound
210 Возвращает NAME_None
```

<a id="sym-43603"></a>

## FControlRigIOMapping::FindControlElement

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 213 · function

```
const FControlRigIOMapping::FControlsInfo * FControlRigIOMapping::FindControlElement(const FName & InControlName) const
```

AST с фрагментами · строки 213–222

```
215 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() const
217 Объявляет — TArray<FControlsInfo>& Controls = GetControls();
218 Возвращает Controls.FindByPredicate([InControlName](const FControlsInfo& Info) { return Info.Name == InControlName; })
```

<a id="sym-43604"></a>

## FControlRigIOMapping::FindControlElement::__anon1803d9d10402

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 219 · function

```
FControlRigIOMapping::FindControlElement::__anon1803d9d10402(const FControlsInfo& Info)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [InControlName]
220 Возвращает Info.Name == InControlName
```

<a id="sym-43605"></a>

## FControlRigIOMapping::IsAvailableToMapToCurve

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 224 · function

```
bool FControlRigIOMapping::IsAvailableToMapToCurve(const FName & PropertyName,bool bInput) const
```

AST с фрагментами · строки 224–242

```
226 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() // find if input or output // ensure it could convert to float const
230 Объявляет — FRigVMExternalVariable* Variable = (bInput) ? InputVariables.Find(PropertyName) : OutputVariables.Find(PropertyName);
231 Если (Variable)
233   Возвращает Variable->GetExtendedCPPType() == TEXT("float")
236 Если (const FControlsInfo* ControlInfo = FindControlElement(PropertyName))
238   Возвращает (ControlInfo->ControlType == ERigControlType::Float || ControlInfo->ControlType == ERigControlType::ScaleFloat)
241 Возвращает ensure(false)
```

<a id="sym-43606"></a>

## FControlRigIOMapping::IsPropertyExposeEnabled

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 244 · function

```
bool FControlRigIOMapping::IsPropertyExposeEnabled(FName PropertyName) const
```

AST с фрагментами · строки 244–255

```
246 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
249 Если (CustomPinProperties.ContainsByPredicate([PropertyName](const FOptionalPinFromProperty& InOptionalPin) { return InOptionalPin.PropertyName == PropertyName; }))
251   Возвращает IsInputProperty(PropertyName)
254 Возвращает false
```

<a id="sym-43607"></a>

## FControlRigIOMapping::IsPropertyExposeEnabled::__anon1803d9d10502

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 249 · function

```
FControlRigIOMapping::IsPropertyExposeEnabled::__anon1803d9d10502(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [PropertyName]
249 Возвращает InOptionalPin.PropertyName == PropertyName
```

<a id="sym-43608"></a>

## FControlRigIOMapping::IsPropertyExposed

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 257 · function

```
ECheckBoxState FControlRigIOMapping::IsPropertyExposed(FName PropertyName) const
```

AST с фрагментами · строки 257–267

```
259 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
261 Если (CustomPinProperties.ContainsByPredicate([PropertyName](const FOptionalPinFromProperty& InOptionalPin) { return InOptionalPin.bShowPin && InOptionalPin.PropertyName == PropertyName; }))
263   Возвращает ECheckBoxState::Checked
266 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-43609"></a>

## FControlRigIOMapping::IsPropertyExposed::__anon1803d9d10602

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 261 · function

```
FControlRigIOMapping::IsPropertyExposed::__anon1803d9d10602(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [PropertyName]
261 Возвращает InOptionalPin.bShowPin && InOptionalPin.PropertyName == PropertyName
```

<a id="sym-43610"></a>

## FControlRigIOMapping::OnPropertyExposeCheckboxChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 269 · function

```
void FControlRigIOMapping::OnPropertyExposeCheckboxChanged(ECheckBoxState NewState,FName PropertyName)
```

AST с фрагментами · строки 269–287

```
271 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
273 Объявляет — FOptionalPinFromProperty* FoundPin = CustomPinProperties.FindByPredicate([PropertyName](const FOptionalPinFromProperty& InOptionalPin) { return InOptionalPin.PropertyName == PropertyName; });
278 Если (FoundPin)
280   Записывает в FoundPin->bShowPin значение !FoundPin->bShowPin
282   Если (OnPinCheckStateChangedDelegate.IsBound())
284     Вызывает OnPinCheckStateChangedDelegate.Execute(NewState, PropertyName)
```

<a id="sym-43611"></a>

## FControlRigIOMapping::OnPropertyExposeCheckboxChanged::__anon1803d9d10702

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 274 · function

```
FControlRigIOMapping::OnPropertyExposeCheckboxChanged::__anon1803d9d10702(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [PropertyName]
275 Возвращает InOptionalPin.PropertyName == PropertyName
```

<a id="sym-43612"></a>

## FControlRigIOMapping::GetControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 289 · function

```
const TArray<FControlRigIOMapping::FControlsInfo> & FControlRigIOMapping::GetControls() const
```

Границы Ctags · строки 289–294

```
291 Объявляет — const FControlRigAssetStrongReference ControlRigAssetReference = GetTargetAssetReference();
292 Объявляет — USkeleton* TargetSkeleton = GetTargetSkeleton();
293 Возвращает RigControlsData.GetControls(ControlRigAssetReference, TargetSkeleton)
```

<a id="sym-43613"></a>

## FControlRigIOMapping::FRigControlsData::GetControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 296 · function

```
const TArray<FControlRigIOMapping::FControlsInfo> & FControlRigIOMapping::FRigControlsData::GetControls(const FControlRigAssetStrongReference & ControlRigAssetReference,USkeleton * TargetSkeleton) const
```

Границы Ctags с фрагментами · строки 296–346

```
298 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
300 Если (ControlsInfoAssetReference != ControlRigAssetReference)
302   Вызывает ControlsInfo.Reset()
303   Записывает в ControlsInfoAssetReference значение ControlRigAssetReference
305   Если (ControlRigAssetReference.IsValid())
307     Если (TargetSkeleton != nullptr)
309       Объявляет — UControlRig* TemplateRig = ControlRigAssetReference.CreateInstance(GetTransientPackage(), NAME_None, RF_Transient);
310       Вызывает TemplateRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
311       Вызывает TemplateRig->GetObjectBinding()->BindToObject(TargetSkeleton)
312       Вызывает TemplateRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, TemplateRig->GetObjectBinding()->GetBoundObject())
314       Вызывает TemplateRig->Initialize()
315       Вызывает TemplateRig->SetBoneInitialTransformsFromRefSkeleton(TargetSkeleton->GetReferenceSkeleton())
318       Объявляет — TGuardValue<TArray<FName>> EventQueueGuard(TemplateRig->EventQueue, {});
319       Вызывает TemplateRig->Evaluate_AnyThread()
322       Если (const URigHierarchy* Hierarchy = TemplateRig->GetHierarchy())
324         Вызывает Hierarchy->ForEach<FRigControlElement>([&](FRigControlElement* ControlElement) -> bool { if (Hierarchy->IsAnimatable(ControlElement)) { FControlsInfo Info; Info.Name = ControlElement->GetFName(); Info.DisplayName = ControlElement->GetName(); Info.PinType = TemplateRig->GetHierarchy()->GetControlPinType(ControlElement); Info.ControlType = ControlElement->Settings.ControlType; Info.DefaultValue = TemplateRig->GetHierarchy()->GetControlPinDefaultValue(ControlElement, true); ControlsInfo.Add(Info); } return true; })
340       Вызывает TemplateRig->MarkAsGarbage()
345 Возвращает ControlsInfo
```

<a id="sym-43614"></a>

## FControlRigIOMapping::FRigControlsData::GetControls::__anon1803d9d10802

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 325 · function

```
bool FControlRigIOMapping::FRigControlsData::GetControls::__anon1803d9d10802(FRigControlElement* ControlElement)
```

Лямбда AST · строки 325–337

```
324 Захват лямбды — [&]
326 Если (Hierarchy->IsAnimatable(ControlElement))
328   Объявляет — FControlsInfo Info;
329   Записывает в Info.Name значение ControlElement->GetFName()
330   Записывает в Info.DisplayName значение ControlElement->GetName()
331   Записывает в Info.PinType значение TemplateRig->GetHierarchy()->GetControlPinType(ControlElement)
332   Записывает в Info.ControlType значение ControlElement->Settings.ControlType
333   Записывает в Info.DefaultValue значение TemplateRig->GetHierarchy()->GetControlPinDefaultValue(ControlElement, true)
334   Вызывает ControlsInfo.Add(Info)
336 Возвращает true
```

<a id="sym-43615"></a>

## FControlRigIOMapping::GetVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 348 · function

```
void FControlRigIOMapping::GetVariables(const FControlRigAssetStrongReference & TargetSource,bool bInput,bool bIgnoreVariablesWithNoMemory,TMap<FName,FRigVMExternalVariable> & OutVariables)
```

AST с фрагментами · строки 348–372

```
350 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
352 Вызывает OutVariables.Reset()
354 Если (TargetSource.IsValid())
356   Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = TargetSource.GetExternalVariables();
357   Перебор — for (FRigVMExternalVariable& ExternalVariable : ExternalVariables)
359     Если (ExternalVariable.IsPublic())
361       Если (!bInput || !ExternalVariable.IsReadOnly())
363         Если (bIgnoreVariablesWithNoMemory && ExternalVariable.GetMemory() == nullptr)
365           Переходит к следующей итерации — continue;
367         Вызывает OutVariables.Add(ExternalVariable.GetName(), ExternalVariable)
```

<a id="sym-43616"></a>

## FControlRigIOMapping::OnVariableMappingChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 376 · function

```
void FControlRigIOMapping::OnVariableMappingChanged(const FName & PathName,const FName & Curve,bool bInput)
```

AST с фрагментами · строки 376–384

```
378 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
380 Если (OnVariableMappingChangedDelegate.IsBound())
382   Вызывает OnVariableMappingChangedDelegate.Execute(PathName, Curve, bInput)
```

<a id="sym-43617"></a>

## FControlRigIOMapping::GetVariableMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 386 · function

```
FName FControlRigIOMapping::GetVariableMapping(const FName & PathName,bool bInput)
```

AST с фрагментами · строки 386–392

```
388 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
391 Возвращает GetIOMapping(bInput, PathName)
```

<a id="sym-43618"></a>

## FControlRigIOMapping::GetAvailableMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 394 · function

```
void FControlRigIOMapping::GetAvailableMapping(const FName & PathName,TArray<FName> & OutArray,bool bInput)
```

AST с фрагментами · строки 394–433

```
396 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() OutArray.Reset()
400 Если (USkeleton * TargetSkeleton = GetTargetSkeleton())
402   Вызывает TargetSkeleton->GetCurveMetaDataNames(OutArray)
405   Объявляет — const TArray<FControlsInfo>& Controls = GetControls();
406   Перебор — for (const FControlsInfo& ControlInfo : Controls)
408     Вызывает OutArray.Add(ControlInfo.Name)
412   Объявляет — TArray<FName> TmpInputMapping, TmpOutputMapping;
413   Вызывает InputMapping.GenerateValueArray(TmpInputMapping)
414   Вызывает OutputMapping.GenerateValueArray(TmpOutputMapping)
417   Цикл — for (int32 Index = 0; Index < OutArray.Num(); ++Index)
419     Объявляет — const FName& Item = OutArray[Index];
421     Если (TmpInputMapping.Contains(Item))
423       Вызывает OutArray.RemoveAt(Index)
424       Операция — --Index
426     Иначе
426       Если (TmpOutputMapping.Contains(Item))
428         Вызывает OutArray.RemoveAt(Index)
429         Операция — --Index
```

<a id="sym-43619"></a>

## FControlRigIOMapping::CreateVariableMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 435 · function

```
void FControlRigIOMapping::CreateVariableMapping(const FString & FilteredText,TArray<TSharedPtr<FRigVMVariableMappingInfo>> & OutArray,bool bInput)
```

AST с фрагментами · строки 435–480

```
437 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() // should have latest OutArray.Reset()
442 Объявляет — bool bDoFiltering = !FilteredText.IsEmpty();
443 Объявляет — const TMap<FName, FRigVMExternalVariable>& Variables = (bInput) ? InputVariables : OutputVariables;
444 Цикл — for (auto Iter = Variables.CreateConstIterator(); Iter; ++Iter)
446   Объявляет — const FName& Name = Iter.Key();
447   Объявляет — const FString& DisplayName = Name.ToString();
449   Объявляет — const FString MappedName = GetVariableMapping(Name, bInput).ToString();
451   Если (!bDoFiltering || (DisplayName.Contains(FilteredText) || MappedName.Contains(FilteredText)))
454     Объявляет — TSharedRef<FRigVMVariableMappingInfo> Item = FRigVMVariableMappingInfo::Make(Iter.Key());
456     Объявляет — FRigVMVariableMappingInfo& ItemRaw = Item.Get();
457     Объявляет — FString PathString = ItemRaw.GetPathName().ToString();
458     Объявляет — FString DisplayString = ItemRaw.GetDisplayName();
460     Вызывает OutArray.Add(Item)
464 Если (bInput)
467   Объявляет — const TArray<FControlsInfo>& Controls = GetControls();
468   Перебор — for (const FControlsInfo& ControlInfo : Controls)
470     Объявляет — const FName ControlName = ControlInfo.Name;
471     Объявляет — const FString& DisplayName = ControlInfo.DisplayName;
473     Если (!bDoFiltering || DisplayName.Contains(FilteredText))
475       Объявляет — TSharedRef<FRigVMVariableMappingInfo> Item = FRigVMVariableMappingInfo::Make(ControlName);
476       Вызывает OutArray.Add(Item)
```

<a id="sym-43620"></a>

## FControlRigIOMapping::GetTargetClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 484 · function

```
const UClass * FControlRigIOMapping::GetTargetClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 484–487

```
486 Возвращает nullptr
```

<a id="sym-43621"></a>

## FControlRigIOMapping::GetTargetAssetReference

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 489 · function

```
FControlRigAssetStrongReference FControlRigIOMapping::GetTargetAssetReference() const
```

AST · строки 489–492

```
491 Возвращает (OnGetTargetAssetReferenceDelegate.IsBound()) ? OnGetTargetAssetReferenceDelegate.Execute() : nullptr
```

<a id="sym-43622"></a>

## FControlRigIOMapping::GetTargetSkeleton

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigIOMapping.cpp, строка 494 · function

```
USkeleton * FControlRigIOMapping::GetTargetSkeleton() const
```

AST · строки 494–497

```
496 Возвращает (OnGetTargetSkeletonDelegate.IsBound()) ? OnGetTargetSkeletonDelegate.Execute() : nullptr
```

<a id="sym-43623"></a>

## UControlRigSchema::UControlRigSchema

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigSchema.cpp, строка 15 · function

```
UControlRigSchema::UControlRigSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Вызывает SetExecuteContextStruct(FControlRigExecuteContext::StaticStruct())
```

<a id="sym-43624"></a>

## UControlRigSchema::ShouldUnfoldStruct

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigSchema.cpp, строка 21 · function

```
bool UControlRigSchema::ShouldUnfoldStruct(URigVMController * InController,const UStruct * InStruct) const
```

AST с фрагментами · строки 21–47

```
23 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if(!Super::ShouldUnfoldStruct(InController, InStruct))
27 Возвращает false
29 Если (InStruct == TBaseStructure<FQuat>::Get())
31   Возвращает false
33 Если (InStruct == FRuntimeFloatCurve::StaticStruct())
35   Возвращает false
37 Если (InStruct == FRigPose::StaticStruct())
39   Возвращает false
41 Если (InStruct == FRigPhysicsSolverID::StaticStruct())
43   Возвращает false
46 Возвращает true
```

<a id="sym-43625"></a>

## UControlRigSchema::SupportsUnitFunction_NoLock

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigSchema.cpp, строка 49 · function

```
bool UControlRigSchema::SupportsUnitFunction_NoLock(URigVMController * InController,const FRigVMFunction * InUnitFunction,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 49–64

```
51 Если (InUnitFunction->Struct == FRigUnit_ConnectorExecution::StaticStruct() || InUnitFunction->Struct == FRigUnit_GetCandidates::StaticStruct() || InUnitFunction->Struct == FRigUnit_DiscardMatches::StaticStruct())
55   Если (InController)
57     Если (UControlRigBlueprint* Blueprint = Cast<UControlRigBlueprint>(InController->GetOuter()))
59       Возвращает Blueprint->IsControlRigModule()
63 Возвращает Super::SupportsUnitFunction_NoLock(InController, InUnitFunction, InRegistry)
```

<a id="sym-43626"></a>

## __anond42351a40102

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigVisualGraphUtils.cpp, строка 21 · function

```
__anond42351a40102(const TArray<FString>& InParams, UWorld* InWorld)
```

Лямбда AST · строки 21–99

```
20 Захват лямбды — []
22 Объявляет — const FName BeginExecuteEventName = FRigUnit_BeginExecution::EventName;
23 Объявляет — const FName PrepareForExecuteEventName = FRigUnit_PrepareForExecution::EventName;
24 Объявляет — const FName InverseExecuteEventName = FRigUnit_InverseExecution::EventName;
26 Если (InParams.Num() == 0)
28   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Unsufficient parameters. Command usage:")
29   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Example: VisualGraphUtilsControlRig.TraverseHierarchy /Game/Animation/ControlRig/BasicControls_CtrlRig event=update")
30   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Provide one path name to an instance of a control rig.")
31   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Optionally provide the event name (%ls, %ls or %ls).", *BeginExecuteEventName.ToString(), *PrepareForExecuteEventName.ToString(), *InverseExecuteEventName.ToString())
32   Завершает вызов без значения
35 Объявляет — TArray<FString> ObjectPathNames;
36 Объявляет — FName EventName = BeginExecuteEventName;
37 Перебор — for(const FString& InParam : InParams)
39   Объявляет — static const FString ObjectPathToken = TEXT("path");
40   Объявляет — static const FString EventPathToken = TEXT("event");
41   Объявляет — FString Token = ObjectPathToken;
42   Объявляет — FString Content = InParam;
44   Если (InParam.Contains(TEXT("=")))
46     Объявляет — const int32 Pos = InParam.Find(TEXT("="));
47     Записывает в Token значение InParam.Left(Pos)
48     Записывает в Content значение InParam.Mid(Pos+1)
49     Вызывает Token.TrimStartAndEndInline()
50     Вызывает Token.ToLowerInline()
51     Вызывает Content.TrimStartAndEndInline()
54   Если (Token == ObjectPathToken)
56     Вызывает ObjectPathNames.Add(Content)
58   Иначе
58     Если (Token == EventPathToken)
60       Записывает в EventName значение *Content
64 Объявляет — TArray<URigHierarchy*> Hierarchies;
65 Перебор — for(const FString& ObjectPathName : ObjectPathNames)
67   Если (UObject* Object = FindObject<UObject>(nullptr, *ObjectPathName, EFindObjectFlags::None))
69     Если (UControlRig* CR = Cast<UControlRig>(Object))
71       Вызывает Hierarchies.Add(CR->GetHierarchy())
73     Иначе
73       Если (URigHierarchy* Hierarchy = Cast<URigHierarchy>(Object))
75         Вызывает Hierarchies.Add(Hierarchy)
77       Иначе
79         Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Object is not a hierarchy / nor a Control Rig / or short name was provided: '%ls'", *ObjectPathName)
80         Завершает вызов без значения
83   Иначе
85     Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Object with pathname '%ls' not found.", *ObjectPathName)
86     Завершает вызов без значения
90 Если (Hierarchies.Num() == 0)
92   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "No hierarchy found.")
93   Завершает вызов без значения
96 Объявляет — const FString DotGraphContent = FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph(Hierarchies[0], EventName);
97 Вызывает FPlatformApplicationMisc::ClipboardCopy(*DotGraphContent)
98 Вызывает UE_LOGF(LogVisualGraphUtils, Display, "The content has been copied to the clipboard.")
```

<a id="sym-43627"></a>

## FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigVisualGraphUtils.cpp, строка 104 · function

```
FString FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph(URigHierarchy * InHierarchy,const FName & InEventName)
```

AST · строки 104–286

```
106 Вызывает check(InHierarchy)
108 Объявляет — FVisualGraph Graph(TEXT("Rig"));
110 Операция — struct Local { static FName GetNodeNameForElement(const FRigBaseElement* InElement) { check(InElement); return GetNodeNameForElementIndex(InElement->GetIndex()); } static FName GetNodeNameForElementIndex(int32 InElementIndex) { return *FString::Printf(TEXT("Element_%d"), InElementIndex); } static TArray<int32> VisitParents(const FRigBaseElement* InElement, URigHierarchy* InHierarchy, FVisualGraph& OutGraph) { TArray<int32> Result; FRigBaseElementParentArray Parents = InHierarchy->GetParents(InElement); for(int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++) { const int32 ParentNodeIndex = VisitElement(Parents[ParentIndex], InHierarchy, OutGraph); Result.Add(ParentNodeIndex); } return Result; } static int32 VisitElement(const FRigBaseElement* InElement, URigHierarchy* InHierarchy, FVisualGraph& OutGraph) { if(InElement->GetType() == ERigElementType::Curve) { return INDEX_NONE; } const FName NodeName = GetNodeNameForElement(InElement); int32 NodeIndex = OutGraph.FindNode(NodeName); if(NodeIndex != INDEX_NONE) { return NodeIndex; } EVisualGraphShape Shape = EVisualGraphShape::Ellipse; TOptional<FLinearColor> Color; switch(InElement->GetType()) { case ERigElementType::Bone: { Shape = EVisualGraphShape::Box; if(Cast<FRigBoneElement>(InElement)->BoneType == ERigBoneType::User) { Color = FLinearColor::Green; } break; } case ERigElementType::Null: { Shape = EVisualGraphShape::Diamond; break; } case ERigElementType::Control: { FLinearColor ShapeColor = Cast<FRigControlElement>(InElement)->Settings.ShapeColor; ShapeColor.A = 1.f; Color = ShapeColor; break; } default: { break; } } NodeIndex = OutGraph.AddNode(NodeName, InElement->GetFName(), Color, Shape); if(NodeIndex != INDEX_NONE) { TArray<int32> Parents = VisitParents(InElement, InHierarchy, OutGraph); TArray<FRigElementWeight> Weights = InHierarchy->GetParentWeightArray(InElement); for(int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++) { const int32 ParentNodeIndex = Parents[ParentIndex]; if(ParentNodeIndex != INDEX_NONE) { const TOptional<FLinearColor> EdgeColor; TOptional<EVisualGraphStyle> Style; if(Weights.IsValidIndex(ParentIndex)) { if(Weights[ParentIndex].IsAlmostZero()) { Style = EVisualGraphStyle::Dotted; } } OutGraph.AddEdge( NodeIndex, ParentNodeIndex, EVisualGraphEdgeDirection::SourceToTarget, NAME_None, TOptional<FName>(), EdgeColor, Style); } } } return NodeIndex; } }
220 Вызывает InHierarchy->ForEach([InHierarchy, &Graph](const FRigBaseElement* InElement) { Local::VisitElement(InElement, InHierarchy, Graph); return true; })
226 Ветка препроцессора — #if WITH_EDITOR
228   Если (!InEventName.IsNone())
230     Если (UControlRig* CR = InHierarchy->GetTypedOuter<UControlRig>())
232       Объявляет — const FRigDependenciesProviderForControlRig DependenciesProvider(CR, InEventName);
233       Объявляет — TRigHierarchyDependencyMap Dependencies = DependenciesProvider.GetRigHierarchyDependencies();
235       Перебор — for(const TRigHierarchyDependencyMapPair& Dependency : Dependencies)
237         Если (!Dependency.Key.IsElement())
239           Переходит к следующей итерации — continue;
242         Объявляет — const int32 TargetElementIndex = Dependency.Key.Index;
244         Перебор — for(const FRigHierarchyRecord SourceElementRecord : Dependency.Value)
246           Если (!SourceElementRecord.IsElement())
248             Переходит к следующей итерации — continue;
251           Объявляет — FName EdgeName = *FString::Printf(TEXT("Dependency_%d_%d"), SourceElementRecord.Index, TargetElementIndex);
252           Если (Graph.FindEdge(EdgeName) != INDEX_NONE)
254             Переходит к следующей итерации — continue;
257           Объявляет — const TOptional<FLinearColor> EdgeColor = FLinearColor::Gray;
258           Объявляет — TOptional<EVisualGraphStyle> Style = EVisualGraphStyle::Dashed;
260           Объявляет — const FName SourceNodeName = Local::GetNodeNameForElementIndex(SourceElementRecord.Index);
261           Объявляет — const FName TargetNodeName = Local::GetNodeNameForElementIndex(TargetElementIndex);
262           Объявляет — const int32 SourceNodeIndex = Graph.FindNode(SourceNodeName);
263           Объявляет — const int32 TargetNodeIndex = Graph.FindNode(TargetNodeName);
265           Если (SourceNodeIndex == INDEX_NONE || TargetNodeIndex == INDEX_NONE)
267             Переходит к следующей итерации — continue;
270           Вызывает Graph.AddEdge( TargetNodeIndex, SourceNodeIndex, EVisualGraphEdgeDirection::SourceToTarget, EdgeName, TOptional<FName>(), EdgeColor, Style)
285 Возвращает Graph.DumpDot()
```

<a id="sym-43628"></a>

## FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::Local::GetNodeNameForElement

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigVisualGraphUtils.cpp, строка 112 · function

```
FName FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::Local::GetNodeNameForElement(const FRigBaseElement * InElement)
```

AST · строки 112–116

```
114 Вызывает check(InElement)
115 Возвращает GetNodeNameForElementIndex(InElement->GetIndex())
```

<a id="sym-43629"></a>

## FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::Local::GetNodeNameForElementIndex

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigVisualGraphUtils.cpp, строка 118 · function

```
FName FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::Local::GetNodeNameForElementIndex(int32 InElementIndex)
```

AST · строки 118–121

```
120 Возвращает *FString::Printf(TEXT("Element_%d"), InElementIndex)
```

<a id="sym-43630"></a>

## FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::Local::VisitParents

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigVisualGraphUtils.cpp, строка 123 · function

```
TArray<int32> FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::Local::VisitParents(const FRigBaseElement * InElement,URigHierarchy * InHierarchy,FVisualGraph & OutGraph)
```

AST · строки 123–135

```
125 Объявляет — TArray<int32> Result;
126 Объявляет — FRigBaseElementParentArray Parents = InHierarchy->GetParents(InElement);
128 Цикл — for(int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
130   Объявляет — const int32 ParentNodeIndex = VisitElement(Parents[ParentIndex], InHierarchy, OutGraph);
131   Вызывает Result.Add(ParentNodeIndex)
134 Возвращает Result
```

<a id="sym-43631"></a>

## FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::Local::VisitElement

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigVisualGraphUtils.cpp, строка 137 · function

```
int32 FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::Local::VisitElement(const FRigBaseElement * InElement,URigHierarchy * InHierarchy,FVisualGraph & OutGraph)
```

AST · строки 137–217

```
139 Если (InElement->GetType() == ERigElementType::Curve)
141   Возвращает INDEX_NONE
144 Объявляет — const FName NodeName = GetNodeNameForElement(InElement);
145 Объявляет — int32 NodeIndex = OutGraph.FindNode(NodeName);
146 Если (NodeIndex != INDEX_NONE)
148   Возвращает NodeIndex
151 Объявляет — EVisualGraphShape Shape = EVisualGraphShape::Ellipse;
152 Объявляет — TOptional<FLinearColor> Color;
154 Выбор ветви — switch(InElement->GetType())
156   Ветка ERigElementType::Bone
158     Записывает в Shape значение EVisualGraphShape::Box
160     Если (Cast<FRigBoneElement>(InElement)->BoneType == ERigBoneType::User)
162       Записывает в Color значение FLinearColor::Green
164     Выходит из ближайшего цикла или switch — break;
166   Ветка ERigElementType::Null
168     Записывает в Shape значение EVisualGraphShape::Diamond
169     Выходит из ближайшего цикла или switch — break;
171   Ветка ERigElementType::Control
173     Объявляет — FLinearColor ShapeColor = Cast<FRigControlElement>(InElement)->Settings.ShapeColor;
174     Записывает в ShapeColor.A значение 1.f
175     Записывает в Color значение ShapeColor
176     Выходит из ближайшего цикла или switch — break;
178   Ветка default
180     Выходит из ближайшего цикла или switch — break;
184 Записывает в NodeIndex значение OutGraph.AddNode(NodeName, InElement->GetFName(), Color, Shape)
186 Если (NodeIndex != INDEX_NONE)
188   Объявляет — TArray<int32> Parents = VisitParents(InElement, InHierarchy, OutGraph);
189   Объявляет — TArray<FRigElementWeight> Weights = InHierarchy->GetParentWeightArray(InElement);
190   Цикл — for(int32 ParentIndex = 0; ParentIndex < Parents.Num(); ParentIndex++)
192     Объявляет — const int32 ParentNodeIndex = Parents[ParentIndex];
193     Если (ParentNodeIndex != INDEX_NONE)
195       Объявляет — const TOptional<FLinearColor> EdgeColor;
196       Объявляет — TOptional<EVisualGraphStyle> Style;
197       Если (Weights.IsValidIndex(ParentIndex))
199         Если (Weights[ParentIndex].IsAlmostZero())
201           Записывает в Style значение EVisualGraphStyle::Dotted
204       Вызывает OutGraph.AddEdge( NodeIndex, ParentNodeIndex, EVisualGraphEdgeDirection::SourceToTarget, NAME_None, TOptional<FName>(), EdgeColor, Style)
216 Возвращает NodeIndex
```

<a id="sym-43632"></a>

## FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::__anond42351a40202

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/ControlRigVisualGraphUtils.cpp, строка 221 · function

```
FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph::__anond42351a40202(const FRigBaseElement* InElement)
```

Лямбда AST · строки 221–224

```
220 Захват лямбды — [InHierarchy, &Graph]
222 Вызывает Local::VisitElement(InElement, InHierarchy, Graph)
223 Возвращает true
```

<a id="sym-43633"></a>

## UControlRigGraph::UControlRigGraph

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 13 · function

```
UControlRigGraph::UControlRigGraph()
```

AST · строки 13–19

```
15 Записывает в bSuspendModelNotifications значение false
16 Записывает в bIsTemporaryGraphForCopyPaste значение false
17 Записывает в LastHierarchyTopologyVersion значение INDEX_NONE
18 Записывает в bIsFunctionDefinition значение false
```

<a id="sym-43634"></a>

## UControlRigGraph::InitializeFromAsset

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 21 · function

```
void UControlRigGraph::InitializeFromAsset(FRigVMEditorAssetInterfacePtr InAsset)
```

AST с фрагментами · строки 21–39

```
23 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
25 Вызывает Super::InitializeFromAsset(InAsset)
27 Объявляет — const FControlRigAssetInterfacePtr ControlRigBlueprint(InAsset->GetObject());
28 Объявляет — URigHierarchy* Hierarchy = ControlRigBlueprint->GetHierarchy();
30 Если (UControlRig* ControlRig = Cast<UControlRig>(InAsset->GetObjectBeingDebugged()))
32   Записывает в Hierarchy значение ControlRig->GetHierarchy()
35 Если (Hierarchy)
37   Вызывает CacheNameLists(Hierarchy, &ControlRigBlueprint->GetDrawContainer(), ControlRigBlueprint->GetShapeLibraries())
```

<a id="sym-43635"></a>

## UControlRigGraph::GetNameListForWidget

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 45 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetNameListForWidget(const FString & InWidgetName) const
```

AST · строки 45–64

```
47 Если (InWidgetName == TEXT("BoneName"))
49   Возвращает GetBoneNameList()
51 Если (InWidgetName == TEXT("ControlName"))
53   Возвращает GetControlNameListWithoutAnimationChannels()
55 Если (InWidgetName == TEXT("SpaceName"))
57   Возвращает GetNullNameList()
59 Если (InWidgetName == TEXT("CurveName"))
61   Возвращает GetCurveNameList()
63 Возвращает nullptr
```

<a id="sym-43636"></a>

## UControlRigGraph::CacheNameLists

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 66 · function

```
void UControlRigGraph::CacheNameLists(URigHierarchy * InHierarchy,const FRigVMDrawContainer * DrawContainer,TArray<TSoftObjectPtr<UControlRigShapeLibrary>> ShapeLibraries)
```

AST · строки 66–156

```
68 Если (UControlRigGraph* OuterGraph = Cast<UControlRigGraph>(GetOuter()))
70   Завершает вызов без значения
73 Вызывает check(InHierarchy)
74 Вызывает check(DrawContainer)
76 Объявляет — UControlRig* ControlRig = InHierarchy->GetTypedOuter<UControlRig>();
78 Если (LastHierarchyTopologyVersion != InHierarchy->GetTopologyVersion())
80   Вызывает ElementNameLists.FindOrAdd(ERigElementType::All)
81   Вызывает ElementNameLists.FindOrAdd(ERigElementType::Bone)
82   Вызывает ElementNameLists.FindOrAdd(ERigElementType::Null)
83   Вызывает ElementNameLists.FindOrAdd(ERigElementType::Control)
84   Вызывает ElementNameLists.FindOrAdd(ERigElementType::Curve)
85   Вызывает ElementNameLists.FindOrAdd(ERigElementType::Physics)
86   Вызывает ElementNameLists.FindOrAdd(ERigElementType::Reference)
87   Вызывает ElementNameLists.FindOrAdd(ERigElementType::Connector)
88   Вызывает ElementNameLists.FindOrAdd(ERigElementType::Socket)
90   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& AllNameList = ElementNameLists.FindChecked(ERigElementType::All);
91   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& BoneNameList = ElementNameLists.FindChecked(ERigElementType::Bone);
92   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& NullNameList = ElementNameLists.FindChecked(ERigElementType::Null);
93   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& ControlNameList = ElementNameLists.FindChecked(ERigElementType::Control);
94   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& CurveNameList = ElementNameLists.FindChecked(ERigElementType::Curve);
95   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& PhysicsNameList = ElementNameLists.FindChecked(ERigElementType::Physics);
96   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& ReferenceNameList = ElementNameLists.FindChecked(ERigElementType::Reference);
97   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& ConnectorNameList = ElementNameLists.FindChecked(ERigElementType::Connector);
98   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& SocketNameList = ElementNameLists.FindChecked(ERigElementType::Socket);
100   Вызывает CacheNameListForHierarchy<FRigBaseElement>(ControlRig, InHierarchy, AllNameList, false)
101   Вызывает CacheNameListForHierarchy<FRigBoneElement>(ControlRig, InHierarchy, BoneNameList, false)
102   Вызывает CacheNameListForHierarchy<FRigNullElement>(ControlRig, InHierarchy, NullNameList, false)
103   Вызывает CacheNameListForHierarchy<FRigControlElement>(ControlRig, InHierarchy, ControlNameList, false)
104   Вызывает CacheNameListForHierarchy<FRigControlElement>(ControlRig, InHierarchy, ControlNameListWithoutAnimationChannels, true)
105   Вызывает CacheNameListForHierarchy<FRigCurveElement>(ControlRig, InHierarchy, CurveNameList, false)
106   Вызывает CacheNameListForHierarchy<FRigReferenceElement>(ControlRig, InHierarchy, ReferenceNameList, false)
107   Вызывает CacheNameListForHierarchy<FRigConnectorElement>(ControlRig, InHierarchy, ConnectorNameList, false)
108   Вызывает CacheNameListForHierarchy<FRigSocketElement>(ControlRig, InHierarchy, SocketNameList, false)
110   Записывает в LastHierarchyTopologyVersion значение InHierarchy->GetTopologyVersion()
112 Вызывает CacheNameList<FRigVMDrawContainer>(*DrawContainer, DrawingNameList)
115 Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>>& ConnectorNameList = ElementNameLists.FindChecked(ERigElementType::Connector);
116 Вызывает CacheNameListForHierarchy<FRigConnectorElement>(ControlRig, InHierarchy, ConnectorNameList, false)
118 Вызывает ShapeNameList.Reset()
119 Вызывает ShapeNameList.Add(MakeShared<FRigVMStringWithTag>(FName(NAME_None).ToString()))
121 Объявляет — TMap<FString, FString> LibraryNameMap;
122 Если (ControlRig)
124   Записывает в LibraryNameMap значение ControlRig->ShapeLibraryNameMap
127 Перебор — for(const TSoftObjectPtr<UControlRigShapeLibrary>& ShapeLibrarySoftPtr : ShapeLibraries)
129   Если (ShapeLibrarySoftPtr.IsNull() || !ShapeLibrarySoftPtr.IsValid())
131     Операция — (void)ShapeLibrarySoftPtr.LoadSynchronous()
134   Объявляет — UControlRigShapeLibrary* ShapeLibrary = ShapeLibrarySoftPtr.Get();
135   Если (!ShapeLibrary)
137     Переходит к следующей итерации — continue;
140   Объявляет — const bool bUseNameSpace = ShapeLibraries.Num() > 1;
141   Объявляет — auto AddShapeDefinition = [&ShapeNameListRef = ShapeNameList, ShapeLibrary, bUseNameSpace, &LibraryNameMap](const FControlRigShapeDefinition& ShapeDefinition) { if (!ShapeDefinition.ShapeProxy.IsNull()) { const FString ShapeName = UControlRigShapeLibrary::GetShapeName(ShapeLibrary, bUseNameSpace, LibraryNameMap, ShapeDefinition); ShapeNameListRef.Add(MakeShared<FRigVMStringWithTag>(ShapeName)); } };
150   Вызывает AddShapeDefinition(ShapeLibrary->DefaultShape)
151   Перебор — for (const FControlRigShapeDefinition& Shape : ShapeLibrary->Shapes)
153     Вызывает AddShapeDefinition(Shape)
```

<a id="sym-43637"></a>

## UControlRigGraph::CacheNameLists::__anonc5e061600102

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 142 · function

```
UControlRigGraph::CacheNameLists::__anonc5e061600102(const FControlRigShapeDefinition& ShapeDefinition)
```

Лямбда AST · строки 142–148

```
141 Захват лямбды — [&ShapeNameListRef = ShapeNameList, ShapeLibrary, bUseNameSpace, &LibraryNameMap]
143 Если (!ShapeDefinition.ShapeProxy.IsNull())
145   Объявляет — const FString ShapeName = UControlRigShapeLibrary::GetShapeName(ShapeLibrary, bUseNameSpace, LibraryNameMap, ShapeDefinition);
146   Вызывает ShapeNameListRef.Add(MakeShared<FRigVMStringWithTag>(ShapeName))
```

<a id="sym-43638"></a>

## UControlRigGraph::GetElementNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 158 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetElementNameList(ERigElementType InElementType) const
```

AST · строки 158–188

```
160 Если (UControlRigGraph* OuterGraph = Cast<UControlRigGraph>(GetOuter()))
162   Возвращает OuterGraph->GetElementNameList(InElementType)
165 Если (InElementType == ERigElementType::None)
167   Возвращает &EmptyElementNameList
170 Если (!ElementNameLists.Contains(InElementType))
172   Объявляет — const FControlRigAssetInterfacePtr Blueprint(GetAsset().GetObject());
173   Если (Blueprint == nullptr)
175     Возвращает &EmptyElementNameList
178   Объявляет — UControlRigGraph* MutableThis = (UControlRigGraph*)this;
179   Объявляет — URigHierarchy* Hierarchy = Blueprint->GetHierarchy();
180   Если (UControlRig* ControlRig = Cast<UControlRig>(Blueprint->GetObjectBeingDebugged()))
182     Записывает в Hierarchy значение ControlRig->GetHierarchy()
185   Вызывает MutableThis->CacheNameLists(Hierarchy, &Blueprint->GetDrawContainer(), Blueprint->GetShapeLibraries())
187 Возвращает &ElementNameLists.FindChecked(InElementType)
```

<a id="sym-43639"></a>

## UControlRigGraph::GetElementNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 190 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetElementNameList(URigVMPin * InPin) const
```

AST · строки 190–212

```
192 Если (InPin)
194   Если (URigVMPin* ParentPin = InPin->GetParentPin())
196     Если (ParentPin->GetCPPTypeObject() == FRigElementKey::StaticStruct())
198       Если (URigVMPin* TypePin = ParentPin->FindSubPin(TEXT("Type")))
200         Объявляет — FString DefaultValue = TypePin->GetDefaultValue();
201         Если (!DefaultValue.IsEmpty())
203           Объявляет — ERigElementType Type = (ERigElementType)StaticEnum<ERigElementType>()->GetValueByNameString(DefaultValue);
204           Возвращает GetElementNameList(Type)
211 Возвращает GetBoneNameList(nullptr)
```

<a id="sym-43640"></a>

## UControlRigGraph::GetSelectedElementsNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 214 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> UControlRigGraph::GetSelectedElementsNameList() const
```

AST · строки 214–237

```
216 Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>> Result;
217 Если (UControlRigGraph* OuterGraph = Cast<UControlRigGraph>(GetOuter()))
219   Возвращает OuterGraph->GetSelectedElementsNameList()
222 Объявляет — const FControlRigAssetInterfacePtr Blueprint = GetAsset()->GetObject();
223 Если (Blueprint == nullptr)
225   Возвращает Result
228 Объявляет — TArray<FRigElementKey> Keys = Blueprint->GetHierarchy()->GetSelectedKeys();
229 Перебор — for (const FRigElementKey& Key : Keys)
231   Объявляет — FString ValueStr;
232   Вызывает FRigElementKey::StaticStruct()->ExportText(ValueStr, &Key, nullptr, nullptr, PPF_None, nullptr)
233   Вызывает Result.Add(MakeShared<FRigVMStringWithTag>(ValueStr))
236 Возвращает Result
```

<a id="sym-43641"></a>

## UControlRigGraph::GetDrawingNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 239 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetDrawingNameList(URigVMPin * InPin) const
```

AST · строки 239–246

```
241 Если (UControlRigGraph* OuterGraph = Cast<UControlRigGraph>(GetOuter()))
243   Возвращает OuterGraph->GetDrawingNameList(InPin)
245 Возвращает &DrawingNameList
```

<a id="sym-43642"></a>

## UControlRigGraph::GetShapeNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 248 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetShapeNameList(URigVMPin * InPin) const
```

AST · строки 248–255

```
250 Если (UControlRigGraph* OuterGraph = Cast<UControlRigGraph>(GetOuter()))
252   Возвращает OuterGraph->GetShapeNameList(InPin)
254 Возвращает &ShapeNameList
```

<a id="sym-43643"></a>

## UControlRigGraph::HandleGetSelectedClicked

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 257 · function

```
FReply UControlRigGraph::HandleGetSelectedClicked(URigVMEdGraph * InEdGraph,URigVMPin * InPin,FString InDefaultValue)
```

AST · строки 257–310

```
259 Объявляет — FControlRigAssetInterfacePtr RigVMBlueprint = InEdGraph->GetAsset()->GetObject();
260 Если (InPin->GetCustomWidgetName() == TEXT("ElementName"))
262   Если (URigVMPin* ParentPin = InPin->GetParentPin())
264     Вызывает InEdGraph->GetController()->SetPinDefaultValue(ParentPin->GetPinPath(), InDefaultValue, true, true, false, true)
265     Возвращает FReply::Handled()
269 Иначе
269   Если (InPin->GetCustomWidgetName() == TEXT("BoneName"))
271     Объявляет — URigHierarchy* Hierarchy = RigVMBlueprint->GetHierarchy();
272     Объявляет — TArray<FRigElementKey> Keys = Hierarchy->GetSelectedKeys();
273     Объявляет — FRigBaseElement* Element = Hierarchy->FindChecked(Keys[0]);
274     Если (Element->GetType() == ERigElementType::Bone)
276       Вызывает InEdGraph->GetController()->SetPinDefaultValue(InPin->GetPinPath(), Keys[0].Name.ToString(), true, true, false, true)
277       Возвращает FReply::Handled()
284   Иначе
284     Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(InPin->GetNode()))
286       Объявляет — const int32 LastIndex = StaticEnum<ERigElementType>()->GetIndexByName(TEXT("Last"));
287       Объявляет — const FString UnitName = UnitNode->GetScriptStruct()->GetStructCPPName();
288       Цикл — for(int32 EnumIndex = 0; EnumIndex < LastIndex; EnumIndex++)
290         Объявляет — const FString EnumDisplayName = StaticEnum<ERigElementType>()->GetDisplayNameTextByIndex(EnumIndex).ToString();
291         Если (UnitName.Contains(EnumDisplayName))
293           Объявляет — const ERigElementType ElementType = (ERigElementType)StaticEnum<ERigElementType>()->GetValueByIndex(EnumIndex);
295           Объявляет — FRigElementKey Key;
296           Вызывает FRigElementKey::StaticStruct()->ImportText(*InDefaultValue, &Key, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true)
297           Если (Key.IsValid())
299             Если (Key.Type == ElementType)
301               Вызывает InEdGraph->GetController()->SetPinDefaultValue(InPin->GetPinPath(), Key.Name.ToString(), true, true, false, true)
302               Возвращает FReply::Handled()
305           Выходит из ближайшего цикла или switch — break;
309 Возвращает FReply::Unhandled()
```

<a id="sym-43644"></a>

## UControlRigGraph::HandleBrowseClicked

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 312 · function

```
FReply UControlRigGraph::HandleBrowseClicked(URigVMEdGraph * InEdGraph,URigVMPin * InPin,FString InDefaultValue)
```

AST · строки 312–361

```
314 Объявляет — FControlRigAssetInterfacePtr RigVMBlueprint = InEdGraph->GetAsset()->GetObject();
315 Объявляет — URigVMPin* KeyPin = InPin->GetParentPin();
316 Если (KeyPin && KeyPin->GetCPPTypeObject() == FRigElementKey::StaticStruct())
319   Объявляет — FString DefaultValue = InPin->GetParentPin()->GetDefaultValue();
320   Если (!DefaultValue.IsEmpty())
322     Объявляет — FRigElementKey Key;
323     Вызывает FRigElementKey::StaticStruct()->ImportText(*DefaultValue, &Key, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true)
324     Если (Key.IsValid())
326       Вызывает RigVMBlueprint->GetHierarchyController()->SetSelection({Key})
330 Иначе
330   Если (InPin->GetCustomWidgetName() == TEXT("BoneName"))
333     Объявляет — const FString DefaultValue = InPin->GetDefaultValue();
334     Объявляет — FRigElementKey Key(*DefaultValue, ERigElementType::Bone);
335     Вызывает RigVMBlueprint->GetHierarchyController()->SetSelection({Key})
337   Иначе
342     Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(InPin->GetNode()))
344       Объявляет — const int32 LastIndex = StaticEnum<ERigElementType>()->GetIndexByName(TEXT("Last"));
345       Объявляет — const FString UnitName = UnitNode->GetScriptStruct()->GetStructCPPName();
346       Цикл — for(int32 EnumIndex = 0; EnumIndex < LastIndex; EnumIndex++)
348         Объявляет — const FString EnumDisplayName = StaticEnum<ERigElementType>()->GetDisplayNameTextByIndex(EnumIndex).ToString();
349         Если (UnitName.Contains(EnumDisplayName))
351           Объявляет — const FString DefaultValue = InPin->GetDefaultValue();
352           Объявляет — const ERigElementType ElementType = (ERigElementType)StaticEnum<ERigElementType>()->GetValueByIndex(EnumIndex);
353           Объявляет — FRigElementKey Key(*DefaultValue, ElementType);
354           Вызывает RigVMBlueprint->GetHierarchyController()->SetSelection({Key})
355           Выходит из ближайшего цикла или switch — break;
360 Возвращает FReply::Handled()
```

<a id="sym-43645"></a>

## UControlRigGraph::HandleModifiedEvent_Internal

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 365 · function

```
bool UControlRigGraph::HandleModifiedEvent_Internal(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST с фрагментами · строки 365–405

```
367 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
369 Если (!Super::HandleModifiedEvent_Internal(InNotifType, InGraph, InSubject))
371   Возвращает false
374 Выбор ветви — switch (InNotifType)
376   Ветка ERigVMGraphNotifType::PinDefaultValueChanged
378     Если (URigVMPin* ModelPin = Cast<URigVMPin>(InSubject))
380       Если (UControlRigGraphNode* RigNode = Cast<UControlRigGraphNode>(FindNodeForModelNodeName(ModelPin->GetNode()->GetFName())))
382         Если (Cast<URigVMUnitNode>(ModelPin->GetNode()))
385           Если (RigNode->GetAllPins().ContainsByPredicate([](UEdGraphPin* Pin) -> bool { return Pin->PinType.PinSubCategoryObject == FRigElementKey::StaticStruct(); }))
391             Вызывает RigNode->SynchronizeGraphPinValueWithModelPin(ModelPin)
396     Выходит из ближайшего цикла или switch — break;
398   Ветка default
400     Выходит из ближайшего цикла или switch — break;
404 Возвращает true
```

<a id="sym-43646"></a>

## UControlRigGraph::HandleModifiedEvent_Internal::__anonc5e061600202

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraph.cpp, строка 386 · function

```
bool UControlRigGraph::HandleModifiedEvent_Internal::__anonc5e061600202(UEdGraphPin* Pin)
```

Лямбда AST · строки 386–388

```
385 Захват лямбды — []
387 Возвращает Pin->PinType.PinSubCategoryObject == FRigElementKey::StaticStruct()
```

<a id="sym-43647"></a>

## UControlRigGraphNode::UControlRigGraphNode

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraphNode.cpp, строка 15 · function

```
UControlRigGraphNode::UControlRigGraphNode()
```

AST · строки 15–18

```
16 Инициализирует — : URigVMEdGraphNode()
17 Пустое тело функции.
```

<a id="sym-43648"></a>

## UControlRigGraphNode::AddPinSearchMetaDataInfo

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraphNode.cpp, строка 23 · function

```
void UControlRigGraphNode::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<FSearchTagDataPair> & OutTaggedMetaData) const
```

AST с фрагментами · строки 23–57

```
25 Вызывает Super::AddPinSearchMetaDataInfo(Pin, OutTaggedMetaData)
26 Операция — #else
27 Вложенное определение — void UControlRigGraphNode::AddRigVMPinSearchMetaDataInfo(const UEdGraphPin* Pin, TArray<UBlueprintExtension::FSearchTagDataPair>& OutTaggedMetaData) const
```

<a id="sym-43649"></a>

## UControlRigGraphSchema::UControlRigGraphSchema

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraphSchema.cpp, строка 19 · function

```
UControlRigGraphSchema::UControlRigGraphSchema()
```

AST · строки 19–22

```
21 Записывает в EditorSettingsClass значение UControlRigEditorSettings::StaticClass()
```

<a id="sym-43650"></a>

## UControlRigGraphSchema::GetPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraphSchema.cpp, строка 24 · function

```
FLinearColor UControlRigGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 24–49

```
26 Объявляет — const FName& TypeName = PinType.PinCategory;
27 Если (TypeName == UEdGraphSchema_K2::PC_Struct)
29   Если (UStruct* Struct = Cast<UStruct>(PinType.PinSubCategoryObject))
31     Если (Struct == FRigElementKey::StaticStruct() || Struct == FRigElementKeyCollection::StaticStruct())
33       Возвращает FLinearColor(0.0f, 0.6588f, 0.9490f)
36     Если (Struct == FRigComponentKey::StaticStruct())
38       Возвращает FLinearColor(0.0f, 0.6588f * 0.7f, 0.9490f * 0.7f)
41     Если (Struct == FRigPose::StaticStruct())
43       Возвращает FLinearColor(0.0f, 0.3588f, 0.5490f)
48 Возвращает Super::GetPinTypeColor(PinType)
```

<a id="sym-43651"></a>

## UControlRigGraphSchema::IsRigVMDefaultEvent

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Private/Graph/ControlRigGraphSchema.cpp, строка 51 · function

```
bool UControlRigGraphSchema::IsRigVMDefaultEvent(const FName & InEventName) const
```

AST · строки 51–66

```
53 Если (Super::IsRigVMDefaultEvent(InEventName))
55   Возвращает true
58 Возвращает InEventName == FRigUnit_BeginExecution::EventName || InEventName == FRigUnit_PreBeginExecution::EventName || InEventName == FRigUnit_PostBeginExecution::EventName || InEventName == FRigUnit_InverseExecution::EventName || InEventName == FRigUnit_PrepareForExecution::EventName || InEventName == FRigUnit_PostPrepareForExecution::EventName || InEventName == FRigUnit_InteractionExecution::EventName || InEventName == FRigUnit_ConnectorExecution::EventName
```

<a id="sym-43652"></a>

## UAnimGraphNode_ControlRig::Serialize

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 22 · prototype

```
void UAnimGraphNode_ControlRig::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0044.md#sym-43381)

Комментарий исходника

```
UObject interface
```

<a id="sym-43653"></a>

## UAnimGraphNode_ControlRig::CustomizeDetails

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 25 · prototype

```
void UAnimGraphNode_ControlRig::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0044.md#sym-43382)

<a id="sym-43654"></a>

## UAnimGraphNode_ControlRig::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 26 · prototype

```
void UAnimGraphNode_ControlRig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0044.md#sym-43383)

<a id="sym-43655"></a>

## UAnimGraphNode_ControlRig::PostReconstructNode

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 27 · prototype

```
void UAnimGraphNode_ControlRig::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0044.md#sym-43384)

<a id="sym-43656"></a>

## UAnimGraphNode_ControlRig::PreloadRequiredAssets

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 28 · prototype

```
void UAnimGraphNode_ControlRig::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0044.md#sym-43385)

<a id="sym-43657"></a>

## UAnimGraphNode_ControlRig::GetJumpTargetForDoubleClick

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 29 · prototype

```
UObject * UAnimGraphNode_ControlRig::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43387)

<a id="sym-43658"></a>

## UAnimGraphNode_ControlRig::GetTargetSkeletonStruct

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 30 · prototype

```
UStruct * UAnimGraphNode_ControlRig::GetTargetSkeletonStruct() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43388)

<a id="sym-43659"></a>

## UAnimGraphNode_ControlRig::GetTargetStruct

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 31 · prototype

```
UStruct * UAnimGraphNode_ControlRig::GetTargetStruct() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43389)

<a id="sym-43660"></a>

## UAnimGraphNode_ControlRig::GetTargetAssetReference

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 32 · prototype

```
FControlRigAssetStrongReference UAnimGraphNode_ControlRig::GetTargetAssetReference() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43390)

<a id="sym-43661"></a>

## UAnimGraphNode_ControlRig::GetNodeTitle

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 36 · prototype

```
FText UAnimGraphNode_ControlRig::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43376)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-43662"></a>

## UAnimGraphNode_ControlRig::CustomizePinData

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 37 · prototype

```
void UAnimGraphNode_ControlRig::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43391)

<a id="sym-43663"></a>

## UAnimGraphNode_ControlRig::GetTooltipText

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 38 · prototype

```
FText UAnimGraphNode_ControlRig::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43377)

<a id="sym-43664"></a>

## UAnimGraphNode_ControlRig::GetCustomPropertyNode

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 40 · function

```
FAnimNode_CustomProperty * UAnimGraphNode_ControlRig::GetCustomPropertyNode()
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 40–40

```
40 Возвращает &Node
```

<a id="sym-43665"></a>

## UAnimGraphNode_ControlRig::GetCustomPropertyNode

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 41 · function

```
const FAnimNode_CustomProperty * UAnimGraphNode_ControlRig::GetCustomPropertyNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 41–41

```
41 Возвращает &Node
```

<a id="sym-43666"></a>

## UAnimGraphNode_ControlRig::CreateCustomPins

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 43 · prototype

```
void UAnimGraphNode_ControlRig::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

[Разбор связанной реализации](symbols-0044.md#sym-43378)

<a id="sym-43667"></a>

## UAnimGraphNode_ControlRig::ValidateAnimNodeDuringCompilation

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 44 · prototype

```
void UAnimGraphNode_ControlRig::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0044.md#sym-43380)

<a id="sym-43668"></a>

## UAnimGraphNode_ControlRig::OnPropertyExposeCheckboxChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 46 · prototype

```
void UAnimGraphNode_ControlRig::OnPropertyExposeCheckboxChanged(ECheckBoxState NewState,FName PropertyName)
```

[Разбор связанной реализации](symbols-0044.md#sym-43392)

<a id="sym-43669"></a>

## UAnimGraphNode_ControlRig::OnVariableMappingChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 47 · prototype

```
void UAnimGraphNode_ControlRig::OnVariableMappingChanged(const FName & PathName,const FName & Curve,bool bInput)
```

[Разбор связанной реализации](symbols-0044.md#sym-43393)

<a id="sym-43670"></a>

## UAnimGraphNode_ControlRig::GetTargetSkeleton

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/AnimGraphNode_ControlRig.h, строка 49 · prototype

```
USkeleton * UAnimGraphNode_ControlRig::GetTargetSkeleton() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43394)

<a id="sym-43671"></a>

## FControlRigBlueprintCompiler::CanCompile

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintCompiler.h, строка 13 · prototype

```
UE_API bool FControlRigBlueprintCompiler::CanCompile(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0044.md#sym-43395)

Комментарий исходника

```
IBlueprintCompiler interface
```

<a id="sym-43672"></a>

## FControlRigBlueprintCompiler::Compile

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintCompiler.h, строка 14 · prototype

```
UE_API void FControlRigBlueprintCompiler::Compile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions,FCompilerResultsLog & Results)
```

[Разбор связанной реализации](symbols-0044.md#sym-43396)

<a id="sym-43673"></a>

## FControlRigBlueprintCompilerContext::FControlRigBlueprintCompilerContext

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintCompiler.h, строка 20 · function

```
FControlRigBlueprintCompilerContext::FControlRigBlueprintCompilerContext(UBlueprint * SourceSketch,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

AST · строки 20–23

```
21 Инициализирует — : FRigVMBlueprintCompilerContext(SourceSketch, InMessageLog, InCompilerOptions)
22 Пустое тело функции.
```

<a id="sym-43674"></a>

## FControlRigBlueprintCompilerContext::SpawnNewClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintCompiler.h, строка 26 · prototype

```
UE_API void FControlRigBlueprintCompilerContext::SpawnNewClass(const FString & NewClassName)
```

[Разбор связанной реализации](symbols-0044.md#sym-43397)

Комментарий исходника

```
FKismetCompilerContext interface
```

<a id="sym-43675"></a>

## FControlRigBlueprintCompilerContext::CopyTermDefaultsToDefaultObject

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintCompiler.h, строка 27 · prototype

```
UE_API void FControlRigBlueprintCompilerContext::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

[Разбор связанной реализации](symbols-0044.md#sym-43398)

<a id="sym-43676"></a>

## UControlRigBlueprint::UControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 39 · prototype

```
UControlRigBlueprint::UControlRigBlueprint()
```

[Разбор связанной реализации](symbols-0044.md#sym-43400)

<a id="sym-43677"></a>

## UControlRigBlueprint::GetRigVMAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 42 · function

```
FRigVMEditorAssetInterfacePtr UControlRigBlueprint::GetRigVMAssetInterface()
```

Возвращает результат FRigVMEditorAssetInterfacePtr с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FRigVMEditorAssetInterfacePtr(this)
```

<a id="sym-43678"></a>

## UControlRigBlueprint::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 43 · function

```
FModularRigModel & UControlRigBlueprint::GetModularRigModel()
```

Границы Ctags · строки 43–43

```
43 Возвращает ModularRigModel
```

<a id="sym-43679"></a>

## UControlRigBlueprint::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 44 · function

```
URigHierarchy * UControlRigBlueprint::GetHierarchy() const
```

AST · строки 44–44

```
44 Возвращает Hierarchy
```

<a id="sym-43680"></a>

## UControlRigBlueprint::GetPreviewSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 45 · function

```
TSoftObjectPtr<USkeletalMesh> UControlRigBlueprint::GetPreviewSkeletalMesh() const
```

AST · строки 45–45

```
45 Возвращает PreviewSkeletalMesh
```

<a id="sym-43681"></a>

## UControlRigBlueprint::GetAllowMultipleInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 46 · function

```
bool & UControlRigBlueprint::GetAllowMultipleInstances()
```

Границы Ctags · строки 46–46

```
46 Возвращает bAllowMultipleInstances
```

<a id="sym-43682"></a>

## UControlRigBlueprint::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 47 · function

```
TMap<FRigElementKey,FRigElementKeyCollection> & UControlRigBlueprint::GetArrayConnectionMap()
```

Границы Ctags · строки 47–47

```
47 Возвращает ArrayConnectionMap
```

<a id="sym-43683"></a>

## UControlRigBlueprint::SetControlRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 48 · function

```
void UControlRigBlueprint::SetControlRigType(EControlRigType InType)
```

Выполняет присваивание ControlRigType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в ControlRigType значение InType
```

<a id="sym-43684"></a>

## UControlRigBlueprint::GetControlRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 49 · function

```
EControlRigType UControlRigBlueprint::GetControlRigType() const
```

AST · строки 49–49

```
49 Возвращает ControlRigType
```

<a id="sym-43685"></a>

## UControlRigBlueprint::SetCustomThumbnail

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 50 · function

```
void UControlRigBlueprint::SetCustomThumbnail(FString InThumbnail)
```

Выполняет присваивание CustomThumbnail из InThumbnail. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в CustomThumbnail значение InThumbnail
```

<a id="sym-43686"></a>

## UControlRigBlueprint::GetCustomThumbnail

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 51 · function

```
FString UControlRigBlueprint::GetCustomThumbnail() const
```

AST · строки 51–51

```
51 Возвращает CustomThumbnail
```

<a id="sym-43687"></a>

## UControlRigBlueprint::GetDebugBoneRadius

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 52 · function

```
float & UControlRigBlueprint::GetDebugBoneRadius()
```

Границы Ctags · строки 52–52

```
52 Возвращает DebugBoneRadius
```

<a id="sym-43688"></a>

## UControlRigBlueprint::GetExposesAnimatableControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 53 · function

```
bool & UControlRigBlueprint::GetExposesAnimatableControls()
```

Границы Ctags · строки 53–53

```
53 Возвращает bExposesAnimatableControls
```

<a id="sym-43689"></a>

## UControlRigBlueprint::GetHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 54 · function

```
FRigHierarchySettings & UControlRigBlueprint::GetHierarchySettings()
```

Границы Ctags · строки 54–54

```
54 Возвращает HierarchySettings
```

<a id="sym-43690"></a>

## UControlRigBlueprint::GetInfluences

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 55 · function

```
FRigInfluenceMapPerEvent & UControlRigBlueprint::GetInfluences()
```

Границы Ctags · строки 55–55

```
55 Возвращает Influences
```

<a id="sym-43691"></a>

## UControlRigBlueprint::SetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 56 · function

```
void UControlRigBlueprint::SetItemTypeDisplayName(FName InName)
```

Выполняет присваивание ItemTypeDisplayName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в ItemTypeDisplayName значение InName
```

<a id="sym-43692"></a>

## UControlRigBlueprint::GetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 57 · function

```
FName UControlRigBlueprint::GetItemTypeDisplayName() const
```

AST · строки 57–57

```
57 Возвращает ItemTypeDisplayName
```

<a id="sym-43693"></a>

## UControlRigBlueprint::GetModularRigSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 58 · function

```
FModularRigSettings & UControlRigBlueprint::GetModularRigSettings()
```

Границы Ctags · строки 58–58

```
58 Возвращает ModularRigSettings
```

<a id="sym-43694"></a>

## UControlRigBlueprint::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 59 · function

```
FRigModuleSettings & UControlRigBlueprint::GetRigModuleSettings()
```

Границы Ctags · строки 59–59

```
59 Возвращает RigModuleSettings
```

<a id="sym-43695"></a>

## UControlRigBlueprint::GetModuleReferenceData

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 60 · function

```
TArray<FModuleReferenceData> & UControlRigBlueprint::GetModuleReferenceData()
```

Границы Ctags · строки 60–60

```
60 Возвращает ModuleReferenceData
```

<a id="sym-43696"></a>

## UControlRigBlueprint::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 61 · function

```
TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & UControlRigBlueprint::GetShapeLibraries()
```

Границы Ctags · строки 61–61

```
61 Возвращает ShapeLibraries
```

<a id="sym-43697"></a>

## UControlRigBlueprint::GetSourceCurveImport

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 62 · function

```
TSoftObjectPtr<UObject> & UControlRigBlueprint::GetSourceCurveImport()
```

Границы Ctags · строки 62–62

```
62 Возвращает SourceCurveImport
```

<a id="sym-43698"></a>

## UControlRigBlueprint::GetSourceHierarchyImport

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 63 · function

```
TSoftObjectPtr<UObject> & UControlRigBlueprint::GetSourceHierarchyImport()
```

Границы Ctags · строки 63–63

```
63 Возвращает SourceHierarchyImport
```

<a id="sym-43699"></a>

## UControlRigBlueprint::GetSupportsControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 64 · function

```
bool & UControlRigBlueprint::GetSupportsControls()
```

Границы Ctags · строки 64–64

```
64 Возвращает bSupportsControls
```

<a id="sym-43700"></a>

## UControlRigBlueprint::GetSupportsInversion

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 65 · function

```
bool & UControlRigBlueprint::GetSupportsInversion()
```

Границы Ctags · строки 65–65

```
65 Возвращает bSupportsInversion
```

<a id="sym-43701"></a>

## UControlRigBlueprint::GetValidator

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 66 · function

```
TObjectPtr<UControlRigValidator> & UControlRigBlueprint::GetValidator()
```

Границы Ctags · строки 66–66

```
66 Возвращает Validator
```

<a id="sym-43702"></a>

## UControlRigBlueprint::GetDefaultHierarchyOuter

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 67 · function

```
UObject * UControlRigBlueprint::GetDefaultHierarchyOuter()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 67–67

```
67 Возвращает this
```

<a id="sym-43703"></a>

## UControlRigBlueprint::GetRigVMSchemaClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 70 · function

```
UClass * UControlRigBlueprint::GetRigVMSchemaClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMSchemaClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает IControlRigEditorAssetInterface::GetRigVMSchemaClass()
```

<a id="sym-43704"></a>

## UControlRigBlueprint::GetRigVMExecuteContextStruct

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 71 · function

```
UScriptStruct * UControlRigBlueprint::GetRigVMExecuteContextStruct() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMExecuteContextStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает IControlRigEditorAssetInterface::GetRigVMExecuteContextStruct()
```

<a id="sym-43705"></a>

## UControlRigBlueprint::GetRigVMEdGraphClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 72 · function

```
UClass * UControlRigBlueprint::GetRigVMEdGraphClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMEdGraphClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает IControlRigEditorAssetInterface::GetRigVMEdGraphClass()
```

<a id="sym-43706"></a>

## UControlRigBlueprint::GetRigVMEdGraphNodeClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 73 · function

```
UClass * UControlRigBlueprint::GetRigVMEdGraphNodeClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMEdGraphNodeClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает IControlRigEditorAssetInterface::GetRigVMEdGraphNodeClass()
```

<a id="sym-43707"></a>

## UControlRigBlueprint::GetRigVMEdGraphSchemaClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 74 · function

```
UClass * UControlRigBlueprint::GetRigVMEdGraphSchemaClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMEdGraphSchemaClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает IControlRigEditorAssetInterface::GetRigVMEdGraphSchemaClass()
```

<a id="sym-43708"></a>

## UControlRigBlueprint::GetRigVMEditorSettingsClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 75 · function

```
UClass * UControlRigBlueprint::GetRigVMEditorSettingsClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMEditorSettingsClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает IControlRigEditorAssetInterface::GetRigVMEditorSettingsClass()
```

<a id="sym-43709"></a>

## UControlRigBlueprint::GetRigVMBlueprintGeneratedClassPrototype

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 79 · function

```
UClass * UControlRigBlueprint::GetRigVMBlueprintGeneratedClassPrototype() const
```

Возвращает результат UControlRigBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает UControlRigBlueprintGeneratedClass::StaticClass()
```

<a id="sym-43710"></a>

## UControlRigBlueprint::GetRigVMGeneratedClassPrototype

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 80 · function

```
UClass * UControlRigBlueprint::GetRigVMGeneratedClassPrototype() const
```

Возвращает результат UControlRigBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает UControlRigBlueprintGeneratedClass::StaticClass()
```

<a id="sym-43711"></a>

## UControlRigBlueprint::GeneratePythonCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 84 · function

```
TArray<FString> UControlRigBlueprint::GeneratePythonCommands(const FString InNewBlueprintName)
```

AST · строки 84–84

```
84 Возвращает TArray<FString>()
```

<a id="sym-43712"></a>

## UControlRigBlueprint::GeneratePythonCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 85 · function

```
TArray<FString> UControlRigBlueprint::GeneratePythonCommands()
```

Возвращает результат IControlRigEditorAssetInterface::GeneratePythonCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает IControlRigEditorAssetInterface::GeneratePythonCommands()
```

<a id="sym-43713"></a>

## UControlRigBlueprint::GeneratePythonContextCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 86 · prototype

```
TArray<FString> UControlRigBlueprint::GeneratePythonContextCommands(const FString InNewBlueprintName,bool bCreateAsset)
```

[Разбор связанной реализации](symbols-0044.md#sym-43419)

<a id="sym-43714"></a>

## UControlRigBlueprint::GetPreloadDependencies

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 89 · prototype

```
void UControlRigBlueprint::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0044.md#sym-43401)

<a id="sym-43715"></a>

## UControlRigBlueprint::GetPanelPinFactoryName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 91 · function

```
const FLazyName & UControlRigBlueprint::GetPanelPinFactoryName() const
```

Возвращает результат IControlRigEditorAssetInterface::GetPanelPinFactoryName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–91

```
91 Возвращает IControlRigEditorAssetInterface::GetPanelPinFactoryName()
```

<a id="sym-43716"></a>

## UControlRigBlueprint::GetEditorModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 92 · function

```
IRigVMEditorModule * UControlRigBlueprint::GetEditorModule() const
```

Возвращает результат IControlRigEditorAssetInterface::GetEditorModule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает IControlRigEditorAssetInterface::GetEditorModule()
```

<a id="sym-43717"></a>

## UControlRigBlueprint::Serialize

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 95 · prototype

```
void UControlRigBlueprint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0044.md#sym-43402)

<a id="sym-43718"></a>

## UControlRigBlueprint::SerializeSuper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 96 · function

```
void UControlRigBlueprint::SerializeSuper(FArchive & Ar)
```

Возвращает результат URigVMBlueprint::SerializeSuper с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает URigVMBlueprint::SerializeSuper(Ar)
```

<a id="sym-43719"></a>

## UControlRigBlueprint::GetBlueprintClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 101 · function

```
UClass * UControlRigBlueprint::GetBlueprintClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetBlueprintClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает IControlRigEditorAssetInterface::GetBlueprintClass()
```

<a id="sym-43720"></a>

## UControlRigBlueprint::RegenerateClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 102 · prototype

```
UClass * UControlRigBlueprint::RegenerateClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

[Разбор связанной реализации](symbols-0044.md#sym-43403)

<a id="sym-43721"></a>

## UControlRigBlueprint::RequiresForceLoadMembersSuper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 103 · function

```
bool UControlRigBlueprint::RequiresForceLoadMembersSuper(UObject * InObject) const
```

Возвращает результат URigVMBlueprint::RequiresForceLoadMembersSuper с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает URigVMBlueprint::RequiresForceLoadMembersSuper(InObject)
```

<a id="sym-43722"></a>

## UControlRigBlueprint::SupportedByDefaultBlueprintFactory

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 104 · function

```
bool UControlRigBlueprint::SupportedByDefaultBlueprintFactory() const
```

Возвращает результат IControlRigEditorAssetInterface::SupportedByDefaultBlueprintFactory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает IControlRigEditorAssetInterface::SupportedByDefaultBlueprintFactory()
```

<a id="sym-43723"></a>

## UControlRigBlueprint::IsValidForBytecodeOnlyRecompile

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 105 · function

```
bool UControlRigBlueprint::IsValidForBytecodeOnlyRecompile() const
```

Возвращает результат IControlRigEditorAssetInterface::IsValidForBytecodeOnlyRecompile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает IControlRigEditorAssetInterface::IsValidForBytecodeOnlyRecompile()
```

<a id="sym-43724"></a>

## UControlRigBlueprint::GetTypeActions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 106 · function

```
void UControlRigBlueprint::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

Возвращает результат IControlRigEditorAssetInterface::GetTypeActions с аргументами ActionRegistrar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает IControlRigEditorAssetInterface::GetTypeActions(ActionRegistrar)
```

<a id="sym-43725"></a>

## UControlRigBlueprint::GetInstanceActions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 107 · function

```
void UControlRigBlueprint::GetInstanceActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

Возвращает результат IControlRigEditorAssetInterface::GetInstanceActions с аргументами ActionRegistrar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает IControlRigEditorAssetInterface::GetInstanceActions(ActionRegistrar)
```

<a id="sym-43726"></a>

## UControlRigBlueprint::PreSave

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 108 · prototype

```
void UControlRigBlueprint::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0044.md#sym-43404)

<a id="sym-43727"></a>

## UControlRigBlueprint::PostLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 109 · prototype

```
void UControlRigBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-0044.md#sym-43405)

<a id="sym-43728"></a>

## UControlRigBlueprint::PostTransacted

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 110 · prototype

```
void UControlRigBlueprint::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0044.md#sym-43406)

<a id="sym-43729"></a>

## UControlRigBlueprint::PostDuplicate

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 111 · prototype

```
void UControlRigBlueprint::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0044.md#sym-43407)

<a id="sym-43730"></a>

## UControlRigBlueprint::PostRename

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 112 · prototype

```
void UControlRigBlueprint::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0044.md#sym-43408)

<a id="sym-43731"></a>

## UControlRigBlueprint::RequiresForceLoadMembers

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 113 · function

```
bool UControlRigBlueprint::RequiresForceLoadMembers(UObject * InObject) const
```

Возвращает результат IControlRigEditorAssetInterface::RequiresForceLoadMembers с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает IControlRigEditorAssetInterface::RequiresForceLoadMembers(InObject)
```

<a id="sym-43732"></a>

## UControlRigBlueprint::SupportsGlobalVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 115 · function

```
bool UControlRigBlueprint::SupportsGlobalVariables() const
```

Возвращает результат IControlRigEditorAssetInterface::SupportsGlobalVariables без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает IControlRigEditorAssetInterface::SupportsGlobalVariables()
```

<a id="sym-43733"></a>

## UControlRigBlueprint::SupportsLocalVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 116 · function

```
bool UControlRigBlueprint::SupportsLocalVariables() const
```

Возвращает результат IControlRigEditorAssetInterface::SupportsLocalVariables без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает IControlRigEditorAssetInterface::SupportsLocalVariables()
```

<a id="sym-43734"></a>

## UControlRigBlueprint::SupportsFunctions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 117 · function

```
bool UControlRigBlueprint::SupportsFunctions() const
```

Возвращает результат IControlRigEditorAssetInterface::SupportsFunctions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает IControlRigEditorAssetInterface::SupportsFunctions()
```

<a id="sym-43735"></a>

## UControlRigBlueprint::SupportsEventGraphs

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 118 · function

```
bool UControlRigBlueprint::SupportsEventGraphs() const
```

Возвращает результат IControlRigEditorAssetInterface::SupportsEventGraphs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает IControlRigEditorAssetInterface::SupportsEventGraphs()
```

<a id="sym-43736"></a>

## UControlRigBlueprint::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 122 · prototype

```
void UControlRigBlueprint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0044.md#sym-43409)

Комментарий исходника

```
UObject interface
```

<a id="sym-43737"></a>

## UControlRigBlueprint::PostEditChangeChainProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 123 · prototype

```
void UControlRigBlueprint::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0044.md#sym-43410)

<a id="sym-43738"></a>

## UControlRigBlueprint::CopyBlueprintToAsset

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 125 · prototype

```
bool UControlRigBlueprint::CopyBlueprintToAsset(UControlRigBlueprint * InBlueprint,UControlRigRuntimeAsset * InAsset)
```

[Разбор связанной реализации](symbols-0044.md#sym-43411)

<a id="sym-43739"></a>

## UControlRigBlueprint::GetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 131 · prototype

```
UClass * UControlRigBlueprint::GetControlRigClass() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43412)

<a id="sym-43740"></a>

## UControlRigBlueprint::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 133 · prototype

```
FControlRigAssetStrongReference UControlRigBlueprint::GetControlRigAssetReference() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43413)

<a id="sym-43741"></a>

## UControlRigBlueprint::CreateControlRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 136 · function

```
UControlRig * UControlRigBlueprint::CreateControlRig()
```

Возвращает результат IControlRigEditorAssetInterface::CreateControlRig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает IControlRigEditorAssetInterface::CreateControlRig()
```

<a id="sym-43742"></a>

## UControlRigBlueprint::GetDebuggedControlRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 139 · function

```
UControlRig * UControlRigBlueprint::GetDebuggedControlRig()
```

Возвращает результат IControlRigEditorAssetInterface::GetDebuggedControlRig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает IControlRigEditorAssetInterface::GetDebuggedControlRig()
```

<a id="sym-43743"></a>

## UControlRigBlueprint::SetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 143 · function

```
void UControlRigBlueprint::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

Возвращает результат IControlRigEditorAssetInterface::SetPreviewMesh с аргументами PreviewMesh, bMarkAsDirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает IControlRigEditorAssetInterface::SetPreviewMesh(PreviewMesh, bMarkAsDirty)
```

<a id="sym-43744"></a>

## UControlRigBlueprint::SetPreviewMeshImpl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 144 · prototype

```
void UControlRigBlueprint::SetPreviewMeshImpl(USkeletalMesh * PreviewMesh)
```

[Разбор связанной реализации](symbols-0044.md#sym-43414)

<a id="sym-43745"></a>

## UControlRigBlueprint::GetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 147 · function

```
USkeletalMesh * UControlRigBlueprint::GetPreviewMesh() const
```

Возвращает результат IControlRigEditorAssetInterface::GetPreviewMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает IControlRigEditorAssetInterface::GetPreviewMesh()
```

<a id="sym-43746"></a>

## UControlRigBlueprint::IsControlRigModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 150 · function

```
bool UControlRigBlueprint::IsControlRigModule() const
```

Возвращает результат IControlRigEditorAssetInterface::IsControlRigModule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает IControlRigEditorAssetInterface::IsControlRigModule()
```

<a id="sym-43747"></a>

## UControlRigBlueprint::TurnIntoControlRigModule_Blueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 155 · function

```
bool UControlRigBlueprint::TurnIntoControlRigModule_Blueprint()
```

Возвращает результат IControlRigEditorAssetInterface::TurnIntoControlRigModule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает IControlRigEditorAssetInterface::TurnIntoControlRigModule()
```

<a id="sym-43748"></a>

## UControlRigBlueprint::CanTurnIntoStandaloneRig_Blueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 158 · function

```
bool UControlRigBlueprint::CanTurnIntoStandaloneRig_Blueprint() const
```

Возвращает результат IControlRigEditorAssetInterface::CanTurnIntoStandaloneRig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает IControlRigEditorAssetInterface::CanTurnIntoStandaloneRig()
```

<a id="sym-43749"></a>

## UControlRigBlueprint::TurnIntoStandaloneRig_Blueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 161 · function

```
bool UControlRigBlueprint::TurnIntoStandaloneRig_Blueprint()
```

Возвращает результат IControlRigEditorAssetInterface::TurnIntoStandaloneRig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает IControlRigEditorAssetInterface::TurnIntoStandaloneRig()
```

<a id="sym-43750"></a>

## UControlRigBlueprint::ConvertHierarchyElementsToSpawnerNodes

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 164 · function

```
TArray<URigVMNode * > UControlRigBlueprint::ConvertHierarchyElementsToSpawnerNodes(URigHierarchy * InHierarchy,TArray<FRigElementKey> InKeys,bool bRemoveElements=true)
```

Возвращает результат IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes с аргументами InHierarchy, InKeys, bRemoveElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes(InHierarchy, InKeys, bRemoveElements)
```

<a id="sym-43751"></a>

## UControlRigBlueprint::GetOuterForModularModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 168 · function

```
UObject * UControlRigBlueprint::GetOuterForModularModel()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 168–168

```
168 Возвращает this
```

<a id="sym-43752"></a>

## UControlRigBlueprint::GetRigModuleIcon

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 171 · function

```
UTexture2D * UControlRigBlueprint::GetRigModuleIcon() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigModuleIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает IControlRigEditorAssetInterface::GetRigModuleIcon()
```

<a id="sym-43753"></a>

## UControlRigBlueprint::FindReferencesToModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 199 · function

```
TArray<FModuleReferenceData> UControlRigBlueprint::FindReferencesToModule() const
```

Возвращает результат IControlRigEditorAssetInterface::FindReferencesToModule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает IControlRigEditorAssetInterface::FindReferencesToModule()
```

<a id="sym-43754"></a>

## UControlRigBlueprint::UpdateExposedModuleConnectors

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 202 · function

```
void UControlRigBlueprint::UpdateExposedModuleConnectors() const
```

Возвращает результат IControlRigEditorAssetInterface::UpdateExposedModuleConnectors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает IControlRigEditorAssetInterface::UpdateExposedModuleConnectors()
```

<a id="sym-43755"></a>

## UControlRigBlueprint::SetupDefaultObjectDuringCompilation

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 211 · function

```
void UControlRigBlueprint::SetupDefaultObjectDuringCompilation(URigVMHost * InCDO)
```

Возвращает результат IControlRigEditorAssetInterface::SetupDefaultObjectDuringCompilation с аргументами InCDO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает IControlRigEditorAssetInterface::SetupDefaultObjectDuringCompilation(InCDO)
```

<a id="sym-43756"></a>

## UControlRigBlueprint::SetupPinRedirectorsForBackwardsCompatibility

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 215 · function

```
void UControlRigBlueprint::SetupPinRedirectorsForBackwardsCompatibility()
```

Возвращает результат IControlRigEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает IControlRigEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility()
```

<a id="sym-43757"></a>

## UControlRigBlueprint::GetCurrentlyOpenRigBlueprints

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 218 · prototype

```
TArray<UControlRigBlueprint * > UControlRigBlueprint::GetCurrentlyOpenRigBlueprints()
```

[Разбор связанной реализации](symbols-0044.md#sym-43415)

<a id="sym-43758"></a>

## UControlRigBlueprint::GetHierarchyController

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 248 · function

```
URigHierarchyController * UControlRigBlueprint::GetHierarchyController()
```

Возвращает результат IControlRigEditorAssetInterface::GetHierarchyController без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает IControlRigEditorAssetInterface::GetHierarchyController()
```

<a id="sym-43759"></a>

## UControlRigBlueprint::GetModularRigController

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 254 · function

```
UModularRigController * UControlRigBlueprint::GetModularRigController()
```

Возвращает результат IControlRigEditorAssetInterface::GetModularRigController без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает IControlRigEditorAssetInterface::GetModularRigController()
```

<a id="sym-43760"></a>

## UControlRigBlueprint::RecompileModularRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 257 · function

```
void UControlRigBlueprint::RecompileModularRig()
```

Возвращает результат IControlRigEditorAssetInterface::RecompileModularRig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает IControlRigEditorAssetInterface::RecompileModularRig()
```

<a id="sym-43761"></a>

## UControlRigBlueprint::PathDomainSpecificContentOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 300 · function

```
void UControlRigBlueprint::PathDomainSpecificContentOnLoad()
```

Возвращает результат IControlRigEditorAssetInterface::PathDomainSpecificContentOnLoad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает IControlRigEditorAssetInterface::PathDomainSpecificContentOnLoad()
```

<a id="sym-43762"></a>

## UControlRigBlueprint::GetBackwardsCompatibilityPublicFunctions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 301 · prototype

```
void UControlRigBlueprint::GetBackwardsCompatibilityPublicFunctions(TArray<FName> & BackwardsCompatiblePublicFunctions,TMap<URigVMLibraryNode *,FRigVMGraphFunctionHeader> & OldHeaders)
```

[Разбор связанной реализации](symbols-0044.md#sym-43417)

<a id="sym-43763"></a>

## UControlRigBlueprint::CreateMemberVariablesOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 304 · function

```
void UControlRigBlueprint::CreateMemberVariablesOnLoad()
```

Возвращает результат IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad()
```

<a id="sym-43764"></a>

## UControlRigBlueprint::PatchVariableNodesOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 305 · prototype

```
void UControlRigBlueprint::PatchVariableNodesOnLoad()
```

[Разбор связанной реализации](symbols-0044.md#sym-43418)

<a id="sym-43765"></a>

## UControlRigBlueprint::SetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 306 · function

```
void UControlRigBlueprint::SetHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

Выполняет присваивание Hierarchy из InHierarchy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–306

```
306 Записывает в Hierarchy значение InHierarchy
```

<a id="sym-43766"></a>

## UControlRigBlueprint::CompileBlueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 307 · function

```
FCompilerResultsLog UControlRigBlueprint::CompileBlueprint()
```

Возвращает результат Super::CompileBlueprint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает Super::CompileBlueprint()
```

<a id="sym-43767"></a>

## UControlRigBlueprint::HandlePackageDone

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 323 · function

```
void UControlRigBlueprint::HandlePackageDone()
```

Возвращает результат IControlRigEditorAssetInterface::HandlePackageDone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–323

```
323 Возвращает IControlRigEditorAssetInterface::HandlePackageDone()
```

<a id="sym-43768"></a>

## UControlRigBlueprint::HandlePackageDoneSuper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 324 · function

```
void UControlRigBlueprint::HandlePackageDoneSuper()
```

Возвращает результат URigVMBlueprint::HandlePackageDone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–324

```
324 Возвращает URigVMBlueprint::HandlePackageDone()
```

<a id="sym-43769"></a>

## UControlRigBlueprint::HandleConfigureRigVMController

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigBlueprintLegacy.h, строка 325 · function

```
void UControlRigBlueprint::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

Возвращает результат IControlRigEditorAssetInterface::HandleConfigureRigVMController с аргументами InClient, InControllerToConfigure. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает IControlRigEditorAssetInterface::HandleConfigureRigVMController(InClient, InControllerToConfigure)
```

<a id="sym-43770"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigDeveloper.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogControlRigDeveloper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-43771"></a>

## IControlRigDeveloperModule::RegisterPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigDeveloper.h, строка 13 · prototype

```
void IControlRigDeveloperModule::RegisterPinTypeColor(UStruct * Struct,const FLinearColor Color)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43772"></a>

## IControlRigDeveloperModule::UnRegisterPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigDeveloper.h, строка 14 · prototype

```
void IControlRigDeveloperModule::UnRegisterPinTypeColor(UStruct * Struct)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43773"></a>

## IControlRigDeveloperModule::FindPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigDeveloper.h, строка 15 · prototype

```
const FLinearColor * IControlRigDeveloperModule::FindPinTypeColor(UStruct * Struct) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43774"></a>

## IControlRigEditorAssetInterface::GetInterfaceOuter

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 53 · prototype

```
UE_API FControlRigAssetInterfacePtr IControlRigEditorAssetInterface::GetInterfaceOuter(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0044.md#sym-43433)

<a id="sym-43775"></a>

## IControlRigEditorAssetInterface::FindAllImplementingClasses

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 54 · prototype

```
TArray<UClass * > IControlRigEditorAssetInterface::FindAllImplementingClasses()
```

[Разбор связанной реализации](symbols-0044.md#sym-43434)

<a id="sym-43776"></a>

## IControlRigEditorAssetInterface::IsAControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 55 · prototype

```
UE_API bool IControlRigEditorAssetInterface::IsAControlRigAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0044.md#sym-43435)

<a id="sym-43777"></a>

## IControlRigEditorAssetInterface::GetRigVMAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 57 · prototype

```
FRigVMEditorAssetInterfacePtr IControlRigEditorAssetInterface::GetRigVMAssetInterface()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43778"></a>

## IControlRigEditorAssetInterface::GetRigVMAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 58 · function

```
const FRigVMEditorAssetInterfacePtr IControlRigEditorAssetInterface::GetRigVMAssetInterface() const
```

AST · строки 58–58

```
58 Возвращает const_cast<IControlRigEditorAssetInterface*>(this)->GetRigVMAssetInterface()
```

<a id="sym-43779"></a>

## IControlRigEditorAssetInterface::GetRuntimeAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 59 · prototype

```
TScriptInterface<IControlRigRuntimeAssetInterface> IControlRigEditorAssetInterface::GetRuntimeAssetInterface() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43436)

<a id="sym-43780"></a>

## IControlRigEditorAssetInterface::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 62 · prototype

```
URigHierarchy * IControlRigEditorAssetInterface::GetHierarchy() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43781"></a>

## IControlRigEditorAssetInterface::GetRigVMClient

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 63 · prototype

```
UE_API FRigVMClient * IControlRigEditorAssetInterface::GetRigVMClient()
```

[Разбор связанной реализации](symbols-0044.md#sym-43437)

<a id="sym-43782"></a>

## IControlRigEditorAssetInterface::GetDefaultHierarchyOuter

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 64 · prototype

```
UObject * IControlRigEditorAssetInterface::GetDefaultHierarchyOuter()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43783"></a>

## IControlRigEditorAssetInterface::RequiresForceLoadMembersSuper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 68 · prototype

```
bool IControlRigEditorAssetInterface::RequiresForceLoadMembersSuper(UObject * InObject) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43784"></a>

## IControlRigEditorAssetInterface::SerializeSuper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 69 · prototype

```
void IControlRigEditorAssetInterface::SerializeSuper(FArchive & Ar)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43785"></a>

## IControlRigEditorAssetInterface::HandlePackageDoneSuper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 70 · prototype

```
void IControlRigEditorAssetInterface::HandlePackageDoneSuper()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43786"></a>

## IControlRigEditorAssetInterface::SetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 71 · prototype

```
void IControlRigEditorAssetInterface::SetHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43787"></a>

## IControlRigEditorAssetInterface::CompileBlueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 72 · prototype

```
FCompilerResultsLog IControlRigEditorAssetInterface::CompileBlueprint()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43788"></a>

## IControlRigEditorAssetInterface::GetObject

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 74 · function

```
UObject * IControlRigEditorAssetInterface::GetObject()
```

AST · строки 74–74

```
74 Возвращает GetRigVMAssetInterface()->GetObject()
```

<a id="sym-43789"></a>

## IControlRigEditorAssetInterface::GetObject

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 75 · function

```
const UObject * IControlRigEditorAssetInterface::GetObject() const
```

AST · строки 75–75

```
75 Возвращает const_cast<IControlRigEditorAssetInterface*>(this)->GetObject()
```

<a id="sym-43790"></a>

## IControlRigEditorAssetInterface::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 76 · function

```
FControlRigAssetInterfacePtr IControlRigEditorAssetInterface::GetControlRigAssetInterface()
```

AST · строки 76–76

```
76 Возвращает FControlRigAssetInterfacePtr(GetObject())
```

<a id="sym-43791"></a>

## IControlRigEditorAssetInterface::Modify

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 79 · function

```
void IControlRigEditorAssetInterface::Modify()
```

AST · строки 79–79

```
79 Вызывает GetObject()->Modify()
```

<a id="sym-43792"></a>

## IControlRigEditorAssetInterface::GetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 80 · function

```
UObject * IControlRigEditorAssetInterface::GetObjectBeingDebugged()
```

AST · строки 80–80

```
80 Возвращает GetRigVMAssetInterface()->GetObjectBeingDebugged()
```

<a id="sym-43793"></a>

## IControlRigEditorAssetInterface::GetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 81 · function

```
const UObject * IControlRigEditorAssetInterface::GetObjectBeingDebugged() const
```

AST · строки 81–81

```
81 Возвращает GetRigVMAssetInterface()->GetObjectBeingDebugged()
```

<a id="sym-43794"></a>

## IControlRigEditorAssetInterface::CommonInitialization

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 83 · prototype

```
void IControlRigEditorAssetInterface::CommonInitialization(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0044.md#sym-43438)

<a id="sym-43795"></a>

## IControlRigEditorAssetInterface::IControlRigEditorAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 84 · prototype

```
IControlRigEditorAssetInterface::IControlRigEditorAssetInterface()
```

[Разбор связанной реализации](symbols-0044.md#sym-43439)

<a id="sym-43796"></a>

## IControlRigEditorAssetInterface::GetRigVMSchemaClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 87 · function

```
UClass * IControlRigEditorAssetInterface::GetRigVMSchemaClass() const
```

Возвращает результат UControlRigSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает UControlRigSchema::StaticClass()
```

<a id="sym-43797"></a>

## IControlRigEditorAssetInterface::GetRigVMExecuteContextStruct

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 88 · function

```
UScriptStruct * IControlRigEditorAssetInterface::GetRigVMExecuteContextStruct() const
```

Возвращает результат FControlRigExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает FControlRigExecuteContext::StaticStruct()
```

<a id="sym-43798"></a>

## IControlRigEditorAssetInterface::GetRigVMEdGraphClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 89 · prototype

```
UClass * IControlRigEditorAssetInterface::GetRigVMEdGraphClass() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43491)

<a id="sym-43799"></a>

## IControlRigEditorAssetInterface::GetRigVMEdGraphNodeClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 90 · prototype

```
UClass * IControlRigEditorAssetInterface::GetRigVMEdGraphNodeClass() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43489)

<a id="sym-43800"></a>

## IControlRigEditorAssetInterface::GetRigVMEdGraphSchemaClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 91 · prototype

```
UClass * IControlRigEditorAssetInterface::GetRigVMEdGraphSchemaClass() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43490)

<a id="sym-43801"></a>

## IControlRigEditorAssetInterface::GetRigVMEditorSettingsClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 92 · prototype

```
UClass * IControlRigEditorAssetInterface::GetRigVMEditorSettingsClass() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43492)

<a id="sym-43802"></a>

## IControlRigEditorAssetInterface::GetPreloadDependencies

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 96 · prototype

```
void IControlRigEditorAssetInterface::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0044.md#sym-43493)

Комментарий исходника

```
URigVMBlueprint interface
virtual UClass* GetRigVMGeneratedClassPrototype() const override { return UControlRigBlueprintGeneratedClass::StaticClass(); }
```

<a id="sym-43803"></a>

## IControlRigEditorAssetInterface::GeneratePythonCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 98 · prototype

```
TArray<FString> IControlRigEditorAssetInterface::GeneratePythonCommands()
```

[Разбор связанной реализации](symbols-0044.md#sym-43496)

<a id="sym-43804"></a>

## IControlRigEditorAssetInterface::GeneratePythonContextCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 99 · prototype

```
TArray<FString> IControlRigEditorAssetInterface::GeneratePythonContextCommands(const FString InNewBlueprintName,bool bCreateAsset)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43805"></a>

## IControlRigEditorAssetInterface::GetPanelPinFactoryName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 100 · prototype

```
const FLazyName & IControlRigEditorAssetInterface::GetPanelPinFactoryName() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43494)

<a id="sym-43806"></a>

## IControlRigEditorAssetInterface::GetEditorModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 102 · prototype

```
IRigVMEditorModule * IControlRigEditorAssetInterface::GetEditorModule() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43495)

<a id="sym-43807"></a>

## IControlRigEditorAssetInterface::Serialize

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 105 · prototype

```
void IControlRigEditorAssetInterface::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0044.md#sym-43460)

<a id="sym-43808"></a>

## IControlRigEditorAssetInterface::GetBlueprintClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 110 · prototype

```
UClass * IControlRigEditorAssetInterface::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43462)

Комментарий исходника

```
UBlueprint interface
```

<a id="sym-43809"></a>

## IControlRigEditorAssetInterface::OnRegeneratedClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 111 · prototype

```
void IControlRigEditorAssetInterface::OnRegeneratedClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

[Разбор связанной реализации](symbols-0044.md#sym-43440)

<a id="sym-43810"></a>

## IControlRigEditorAssetInterface::SupportedByDefaultBlueprintFactory

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 112 · function

```
bool IControlRigEditorAssetInterface::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-43811"></a>

## IControlRigEditorAssetInterface::IsValidForBytecodeOnlyRecompile

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 113 · function

```
bool IControlRigEditorAssetInterface::IsValidForBytecodeOnlyRecompile() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-43812"></a>

## IControlRigEditorAssetInterface::GetTypeActions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 114 · prototype

```
void IControlRigEditorAssetInterface::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43497)

<a id="sym-43813"></a>

## IControlRigEditorAssetInterface::GetInstanceActions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 115 · prototype

```
void IControlRigEditorAssetInterface::GetInstanceActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43498)

<a id="sym-43814"></a>

## IControlRigEditorAssetInterface::PreSave

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 116 · prototype

```
void IControlRigEditorAssetInterface::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0044.md#sym-43463)

<a id="sym-43815"></a>

## IControlRigEditorAssetInterface::PostLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 117 · prototype

```
void IControlRigEditorAssetInterface::PostLoad()
```

[Разбор связанной реализации](symbols-0044.md#sym-43481)

<a id="sym-43816"></a>

## IControlRigEditorAssetInterface::PostTransacted

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 118 · prototype

```
void IControlRigEditorAssetInterface::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0044.md#sym-43499)

<a id="sym-43817"></a>

## IControlRigEditorAssetInterface::PostDuplicate

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 119 · prototype

```
void IControlRigEditorAssetInterface::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0044.md#sym-43500)

<a id="sym-43818"></a>

## IControlRigEditorAssetInterface::PostRename

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 120 · prototype

```
void IControlRigEditorAssetInterface::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0044.md#sym-43501)

<a id="sym-43819"></a>

## IControlRigEditorAssetInterface::RequiresForceLoadMembers

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 121 · prototype

```
bool IControlRigEditorAssetInterface::RequiresForceLoadMembers(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43441)

<a id="sym-43820"></a>

## IControlRigEditorAssetInterface::SupportsGlobalVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 123 · function

```
bool IControlRigEditorAssetInterface::SupportsGlobalVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-43821"></a>

## IControlRigEditorAssetInterface::SupportsLocalVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 124 · function

```
bool IControlRigEditorAssetInterface::SupportsLocalVariables() const
```

AST · строки 124–124

```
124 Возвращает !IsModularRig()
```

<a id="sym-43822"></a>

## IControlRigEditorAssetInterface::SupportsFunctions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 125 · function

```
bool IControlRigEditorAssetInterface::SupportsFunctions() const
```

AST · строки 125–125

```
125 Возвращает !IsModularRig()
```

<a id="sym-43823"></a>

## IControlRigEditorAssetInterface::SupportsEventGraphs

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 126 · function

```
bool IControlRigEditorAssetInterface::SupportsEventGraphs() const
```

AST · строки 126–126

```
126 Возвращает !IsModularRig()
```

<a id="sym-43824"></a>

## IControlRigEditorAssetInterface::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 130 · prototype

```
void IControlRigEditorAssetInterface::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0044.md#sym-43442)

Комментарий исходника

```
UObject interface
```

<a id="sym-43825"></a>

## IControlRigEditorAssetInterface::PostEditChangeChainProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 131 · prototype

```
void IControlRigEditorAssetInterface::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0044.md#sym-43444)

<a id="sym-43826"></a>

## IControlRigEditorAssetInterface::GetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 136 · prototype

```
UE_API UClass * IControlRigEditorAssetInterface::GetControlRigClass() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43445)

<a id="sym-43827"></a>

## IControlRigEditorAssetInterface::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 138 · prototype

```
FControlRigAssetStrongReference IControlRigEditorAssetInterface::GetControlRigAssetReference() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43828"></a>

## IControlRigEditorAssetInterface::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 140 · prototype

```
UE_API bool IControlRigEditorAssetInterface::IsModularRig() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43446)

<a id="sym-43829"></a>

## IControlRigEditorAssetInterface::CreateControlRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 142 · prototype

```
UE_API UControlRig * IControlRigEditorAssetInterface::CreateControlRig()
```

[Разбор связанной реализации](symbols-0044.md#sym-43447)

<a id="sym-43830"></a>

## IControlRigEditorAssetInterface::GetDebuggedControlRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 144 · prototype

```
UE_API UControlRig * IControlRigEditorAssetInterface::GetDebuggedControlRig()
```

[Разбор связанной реализации](symbols-0044.md#sym-43458)

<a id="sym-43831"></a>

## IControlRigEditorAssetInterface::SetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 147 · prototype

```
void IControlRigEditorAssetInterface::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-0044.md#sym-43459)

Комментарий исходника

```
IInterface_PreviewMeshProvider interface
```

<a id="sym-43832"></a>

## IControlRigEditorAssetInterface::SetPreviewMeshImpl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 148 · prototype

```
void IControlRigEditorAssetInterface::SetPreviewMeshImpl(USkeletalMesh * PreviewMesh)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43833"></a>

## IControlRigEditorAssetInterface::GetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 150 · prototype

```
USkeletalMesh * IControlRigEditorAssetInterface::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43448)

<a id="sym-43834"></a>

## IControlRigEditorAssetInterface::IsControlRigModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 152 · prototype

```
UE_API bool IControlRigEditorAssetInterface::IsControlRigModule() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43449)

<a id="sym-43835"></a>

## IControlRigEditorAssetInterface::CanTurnIntoControlRigModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 156 · prototype

```
UE_API bool IControlRigEditorAssetInterface::CanTurnIntoControlRigModule(bool InAutoConvertHierarchy,FString * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43450)

<a id="sym-43836"></a>

## IControlRigEditorAssetInterface::TurnIntoControlRigModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 157 · prototype

```
UE_API bool IControlRigEditorAssetInterface::TurnIntoControlRigModule(bool InAutoConvertHierarchy=false,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0044.md#sym-43451)

<a id="sym-43837"></a>

## IControlRigEditorAssetInterface::CanTurnIntoStandaloneRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 158 · prototype

```
UE_API bool IControlRigEditorAssetInterface::CanTurnIntoStandaloneRig(FString * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43452)

<a id="sym-43838"></a>

## IControlRigEditorAssetInterface::TurnIntoStandaloneRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 159 · prototype

```
UE_API bool IControlRigEditorAssetInterface::TurnIntoStandaloneRig(FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0044.md#sym-43453)

<a id="sym-43839"></a>

## IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 161 · prototype

```
TArray<URigVMNode * > IControlRigEditorAssetInterface::ConvertHierarchyElementsToSpawnerNodes(URigHierarchy * InHierarchy,TArray<FRigElementKey> InKeys,bool bRemoveElements=true)
```

[Разбор связанной реализации](symbols-0044.md#sym-43454)

<a id="sym-43840"></a>

## IControlRigEditorAssetInterface::GetRigModuleIcon

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 165 · prototype

```
UE_API UTexture2D * IControlRigEditorAssetInterface::GetRigModuleIcon() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43457)

<a id="sym-43841"></a>

## IControlRigEditorAssetInterface::DECLARE_EVENT_OneParam

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 167 · prototype

```
IControlRigEditorAssetInterface::DECLARE_EVENT_OneParam(IControlRigEditorAssetInterface,FOnRigTypeChanged,FControlRigAssetInterfacePtr)
```

Явное объявление · строки 167–167

```
Объявляет событие. Аргументы объявления — (IControlRigEditorAssetInterface,FOnRigTypeChanged,FControlRigAssetInterfacePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-43842"></a>

## IControlRigEditorAssetInterface::OnRigTypeChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 169 · function

```
FOnRigTypeChanged & IControlRigEditorAssetInterface::OnRigTypeChanged()
```

Границы Ctags · строки 169–169

```
169 Возвращает OnRigTypeChangedDelegate
```

<a id="sym-43843"></a>

## IControlRigEditorAssetInterface::GetModularRigSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 171 · prototype

```
FModularRigSettings & IControlRigEditorAssetInterface::GetModularRigSettings()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43844"></a>

## IControlRigEditorAssetInterface::GetModularRigSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 172 · function

```
const FModularRigSettings & IControlRigEditorAssetInterface::GetModularRigSettings() const
```

Границы Ctags · строки 172–172

```
172 Возвращает const_cast<IControlRigEditorAssetInterface*>(this)->GetModularRigSettings()
```

<a id="sym-43845"></a>

## IControlRigEditorAssetInterface::GetHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 174 · prototype

```
FRigHierarchySettings & IControlRigEditorAssetInterface::GetHierarchySettings()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43846"></a>

## IControlRigEditorAssetInterface::GetHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 175 · function

```
const FRigHierarchySettings & IControlRigEditorAssetInterface::GetHierarchySettings() const
```

Границы Ctags · строки 175–175

```
175 Возвращает const_cast<IControlRigEditorAssetInterface*>(this)->GetHierarchySettings()
```

<a id="sym-43847"></a>

## IControlRigEditorAssetInterface::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 177 · prototype

```
FRigModuleSettings & IControlRigEditorAssetInterface::GetRigModuleSettings()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43848"></a>

## IControlRigEditorAssetInterface::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 178 · function

```
const FRigModuleSettings & IControlRigEditorAssetInterface::GetRigModuleSettings() const
```

Границы Ctags · строки 178–178

```
178 Возвращает const_cast<IControlRigEditorAssetInterface*>(this)->GetRigModuleSettings()
```

<a id="sym-43849"></a>

## IControlRigEditorAssetInterface::SetCustomThumbnail

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 183 · prototype

```
void IControlRigEditorAssetInterface::SetCustomThumbnail(FString InThumbnail)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43850"></a>

## IControlRigEditorAssetInterface::GetCustomThumbnail

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 184 · prototype

```
FString IControlRigEditorAssetInterface::GetCustomThumbnail() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43851"></a>

## IControlRigEditorAssetInterface::GetModuleReferenceData

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 187 · prototype

```
TArray<FModuleReferenceData> & IControlRigEditorAssetInterface::GetModuleReferenceData()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43852"></a>

## IControlRigEditorAssetInterface::GetOuterForModularModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 189 · prototype

```
UObject * IControlRigEditorAssetInterface::GetOuterForModularModel()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43853"></a>

## IControlRigEditorAssetInterface::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 191 · prototype

```
TMap<FRigElementKey,FRigElementKeyCollection> & IControlRigEditorAssetInterface::GetArrayConnectionMap()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43854"></a>

## IControlRigEditorAssetInterface::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 192 · function

```
const TMap<FRigElementKey,FRigElementKeyCollection> & IControlRigEditorAssetInterface::GetArrayConnectionMap() const
```

Границы Ctags · строки 192–192

```
192 Возвращает const_cast<IControlRigEditorAssetInterface*>(this)->GetArrayConnectionMap()
```

<a id="sym-43855"></a>

## IControlRigEditorAssetInterface::FindReferencesToModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 194 · prototype

```
TArray<FModuleReferenceData> IControlRigEditorAssetInterface::FindReferencesToModule() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43465)

<a id="sym-43856"></a>

## IControlRigEditorAssetInterface::GetRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 196 · prototype

```
UE_API EControlRigType IControlRigEditorAssetInterface::GetRigType(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0044.md#sym-43466)

<a id="sym-43857"></a>

## IControlRigEditorAssetInterface::GetReferencesToRigModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 197 · prototype

```
UE_API TArray<FSoftObjectPath> IControlRigEditorAssetInterface::GetReferencesToRigModule(const FAssetData & InModuleAsset)
```

[Разбор связанной реализации](symbols-0044.md#sym-43467)

<a id="sym-43858"></a>

## IControlRigEditorAssetInterface::UpdateExposedModuleConnectors

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 199 · prototype

```
UE_API void IControlRigEditorAssetInterface::UpdateExposedModuleConnectors() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43470)

<a id="sym-43859"></a>

## IControlRigEditorAssetInterface::GetOverrideSubjects

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 202 · prototype

```
UE_API TArray<FOverrideStatusSubject> IControlRigEditorAssetInterface::GetOverrideSubjects() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43472)

<a id="sym-43860"></a>

## IControlRigEditorAssetInterface::GetOverrideSubjectsHash

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 203 · prototype

```
UE_API uint32 IControlRigEditorAssetInterface::GetOverrideSubjectsHash() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43474)

<a id="sym-43861"></a>

## IControlRigEditorAssetInterface::GetDrawContainer

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 206 · function

```
FRigVMDrawContainer & IControlRigEditorAssetInterface::GetDrawContainer() const
```

Границы Ctags · строки 206–206

```
206 Возвращает GetRigVMAssetInterface()->GetDrawContainer()
```

<a id="sym-43862"></a>

## IControlRigEditorAssetInterface::FindHostMemberVariableUniqueName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 210 · prototype

```
FName IControlRigEditorAssetInterface::FindHostMemberVariableUniqueName(TSharedPtr<FRigVMNameValidator> InNameValidator,const FString & InBaseName)
```

[Разбор связанной реализации](symbols-0044.md#sym-43476)

<a id="sym-43863"></a>

## IControlRigEditorAssetInterface::GetModuleReferenceDataImpl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 212 · prototype

```
TArray<FModuleReferenceData> IControlRigEditorAssetInterface::GetModuleReferenceDataImpl() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43468)

<a id="sym-43864"></a>

## IControlRigEditorAssetInterface::ResolveConnector

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 216 · prototype

```
UE_API bool IControlRigEditorAssetInterface::ResolveConnector(const FRigElementKey & DraggedKey,const FRigElementKey & TargetKey,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0044.md#sym-43477)

<a id="sym-43865"></a>

## IControlRigEditorAssetInterface::ResolveConnectorToArray

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 217 · prototype

```
UE_API bool IControlRigEditorAssetInterface::ResolveConnectorToArray(const FRigElementKey & DraggedKey,const TArray<FRigElementKey> & TargetKeys,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0044.md#sym-43478)

<a id="sym-43866"></a>

## IControlRigEditorAssetInterface::UpdateConnectionMapFromModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 219 · prototype

```
void IControlRigEditorAssetInterface::UpdateConnectionMapFromModel()
```

[Разбор связанной реализации](symbols-0044.md#sym-43480)

<a id="sym-43867"></a>

## IControlRigEditorAssetInterface::SetupDefaultObjectDuringCompilation

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 221 · prototype

```
void IControlRigEditorAssetInterface::SetupDefaultObjectDuringCompilation(URigVMHost * InCDO)
```

[Разбор связанной реализации](symbols-0044.md#sym-43511)

<a id="sym-43868"></a>

## IControlRigEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 225 · prototype

```
void IControlRigEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility()
```

[Разбор связанной реализации](symbols-0044.md#sym-43512)

<a id="sym-43869"></a>

## IControlRigEditorAssetInterface::GetCurrentlyOpenRigAssets

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 227 · prototype

```
TArray<FControlRigAssetInterfacePtr> IControlRigEditorAssetInterface::GetCurrentlyOpenRigAssets()
```

[Разбор связанной реализации](symbols-0044.md#sym-43502)

<a id="sym-43870"></a>

## IControlRigEditorAssetInterface::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 230 · prototype

```
TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & IControlRigEditorAssetInterface::GetShapeLibraries()
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43871"></a>

## IControlRigEditorAssetInterface::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 231 · function

```
const TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & IControlRigEditorAssetInterface::GetShapeLibraries() const
```

Границы Ctags · строки 231–231

```
231 Возвращает const_cast<IControlRigEditorAssetInterface*>(this)->GetShapeLibraries()
```

<a id="sym-43872"></a>

## IControlRigEditorAssetInterface::GetControlShapeByName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 233 · prototype

```
UE_API const FControlRigShapeDefinition * IControlRigEditorAssetInterface::GetControlShapeByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43503)

<a id="sym-43873"></a>

## IControlRigEditorAssetInterface::AddTransientControl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 239 · prototype

```
UE_API FName IControlRigEditorAssetInterface::AddTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget)
```

[Разбор связанной реализации](symbols-0044.md#sym-43504)

Комментарий исходника

```
Remove a transient / temporary control used to interact with a pin
```

<a id="sym-43874"></a>

## IControlRigEditorAssetInterface::RemoveTransientControl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 242 · prototype

```
UE_API FName IControlRigEditorAssetInterface::RemoveTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget)
```

[Разбор связанной реализации](symbols-0044.md#sym-43505)

Комментарий исходника

```
Remove a transient / temporary control used to interact with a pin
```

<a id="sym-43875"></a>

## IControlRigEditorAssetInterface::AddTransientControl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 245 · prototype

```
UE_API FName IControlRigEditorAssetInterface::AddTransientControl(const FRigElementKey & InElement)
```

[Разбор связанной реализации](symbols-0044.md#sym-43506)

Комментарий исходника

```
Remove a transient / temporary control used to interact with a bone
```

<a id="sym-43876"></a>

## IControlRigEditorAssetInterface::RemoveTransientControl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 248 · prototype

```
UE_API FName IControlRigEditorAssetInterface::RemoveTransientControl(const FRigElementKey & InElement)
```

[Разбор связанной реализации](symbols-0044.md#sym-43507)

Комментарий исходника

```
Remove a transient / temporary control used to interact with a bone
```

<a id="sym-43877"></a>

## IControlRigEditorAssetInterface::ClearTransientControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 251 · prototype

```
UE_API void IControlRigEditorAssetInterface::ClearTransientControls()
```

[Разбор связанной реализации](symbols-0044.md#sym-43508)

Комментарий исходника

```
Removes all  transient / temporary control used to interact with pins
```

<a id="sym-43878"></a>

## IControlRigEditorAssetInterface::GetInfluences

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 255 · prototype

```
FRigInfluenceMapPerEvent & IControlRigEditorAssetInterface::GetInfluences()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43879"></a>

## IControlRigEditorAssetInterface::GetHierarchyController

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 260 · function

```
URigHierarchyController * IControlRigEditorAssetInterface::GetHierarchyController()
```

AST · строки 260–260

```
260 Возвращает GetHierarchy()->GetController(true)
```

<a id="sym-43880"></a>

## IControlRigEditorAssetInterface::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 262 · prototype

```
FModularRigModel & IControlRigEditorAssetInterface::GetModularRigModel()
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43881"></a>

## IControlRigEditorAssetInterface::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 263 · function

```
const FModularRigModel & IControlRigEditorAssetInterface::GetModularRigModel() const
```

Границы Ctags · строки 263–263

```
263 Возвращает const_cast<IControlRigEditorAssetInterface*>(this)->GetModularRigModel()
```

<a id="sym-43882"></a>

## IControlRigEditorAssetInterface::GetModularRigController

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 265 · prototype

```
UE_API UModularRigController * IControlRigEditorAssetInterface::GetModularRigController()
```

[Разбор связанной реализации](symbols-0044.md#sym-43509)

<a id="sym-43883"></a>

## IControlRigEditorAssetInterface::RecompileModularRig

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 267 · prototype

```
UE_API void IControlRigEditorAssetInterface::RecompileModularRig()
```

[Разбор связанной реализации](symbols-0044.md#sym-43510)

<a id="sym-43884"></a>

## IControlRigEditorAssetInterface::SetControlRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 270 · prototype

```
void IControlRigEditorAssetInterface::SetControlRigType(EControlRigType InType)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43885"></a>

## IControlRigEditorAssetInterface::GetControlRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 271 · prototype

```
EControlRigType IControlRigEditorAssetInterface::GetControlRigType() const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43886"></a>

## IControlRigEditorAssetInterface::SetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 273 · prototype

```
void IControlRigEditorAssetInterface::SetItemTypeDisplayName(FName InName)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43887"></a>

## IControlRigEditorAssetInterface::GetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 274 · prototype

```
FName IControlRigEditorAssetInterface::GetItemTypeDisplayName() const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43888"></a>

## IControlRigEditorAssetInterface::GetSupportsInversion

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 279 · prototype

```
bool & IControlRigEditorAssetInterface::GetSupportsInversion()
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43889"></a>

## IControlRigEditorAssetInterface::GetSupportsControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 282 · prototype

```
bool & IControlRigEditorAssetInterface::GetSupportsControls()
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43890"></a>

## IControlRigEditorAssetInterface::GetPreviewSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 286 · prototype

```
TSoftObjectPtr<USkeletalMesh> IControlRigEditorAssetInterface::GetPreviewSkeletalMesh() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43891"></a>

## IControlRigEditorAssetInterface::GetSourceHierarchyImport

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 290 · prototype

```
TSoftObjectPtr<UObject> & IControlRigEditorAssetInterface::GetSourceHierarchyImport()
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43892"></a>

## IControlRigEditorAssetInterface::GetSourceCurveImport

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 293 · prototype

```
TSoftObjectPtr<UObject> & IControlRigEditorAssetInterface::GetSourceCurveImport()
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43893"></a>

## IControlRigEditorAssetInterface::GetExposesAnimatableControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 296 · prototype

```
bool & IControlRigEditorAssetInterface::GetExposesAnimatableControls()
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43894"></a>

## IControlRigEditorAssetInterface::GetAllowMultipleInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 300 · prototype

```
bool & IControlRigEditorAssetInterface::GetAllowMultipleInstances()
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43895"></a>

## IControlRigEditorAssetInterface::PathDomainSpecificContentOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 306 · prototype

```
void IControlRigEditorAssetInterface::PathDomainSpecificContentOnLoad()
```

[Разбор связанной реализации](symbols-0044.md#sym-43513)

<a id="sym-43896"></a>

## IControlRigEditorAssetInterface::GetBackwardsCompatibilityPublicFunctions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 307 · prototype

```
void IControlRigEditorAssetInterface::GetBackwardsCompatibilityPublicFunctions(TArray<FName> & BackwardsCompatiblePublicFunctions,TMap<URigVMLibraryNode *,FRigVMGraphFunctionHeader> & OldHeaders)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43897"></a>

## IControlRigEditorAssetInterface::PatchRigElementKeyCacheOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 308 · prototype

```
void IControlRigEditorAssetInterface::PatchRigElementKeyCacheOnLoad()
```

[Разбор связанной реализации](symbols-0044.md#sym-43514)

<a id="sym-43898"></a>

## IControlRigEditorAssetInterface::PatchPropagateToChildren

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 309 · prototype

```
void IControlRigEditorAssetInterface::PatchPropagateToChildren()
```

[Разбор связанной реализации](symbols-0044.md#sym-43515)

<a id="sym-43899"></a>

## IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 312 · prototype

```
void IControlRigEditorAssetInterface::CreateMemberVariablesOnLoad()
```

[Разбор связанной реализации](symbols-0044.md#sym-43519)

<a id="sym-43900"></a>

## IControlRigEditorAssetInterface::PatchVariableNodesOnLoad

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 313 · prototype

```
void IControlRigEditorAssetInterface::PatchVariableNodesOnLoad()
```

[Разбор связанной реализации](symbols-0044.md#sym-43523)

<a id="sym-43901"></a>

## IControlRigEditorAssetInterface::UpdateElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 316 · prototype

```
UE_API void IControlRigEditorAssetInterface::UpdateElementKeyRedirector(UControlRig * InControlRig) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43526)

<a id="sym-43902"></a>

## IControlRigEditorAssetInterface::PropagatePoseFromInstanceToBP

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 317 · prototype

```
UE_API void IControlRigEditorAssetInterface::PropagatePoseFromInstanceToBP(UControlRig * InControlRig) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43527)

<a id="sym-43903"></a>

## IControlRigEditorAssetInterface::PropagatePoseFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 318 · prototype

```
UE_API void IControlRigEditorAssetInterface::PropagatePoseFromBPToInstances() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43528)

<a id="sym-43904"></a>

## IControlRigEditorAssetInterface::PropagateHierarchyFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 319 · prototype

```
UE_API void IControlRigEditorAssetInterface::PropagateHierarchyFromBPToInstances() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43529)

<a id="sym-43905"></a>

## IControlRigEditorAssetInterface::PropagateDrawInstructionsFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 320 · prototype

```
UE_API void IControlRigEditorAssetInterface::PropagateDrawInstructionsFromBPToInstances() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43530)

<a id="sym-43906"></a>

## IControlRigEditorAssetInterface::PropagatePropertyFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 321 · prototype

```
void IControlRigEditorAssetInterface::PropagatePropertyFromBPToInstances(FRigElementKey InRigElement,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43531)

<a id="sym-43907"></a>

## IControlRigEditorAssetInterface::PropagatePropertyFromInstanceToBP

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 322 · prototype

```
void IControlRigEditorAssetInterface::PropagatePropertyFromInstanceToBP(FRigElementKey InRigElement,const FProperty * InProperty,UControlRig * InInstance) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43532)

<a id="sym-43908"></a>

## IControlRigEditorAssetInterface::PropagateModuleHierarchyFromBPToInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 323 · prototype

```
UE_API void IControlRigEditorAssetInterface::PropagateModuleHierarchyFromBPToInstances() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43533)

<a id="sym-43909"></a>

## IControlRigEditorAssetInterface::UpdateModularDependencyDelegates

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 324 · prototype

```
void IControlRigEditorAssetInterface::UpdateModularDependencyDelegates()
```

[Разбор связанной реализации](symbols-0044.md#sym-43534)

<a id="sym-43910"></a>

## IControlRigEditorAssetInterface::OnModularDependencyVMCompiled

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 325 · prototype

```
void IControlRigEditorAssetInterface::OnModularDependencyVMCompiled(UObject * InBlueprint,URigVM * InVM,FRigVMExtendedExecuteContext & InExecuteContext)
```

[Разбор связанной реализации](symbols-0044.md#sym-43538)

<a id="sym-43911"></a>

## IControlRigEditorAssetInterface::OnModularDependencyChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 326 · prototype

```
void IControlRigEditorAssetInterface::OnModularDependencyChanged(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0044.md#sym-43539)

<a id="sym-43912"></a>

## IControlRigEditorAssetInterface::RequestConstructionOnAllModules

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 327 · prototype

```
void IControlRigEditorAssetInterface::RequestConstructionOnAllModules()
```

[Разбор связанной реализации](symbols-0044.md#sym-43540)

<a id="sym-43913"></a>

## IControlRigEditorAssetInterface::RefreshModuleVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 328 · prototype

```
UE_API void IControlRigEditorAssetInterface::RefreshModuleVariables()
```

[Разбор связанной реализации](symbols-0044.md#sym-43541)

<a id="sym-43914"></a>

## IControlRigEditorAssetInterface::RefreshModuleVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 329 · prototype

```
UE_API void IControlRigEditorAssetInterface::RefreshModuleVariables(const FRigModuleReference * InModule)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2600](symbols-0044.md#sym-43539)

<a id="sym-43915"></a>

## IControlRigEditorAssetInterface::RefreshModuleConnectors

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 330 · prototype

```
UE_API void IControlRigEditorAssetInterface::RefreshModuleConnectors()
```

[Разбор связанной реализации](symbols-0044.md#sym-43542)

<a id="sym-43916"></a>

## IControlRigEditorAssetInterface::RefreshModuleConnectors

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 331 · prototype

```
UE_API void IControlRigEditorAssetInterface::RefreshModuleConnectors(const FRigModuleReference * InModule,bool bPropagateHierarchy=true)
```

[Разбор связанной реализации](symbols-0044.md#sym-43544)

<a id="sym-43917"></a>

## IControlRigEditorAssetInterface::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 338 · function

```
FRigHierarchyModifiedEvent & IControlRigEditorAssetInterface::OnHierarchyModified()
```

Границы Ctags · строки 338–338

```
338 Возвращает HierarchyModifiedEvent
```

<a id="sym-43918"></a>

## IControlRigEditorAssetInterface::OnModularRigPreCompiled

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 340 · function

```
FOnRigVMRefreshEditorEvent & IControlRigEditorAssetInterface::OnModularRigPreCompiled()
```

Границы Ctags · строки 340–340

```
340 Возвращает ModularRigPreCompiled
```

<a id="sym-43919"></a>

## IControlRigEditorAssetInterface::OnModularRigCompiled

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 341 · function

```
FOnRigVMRefreshEditorEvent & IControlRigEditorAssetInterface::OnModularRigCompiled()
```

Границы Ctags · строки 341–341

```
341 Возвращает ModularRigCompiled
```

<a id="sym-43920"></a>

## IControlRigEditorAssetInterface::GetValidator

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 345 · prototype

```
TObjectPtr<UControlRigValidator> & IControlRigEditorAssetInterface::GetValidator()
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43921"></a>

## IControlRigEditorAssetInterface::HandleHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 354 · prototype

```
void IControlRigEditorAssetInterface::HandleHierarchyModified(ERigHierarchyNotification InNotification,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0044.md#sym-43547)

<a id="sym-43922"></a>

## IControlRigEditorAssetInterface::HandleHierarchyElementKeyChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 355 · prototype

```
void IControlRigEditorAssetInterface::HandleHierarchyElementKeyChanged(const FRigElementKey & InOldKey,const FRigElementKey & InNewKey)
```

[Разбор связанной реализации](symbols-0044.md#sym-43548)

<a id="sym-43923"></a>

## IControlRigEditorAssetInterface::HandleHierarchyComponentKeyChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 356 · prototype

```
void IControlRigEditorAssetInterface::HandleHierarchyComponentKeyChanged(const FRigComponentKey & InOldKey,const FRigComponentKey & InNewKey)
```

[Разбор связанной реализации](symbols-0044.md#sym-43549)

<a id="sym-43924"></a>

## IControlRigEditorAssetInterface::HandleRigModulesModified

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 358 · prototype

```
void IControlRigEditorAssetInterface::HandleRigModulesModified(EModularRigNotification InNotification,const FRigModuleReference * InModule)
```

[Разбор связанной реализации](symbols-0044.md#sym-43550)

<a id="sym-43925"></a>

## IControlRigEditorAssetInterface::HandlePackageDone

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 361 · prototype

```
void IControlRigEditorAssetInterface::HandlePackageDone()
```

[Разбор связанной реализации](symbols-0044.md#sym-43483)

<a id="sym-43926"></a>

## IControlRigEditorAssetInterface::HandleConfigureRigVMController

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 362 · prototype

```
void IControlRigEditorAssetInterface::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

[Разбор связанной реализации](symbols-0044.md#sym-43485)

<a id="sym-43927"></a>

## IControlRigEditorAssetInterface::UpdateConnectionMapAfterRename

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 365 · prototype

```
void IControlRigEditorAssetInterface::UpdateConnectionMapAfterRename(const FString & InOldModuleName)
```

[Разбор связанной реализации](symbols-0044.md#sym-43487)

<a id="sym-43928"></a>

## IControlRigEditorAssetInterface::FControlValueScope::FControlValueScope

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 373 · prototype

```
UE_API IControlRigEditorAssetInterface::FControlValueScope::FControlValueScope(FControlRigAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0044.md#sym-43551)

<a id="sym-43929"></a>

## IControlRigEditorAssetInterface::FControlValueScope::~FControlValueScope

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 374 · prototype

```
UE_API IControlRigEditorAssetInterface::FControlValueScope::~FControlValueScope()
```

[Разбор связанной реализации](symbols-0044.md#sym-43552)

<a id="sym-43930"></a>

## IControlRigEditorAssetInterface::GetDebugBoneRadius

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 382 · prototype

```
float & IControlRigEditorAssetInterface::GetDebugBoneRadius()
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-43931"></a>

## UControlRigEditorAsset::GetRigVMAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 434 · function

```
FRigVMEditorAssetInterfacePtr UControlRigEditorAsset::GetRigVMAssetInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 434–434

```
434 Возвращает this
```

<a id="sym-43932"></a>

## UControlRigEditorAsset::GetRigVMSchemaClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 437 · function

```
UClass * UControlRigEditorAsset::GetRigVMSchemaClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMSchemaClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–437

```
437 Возвращает IControlRigEditorAssetInterface::GetRigVMSchemaClass()
```

<a id="sym-43933"></a>

## UControlRigEditorAsset::GetRigVMExecuteContextStruct

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 438 · function

```
UScriptStruct * UControlRigEditorAsset::GetRigVMExecuteContextStruct() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMExecuteContextStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–438

```
438 Возвращает IControlRigEditorAssetInterface::GetRigVMExecuteContextStruct()
```

<a id="sym-43934"></a>

## UControlRigEditorAsset::GetRigVMEdGraphClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 439 · function

```
UClass * UControlRigEditorAsset::GetRigVMEdGraphClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMEdGraphClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–439

```
439 Возвращает IControlRigEditorAssetInterface::GetRigVMEdGraphClass()
```

<a id="sym-43935"></a>

## UControlRigEditorAsset::GetRigVMEdGraphNodeClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 440 · function

```
UClass * UControlRigEditorAsset::GetRigVMEdGraphNodeClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMEdGraphNodeClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–440

```
440 Возвращает IControlRigEditorAssetInterface::GetRigVMEdGraphNodeClass()
```

<a id="sym-43936"></a>

## UControlRigEditorAsset::GetRigVMEdGraphSchemaClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 441 · function

```
UClass * UControlRigEditorAsset::GetRigVMEdGraphSchemaClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMEdGraphSchemaClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–441

```
441 Возвращает IControlRigEditorAssetInterface::GetRigVMEdGraphSchemaClass()
```

<a id="sym-43937"></a>

## UControlRigEditorAsset::GetRigVMEditorSettingsClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 442 · function

```
UClass * UControlRigEditorAsset::GetRigVMEditorSettingsClass() const
```

Возвращает результат IControlRigEditorAssetInterface::GetRigVMEditorSettingsClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–442

```
442 Возвращает IControlRigEditorAssetInterface::GetRigVMEditorSettingsClass()
```

<a id="sym-43938"></a>

## UControlRigEditorAsset::SetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 447 · function

```
void UControlRigEditorAsset::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

Возвращает результат IControlRigEditorAssetInterface::SetPreviewMesh с аргументами PreviewMesh, bMarkAsDirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–447

```
447 Возвращает IControlRigEditorAssetInterface::SetPreviewMesh(PreviewMesh, bMarkAsDirty)
```

<a id="sym-43939"></a>

## UControlRigEditorAsset::GetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 448 · function

```
USkeletalMesh * UControlRigEditorAsset::GetPreviewMesh() const
```

Возвращает результат IControlRigEditorAssetInterface::GetPreviewMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает IControlRigEditorAssetInterface::GetPreviewMesh()
```

<a id="sym-43940"></a>

## UControlRigEditorAsset::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 452 · prototype

```
UE_API URigHierarchy * UControlRigEditorAsset::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43553)

Комментарий исходника

```
IRigHierarchyProvider Overrides Begins
```

<a id="sym-43941"></a>

## UControlRigEditorAsset::PreSave

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 456 · prototype

```
void UControlRigEditorAsset::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0044.md#sym-43554)

<a id="sym-43942"></a>

## UControlRigEditorAsset::PostRename

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 457 · prototype

```
void UControlRigEditorAsset::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0044.md#sym-43555)

<a id="sym-43943"></a>

## UControlRigEditorAsset::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 460 · function

```
FControlRigAssetStrongReference UControlRigEditorAsset::GetControlRigAssetReference() const
```

AST · строки 460–460

```
460 Возвращает FControlRigAssetStrongReference(GetRuntimeAsset())
```

<a id="sym-43944"></a>

## UControlRigEditorAsset::RequiresForceLoadMembersSuper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 461 · function

```
bool UControlRigEditorAsset::RequiresForceLoadMembersSuper(UObject * InObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 461–461

```
461 Возвращает true
```

<a id="sym-43945"></a>

## UControlRigEditorAsset::SerializeSuper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 462 · function

```
void UControlRigEditorAsset::SerializeSuper(FArchive & Ar)
```

Передаёт управление UObject::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 462–462

```
462 Вызывает UObject::Serialize(Ar)
```

<a id="sym-43946"></a>

## UControlRigEditorAsset::SetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 463 · prototype

```
void UControlRigEditorAsset::SetHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

[Разбор связанной реализации](symbols-0044.md#sym-43556)

<a id="sym-43947"></a>

## UControlRigEditorAsset::CompileBlueprint

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 464 · prototype

```
FCompilerResultsLog UControlRigEditorAsset::CompileBlueprint()
```

[Разбор связанной реализации](symbols-0044.md#sym-43557)

<a id="sym-43948"></a>

## UControlRigEditorAsset::GetModularRigSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 465 · prototype

```
FModularRigSettings & UControlRigEditorAsset::GetModularRigSettings()
```

[Разбор связанной реализации](symbols-0044.md#sym-43558)

<a id="sym-43949"></a>

## UControlRigEditorAsset::GetHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 466 · prototype

```
FRigHierarchySettings & UControlRigEditorAsset::GetHierarchySettings()
```

[Разбор связанной реализации](symbols-0044.md#sym-43559)

<a id="sym-43950"></a>

## UControlRigEditorAsset::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 467 · prototype

```
FRigModuleSettings & UControlRigEditorAsset::GetRigModuleSettings()
```

[Разбор связанной реализации](symbols-0044.md#sym-43560)

<a id="sym-43951"></a>

## UControlRigEditorAsset::SetCustomThumbnail

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 468 · prototype

```
void UControlRigEditorAsset::SetCustomThumbnail(FString InThumbnail)
```

[Разбор связанной реализации](symbols-0044.md#sym-43561)

<a id="sym-43952"></a>

## UControlRigEditorAsset::GetCustomThumbnail

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 469 · prototype

```
FString UControlRigEditorAsset::GetCustomThumbnail() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43562)

<a id="sym-43953"></a>

## UControlRigEditorAsset::GetModuleReferenceData

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 470 · prototype

```
TArray<FModuleReferenceData> & UControlRigEditorAsset::GetModuleReferenceData()
```

[Разбор связанной реализации](symbols-0044.md#sym-43563)

<a id="sym-43954"></a>

## UControlRigEditorAsset::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 471 · prototype

```
TMap<FRigElementKey,FRigElementKeyCollection> & UControlRigEditorAsset::GetArrayConnectionMap()
```

[Разбор связанной реализации](symbols-0044.md#sym-43564)

<a id="sym-43955"></a>

## UControlRigEditorAsset::GetInfluences

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 472 · prototype

```
FRigInfluenceMapPerEvent & UControlRigEditorAsset::GetInfluences()
```

[Разбор связанной реализации](symbols-0044.md#sym-43565)

<a id="sym-43956"></a>

## UControlRigEditorAsset::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 473 · prototype

```
FModularRigModel & UControlRigEditorAsset::GetModularRigModel()
```

[Разбор связанной реализации](symbols-0044.md#sym-43566)

<a id="sym-43957"></a>

## UControlRigEditorAsset::SetControlRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 474 · prototype

```
void UControlRigEditorAsset::SetControlRigType(EControlRigType InType)
```

[Разбор связанной реализации](symbols-0044.md#sym-43567)

<a id="sym-43958"></a>

## UControlRigEditorAsset::GetControlRigType

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 475 · prototype

```
EControlRigType UControlRigEditorAsset::GetControlRigType() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43568)

<a id="sym-43959"></a>

## UControlRigEditorAsset::SetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 476 · prototype

```
void UControlRigEditorAsset::SetItemTypeDisplayName(FName InName)
```

[Разбор связанной реализации](symbols-0044.md#sym-43569)

<a id="sym-43960"></a>

## UControlRigEditorAsset::GetItemTypeDisplayName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 477 · prototype

```
FName UControlRigEditorAsset::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43570)

<a id="sym-43961"></a>

## UControlRigEditorAsset::GetSupportsInversion

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 478 · prototype

```
bool & UControlRigEditorAsset::GetSupportsInversion()
```

[Разбор связанной реализации](symbols-0044.md#sym-43571)

<a id="sym-43962"></a>

## UControlRigEditorAsset::GetSupportsControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 479 · prototype

```
bool & UControlRigEditorAsset::GetSupportsControls()
```

[Разбор связанной реализации](symbols-0044.md#sym-43572)

<a id="sym-43963"></a>

## UControlRigEditorAsset::GetPreviewSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 480 · prototype

```
TSoftObjectPtr<USkeletalMesh> UControlRigEditorAsset::GetPreviewSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43573)

<a id="sym-43964"></a>

## UControlRigEditorAsset::GetSourceHierarchyImport

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 481 · prototype

```
TSoftObjectPtr<UObject> & UControlRigEditorAsset::GetSourceHierarchyImport()
```

[Разбор связанной реализации](symbols-0044.md#sym-43574)

<a id="sym-43965"></a>

## UControlRigEditorAsset::GetSourceCurveImport

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 482 · prototype

```
TSoftObjectPtr<UObject> & UControlRigEditorAsset::GetSourceCurveImport()
```

[Разбор связанной реализации](symbols-0044.md#sym-43575)

<a id="sym-43966"></a>

## UControlRigEditorAsset::GetExposesAnimatableControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 483 · prototype

```
bool & UControlRigEditorAsset::GetExposesAnimatableControls()
```

[Разбор связанной реализации](symbols-0044.md#sym-43576)

<a id="sym-43967"></a>

## UControlRigEditorAsset::GetAllowMultipleInstances

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 484 · prototype

```
bool & UControlRigEditorAsset::GetAllowMultipleInstances()
```

[Разбор связанной реализации](symbols-0044.md#sym-43577)

<a id="sym-43968"></a>

## UControlRigEditorAsset::GetBackwardsCompatibilityPublicFunctions

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 485 · function

```
void UControlRigEditorAsset::GetBackwardsCompatibilityPublicFunctions(TArray<FName> & BackwardsCompatiblePublicFunctions,TMap<URigVMLibraryNode *,FRigVMGraphFunctionHeader> & OldHeaders)
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-43969"></a>

## UControlRigEditorAsset::GetValidator

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 486 · prototype

```
TObjectPtr<UControlRigValidator> & UControlRigEditorAsset::GetValidator()
```

[Разбор связанной реализации](symbols-0044.md#sym-43578)

<a id="sym-43970"></a>

## UControlRigEditorAsset::GetDebugBoneRadius

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 487 · prototype

```
float & UControlRigEditorAsset::GetDebugBoneRadius()
```

[Разбор связанной реализации](symbols-0044.md#sym-43579)

<a id="sym-43971"></a>

## UControlRigEditorAsset::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 488 · prototype

```
TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & UControlRigEditorAsset::GetShapeLibraries()
```

[Разбор связанной реализации](symbols-0044.md#sym-43580)

<a id="sym-43972"></a>

## UControlRigEditorAsset::GetDefaultHierarchyOuter

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 489 · prototype

```
UObject * UControlRigEditorAsset::GetDefaultHierarchyOuter()
```

[Разбор связанной реализации](symbols-0044.md#sym-43581)

<a id="sym-43973"></a>

## UControlRigEditorAsset::GetPanelPinFactoryName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 490 · function

```
const FLazyName & UControlRigEditorAsset::GetPanelPinFactoryName() const
```

Возвращает результат IControlRigEditorAssetInterface::GetPanelPinFactoryName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 490–490

```
490 Возвращает IControlRigEditorAssetInterface::GetPanelPinFactoryName()
```

<a id="sym-43974"></a>

## UControlRigEditorAsset::SetPreviewMeshImpl

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 491 · prototype

```
void UControlRigEditorAsset::SetPreviewMeshImpl(USkeletalMesh * PreviewMesh)
```

[Разбор связанной реализации](symbols-0044.md#sym-43582)

<a id="sym-43975"></a>

## UControlRigEditorAsset::GetOuterForModularModel

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 492 · function

```
UObject * UControlRigEditorAsset::GetOuterForModularModel()
```

Возвращает результат GetOuter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–492

```
492 Возвращает GetOuter()
```

<a id="sym-43976"></a>

## UControlRigEditorAsset::GeneratePythonCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 494 · function

```
TArray<FString> UControlRigEditorAsset::GeneratePythonCommands()
```

Возвращает результат IControlRigEditorAssetInterface::GeneratePythonCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–494

```
494 Возвращает IControlRigEditorAssetInterface::GeneratePythonCommands()
```

<a id="sym-43977"></a>

## UControlRigEditorAsset::GeneratePythonContextCommands

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 495 · prototype

```
TArray<FString> UControlRigEditorAsset::GeneratePythonContextCommands(const FString InNewBlueprintName,bool bCreateAsset)
```

[Разбор связанной реализации](symbols-0044.md#sym-43583)

<a id="sym-43978"></a>

## UControlRigEditorAsset::HandlePackageDone

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 498 · function

```
void UControlRigEditorAsset::HandlePackageDone()
```

Возвращает результат IControlRigEditorAssetInterface::HandlePackageDone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает IControlRigEditorAssetInterface::HandlePackageDone()
```

<a id="sym-43979"></a>

## UControlRigEditorAsset::HandlePackageDoneSuper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 499 · function

```
void UControlRigEditorAsset::HandlePackageDoneSuper()
```

Возвращает результат URigVMEditorAsset::HandlePackageDone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–499

```
499 Возвращает URigVMEditorAsset::HandlePackageDone()
```

<a id="sym-43980"></a>

## UControlRigEditorAsset::HandleConfigureRigVMController

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 500 · function

```
void UControlRigEditorAsset::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

Передаёт управление IControlRigEditorAssetInterface::HandleConfigureRigVMController с аргументами InClient, InControllerToConfigure. Сам вызов записан как отдельная инструкция.

AST · строки 500–500

```
500 Вызывает IControlRigEditorAssetInterface::HandleConfigureRigVMController(InClient, InControllerToConfigure)
```

<a id="sym-43981"></a>

## UControlRigEditorAsset::GetEditorModule

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigEditorAsset.h, строка 505 · prototype

```
IRigVMEditorModule * UControlRigEditorAsset::GetEditorModule() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43584)

<a id="sym-43982"></a>

## FControlRigIOMapping::DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 23 · prototype

```
FControlRigIOMapping::DECLARE_DELEGATE_RetVal(USkeleton *,FOnGetTargetSkeleton)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (USkeleton *,FOnGetTargetSkeleton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-43983"></a>

## FControlRigIOMapping::DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 24 · prototype

```
FControlRigIOMapping::DECLARE_DELEGATE_RetVal(FControlRigAssetStrongReference,FOnGetTargetAssetReference)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FControlRigAssetStrongReference,FOnGetTargetAssetReference). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-43984"></a>

## FControlRigIOMapping::DECLARE_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 25 · prototype

```
FControlRigIOMapping::DECLARE_DELEGATE_TwoParams(FOnPinCheckStateChanged,ECheckBoxState,FName)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPinCheckStateChanged,ECheckBoxState,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-43985"></a>

## FControlRigIOMapping::DECLARE_DELEGATE_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 26 · prototype

```
FControlRigIOMapping::DECLARE_DELEGATE_ThreeParams(FOnVariableMappingChanged,const FName &,const FName &,bool)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVariableMappingChanged,const FName &,const FName &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-43986"></a>

## FControlRigIOMapping::FControlRigIOMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 28 · prototype

```
FControlRigIOMapping::FControlRigIOMapping()
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-43987"></a>

## FControlRigIOMapping::FControlRigIOMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 29 · prototype

```
UE_API FControlRigIOMapping::FControlRigIOMapping(TMap<FName,FName> & InInputMapping,TMap<FName,FName> & InOutputMapping,TArray<FOptionalPinFromProperty> & InCustomPinProperties)
```

[Разбор связанной реализации](symbols-0044.md#sym-43593)

<a id="sym-43988"></a>

## FControlRigIOMapping::~FControlRigIOMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 30 · prototype

```
UE_API FControlRigIOMapping::~FControlRigIOMapping()
```

[Разбор связанной реализации](symbols-0044.md#sym-43594)

<a id="sym-43989"></a>

## FControlRigIOMapping::FRigControlsData::FRigControlsData

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 44 · prototype

```
FControlRigIOMapping::FRigControlsData::FRigControlsData()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-43990"></a>

## FControlRigIOMapping::FRigControlsData::GetControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 46 · prototype

```
UE_API const TArray<FControlsInfo> & FControlRigIOMapping::FRigControlsData::GetControls(const FControlRigAssetStrongReference & ControlRigAssetReference,USkeleton * TargetSkeleton) const
```

Реализация для этой записи пока не установлена.

<a id="sym-43991"></a>

## FControlRigIOMapping::CreateVariableMappingWidget

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 54 · prototype

```
UE_API bool FControlRigIOMapping::CreateVariableMappingWidget(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0044.md#sym-43595)

<a id="sym-43992"></a>

## FControlRigIOMapping::GetInputVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 56 · function

```
const TMap<FName,FRigVMExternalVariable> & FControlRigIOMapping::GetInputVariables() const
```

Границы Ctags · строки 56–59

```
58 Возвращает InputVariables
```

<a id="sym-43993"></a>

## FControlRigIOMapping::GetOutputVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 60 · function

```
const TMap<FName,FRigVMExternalVariable> & FControlRigIOMapping::GetOutputVariables() const
```

Границы Ctags · строки 60–63

```
62 Возвращает OutputVariables
```

<a id="sym-43994"></a>

## FControlRigIOMapping::GetControls

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 65 · prototype

```
UE_API const TArray<FControlRigIOMapping::FControlsInfo> & FControlRigIOMapping::GetControls() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43612)

<a id="sym-43995"></a>

## FControlRigIOMapping::RebuildExposedProperties

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 67 · prototype

```
UE_API void FControlRigIOMapping::RebuildExposedProperties()
```

[Разбор связанной реализации](symbols-0044.md#sym-43596)

<a id="sym-43996"></a>

## FControlRigIOMapping::GetOnGetTargetSkeletonDelegate

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 69 · function

```
FOnGetTargetSkeleton & FControlRigIOMapping::GetOnGetTargetSkeletonDelegate()
```

Границы Ctags · строки 69–72

```
71 Возвращает OnGetTargetSkeletonDelegate
```

<a id="sym-43997"></a>

## FControlRigIOMapping::GetOnGetTargetAssetReferenceDelegate

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 74 · function

```
FOnGetTargetAssetReference & FControlRigIOMapping::GetOnGetTargetAssetReferenceDelegate()
```

Границы Ctags · строки 74–77

```
76 Возвращает OnGetTargetAssetReferenceDelegate
```

<a id="sym-43998"></a>

## FControlRigIOMapping::GetOnPinCheckStateChangedDelegate

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 79 · function

```
FOnPinCheckStateChanged & FControlRigIOMapping::GetOnPinCheckStateChangedDelegate()
```

Границы Ctags · строки 79–82

```
81 Возвращает OnPinCheckStateChangedDelegate
```

<a id="sym-43999"></a>

## FControlRigIOMapping::GetOnVariableMappingChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 84 · function

```
FOnVariableMappingChanged & FControlRigIOMapping::GetOnVariableMappingChanged()
```

Границы Ctags · строки 84–87

```
86 Возвращает OnVariableMappingChangedDelegate
```

<a id="sym-44000"></a>

## FControlRigIOMapping::IsInputProperty

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 89 · prototype

```
UE_API bool FControlRigIOMapping::IsInputProperty(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43599)

