# SkeletonProfileHumanoid

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonProfile](type-SkeletonProfile.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonProfileHumanoid.xml)

Предустановка гуманоида [SkeletonProfile](type-SkeletonProfile.md).

[SkeletonProfile](type-SkeletonProfile.md) — это предустановка, оптимизированная для человеческой формы. Она существует для стандартизации, поэтому все параметры доступны только для чтения.
Профиль скелета гуманоида содержит 56 костей, разделенных на 4 группы: `"Body"`, `"Face"`, `"LeftHand"` и `"RightHand"`. Он имеет следующую структуру:


```
Root
└─ Hips
    ├─ LeftUpperLeg
    │  └─ LeftLowerLeg
    │     └─ LeftFoot
    │        └─ LeftToes
    ├─ RightUpperLeg
    │  └─ RightLowerLeg
    │     └─ RightFoot
    │        └─ RightToes
    └─ Spine
        └─ Chest
            └─ UpperChest
                ├─ Neck
                │   └─ Head
                │       ├─ Jaw
                │       ├─ LeftEye
                │       └─ RightEye
                ├─ LeftShoulder
                │  └─ LeftUpperArm
                │     └─ LeftLowerArm
                │        └─ LeftHand
                │           ├─ LeftThumbMetacarpal
                │           │  └─ LeftThumbProximal
                │           │    └─ LeftThumbDistal
                │           ├─ LeftIndexProximal
                │           │  └─ LeftIndexIntermediate
                │           │    └─ LeftIndexDistal
                │           ├─ LeftMiddleProximal
                │           │  └─ LeftMiddleIntermediate
                │           │    └─ LeftMiddleDistal
                │           ├─ LeftRingProximal
                │           │  └─ LeftRingIntermediate
                │           │    └─ LeftRingDistal
                │           └─ LeftLittleProximal
                │              └─ LeftLittleIntermediate
                │                └─ LeftLittleDistal
                └─ RightShoulder
                   └─ RightUpperArm
                      └─ RightLowerArm
                         └─ RightHand
                            ├─ RightThumbMetacarpal
                            │  └─ RightThumbProximal
                            │     └─ RightThumbDistal
                            ├─ RightIndexProximal
                            │  └─ RightIndexIntermediate
                            │     └─ RightIndexDistal
                            ├─ RightMiddleProximal
                            │  └─ RightMiddleIntermediate
                            │     └─ RightMiddleDistal
                            ├─ RightRingProximal
                            │  └─ RightRingIntermediate
                            │     └─ RightRingDistal
                            └─ RightLittleProximal
                               └─ RightLittleIntermediate
                                 └─ RightLittleDistal
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Retargeting 3D Skeletons](../manual/tutorials/assets_pipeline/retargeting_3d_skeletons.html)

## Свойства

<a id="entry-9ea6380bc31dd6"></a>

### `bone_size`

Тип `int` · Запись `set_bone_size` · Чтение `get_bone_size` · Переопределяет `SkeletonProfile` · По умолчанию `56`

Свойство унаследовано от [SkeletonProfile](type-SkeletonProfile.md). Здесь приведено значение для SkeletonProfileHumanoid.

Количество костей в редакторе [BoneMap](type-BoneMap.md) раздела перенацеливания. Например, [SkeletonProfileHumanoid](type-SkeletonProfileHumanoid.md) имеет 56 костей.
Размер элементов в [BoneMap](type-BoneMap.md) обновляется при изменении этого свойства в назначенном ему [SkeletonProfile](type-SkeletonProfile.md).

<a id="entry-1cabbcea186b8a"></a>

### `group_size`

Тип `int` · Запись `set_group_size` · Чтение `get_group_size` · Переопределяет `SkeletonProfile` · По умолчанию `4`

Свойство унаследовано от [SkeletonProfile](type-SkeletonProfile.md). Здесь приведено значение для SkeletonProfileHumanoid.

Количество групп костей в редакторе [BoneMap](type-BoneMap.md) раздела перенацеливания. Например, [SkeletonProfileHumanoid](type-SkeletonProfileHumanoid.md) имеет 4 группы.
Это свойство существует для разделения списка костей на несколько разделов в редакторе.

<a id="entry-6fe4cb07080f0b"></a>

### `root_bone`

Тип `StringName` · Запись `set_root_bone` · Чтение `get_root_bone` · Переопределяет `SkeletonProfile` · По умолчанию `&"Root"`

Свойство унаследовано от [SkeletonProfile](type-SkeletonProfile.md). Здесь приведено значение для SkeletonProfileHumanoid.

Имя кости, которая будет использоваться как корневая кость в [AnimationTree](type-AnimationTree.md). Это должна быть кость родителя бедер, которая существует в начале координат мира.

<a id="entry-7870cac1f0f95e"></a>

### `scale_base_bone`

Тип `StringName` · Запись `set_scale_base_bone` · Чтение `get_scale_base_bone` · Переопределяет `SkeletonProfile` · По умолчанию `&"Hips"`

Свойство унаследовано от [SkeletonProfile](type-SkeletonProfile.md). Здесь приведено значение для SkeletonProfileHumanoid.

Имя кости, которое будет использовать высоту модели как коэффициент для нормализации. Например, [SkeletonProfileHumanoid](type-SkeletonProfileHumanoid.md) определяет ее как `Hips`.

## Реализация в исходниках

- [scene/resources/skeleton_profile.cpp](../source/scene/36fb4302d69282.html)
