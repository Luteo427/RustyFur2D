# Skeleton2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Skeleton2D.xml)

Родительский элемент иерархии [Bone2D](type-Bone2D.md), используемый для создания 2D-скелетной анимации.

[Skeleton2D](type-Skeleton2D.md) является родителем иерархии узлов [Bone2D](type-Bone2D.md). Он содержит ссылку на позу покоя каждого [Bone2D](type-Bone2D.md) и действует как единая точка доступа к его костям.
Чтобы настроить различные типы обратной кинематики для данного Skeleton2D, следует создать [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md). Обратная кинематика применяется путем увеличения `SkeletonModificationStack2D.modification_count` и создания желаемого количества модификаций.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D skeletons](../manual/tutorials/animation/2d_skeletons.html)

## Методы

<a id="entry-02051050737623"></a>

### `execute_modifications(delta: float, execution_mode: int) → void`

[skeleton_2d.cpp, строка 773](../source/scene/a5ab0c9351c2be.html#f41)

Выполняет все изменения в [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md), если они назначены Skeleton2D.

<a id="entry-2c6af031ce00c5"></a>

### `get_bone(idx: int) → Bone2D`

[skeleton_2d.cpp, строка 627](../source/scene/a5ab0c9351c2be.html#f31)

Возвращает [Bone2D](type-Bone2D.md) из иерархии узлов, родительской для Skeleton2D. Возвращаемый объект идентифицируется параметром `idx`. Кости индексируются путем спуска по иерархии узлов сверху вниз, добавляя потомков каждой ветви перед переходом к следующему сестринскому элементу.

<a id="entry-7d15e6e3efc33e"></a>

### `get_bone_count() → int`

[skeleton_2d.cpp, строка 616](../source/scene/a5ab0c9351c2be.html#f30)

Модификаторы `const`

Возвращает количество узлов [Bone2D](type-Bone2D.md) в иерархии узлов, являющихся родительскими для Skeleton2D.

<a id="entry-530e22dff2e051"></a>

### `get_bone_local_pose_override(bone_idx: int) → Transform2D`

[skeleton_2d.cpp, строка 747](../source/scene/a5ab0c9351c2be.html#f38)

Возвращает локальное преобразование переопределения позы для `bone_idx`.

<a id="entry-04a378dd02df8a"></a>

### `get_modification_stack() → SkeletonModificationStack2D`

[skeleton_2d.cpp, строка 769](../source/scene/a5ab0c9351c2be.html#f40)

Модификаторы `const`

Возвращает [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md), прикрепленный к данному скелету, если таковой существует.

<a id="entry-8fa51487cef1bd"></a>

### `get_skeleton() → RID`

[skeleton_2d.cpp, строка 736](../source/scene/a5ab0c9351c2be.html#f36)

Модификаторы `const`

Возвращает [RID](type-RID.md) экземпляра Skeleton2D.

<a id="entry-3aee3b36d62c44"></a>

### `set_bone_local_pose_override(bone_idx: int, override_pose: Transform2D, strength: float, persistent: bool) → void`

[skeleton_2d.cpp, строка 740](../source/scene/a5ab0c9351c2be.html#f37)

Устанавливает локальное преобразование позы, `override_pose`, для кости в `bone_idx`.
`strength` — это сила интерполяции, которая будет использоваться при применении позы, а `persistent` определяет, останется ли примененная поза.
**Примечание:** Преобразование позы должно быть локальным преобразованием относительно узла [Bone2D](type-Bone2D.md) в `bone_idx`!

<a id="entry-88d0ba48d1e518"></a>

### `set_modification_stack(modification_stack: SkeletonModificationStack2D) → void`

[skeleton_2d.cpp, строка 752](../source/scene/a5ab0c9351c2be.html#f39)

Устанавливает [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md), прикрепленный к этому скелету.

## Сигналы

<a id="entry-c7df70dd7def9e"></a>

### `bone_setup_changed()`

Вызывается при изменении настройки [Bone2D](type-Bone2D.md), прикрепленной к этим скелетам. В основном используется внутри скелета.

## Реализация в исходниках

- [scene/2d/skeleton_2d.cpp](../source/scene/a5ab0c9351c2be.html)
