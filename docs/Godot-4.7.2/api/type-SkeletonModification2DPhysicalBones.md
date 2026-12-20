# SkeletonModification2DPhysicalBones

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModification2D](type-SkeletonModification2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModification2DPhysicalBones.xml)

Модификация, которая применяет преобразования узлов [PhysicalBone2D](type-PhysicalBone2D.md) к узлам [Bone2D](type-Bone2D.md).

Эта модификация берет преобразования узлов [PhysicalBone2D](type-PhysicalBone2D.md) и применяет их к узлам [Bone2D](type-Bone2D.md). Это позволяет узлам [Bone2D](type-Bone2D.md) реагировать на физику благодаря связанным узлам [PhysicalBone2D](type-PhysicalBone2D.md).

**experimental** Физические кости могут быть изменены в будущем, чтобы выполнять обновление положения [Bone2D](type-Bone2D.md) самостоятельно, без необходимости использования этого ресурса.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-219ee44cbee7d2"></a>

### `fetch_physical_bones() → void`

[skeleton_modification_2d_physicalbones.cpp, строка 191](../source/scene/7df72204ad12bc.html#f8)

Очищает список узлов [PhysicalBone2D](type-PhysicalBone2D.md) и заполняет его всеми узлами [PhysicalBone2D](type-PhysicalBone2D.md), которые являются дочерними узлами [Skeleton2D](type-Skeleton2D.md).

<a id="entry-d01f8b84dc50f2"></a>

### `get_physical_bone_node(joint_idx: int) → NodePath`

[skeleton_modification_2d_physicalbones.cpp, строка 273](../source/scene/7df72204ad12bc.html#f13)

Модификаторы `const`

Возвращает узел [PhysicalBone2D](type-PhysicalBone2D.md) в `joint_idx`.

<a id="entry-236c82201ad8d7"></a>

### `set_physical_bone_node(joint_idx: int, physicalbone2d_node: NodePath) → void`

[skeleton_modification_2d_physicalbones.cpp, строка 267](../source/scene/7df72204ad12bc.html#f12)

Устанавливает узел [PhysicalBone2D](type-PhysicalBone2D.md) в `joint_idx`.
**Примечание:** Это просто индекс, используемый для этой модификации, а не индекс кости, используемый в [Skeleton2D](type-Skeleton2D.md).

<a id="entry-5a3698937eddfd"></a>

### `start_simulation(bones: StringName[] = []) → void`

[skeleton_modification_2d_physicalbones.cpp, строка 219](../source/scene/7df72204ad12bc.html#f9)

Сообщите узлам [PhysicalBone2D](type-PhysicalBone2D.md) начать симуляцию и взаимодействие с физическим миром.
При желании в эту функцию можно передать массив имен костей, и это приведет к тому, что только узлы [PhysicalBone2D](type-PhysicalBone2D.md) с этими именами начнут симуляцию.

<a id="entry-43186ee9584c97"></a>

### `stop_simulation(bones: StringName[] = []) → void`

[skeleton_modification_2d_physicalbones.cpp, строка 229](../source/scene/7df72204ad12bc.html#f10)

Сообщите узлам [PhysicalBone2D](type-PhysicalBone2D.md) прекратить симуляцию и взаимодействие с физическим миром.
При желании в эту функцию можно передать массив имен костей, и это приведет к тому, что только узлы [PhysicalBone2D](type-PhysicalBone2D.md) с этими именами прекратят симуляцию.

## Свойства

<a id="entry-15a2cd6485b30a"></a>

### `physical_bone_chain_length`

Тип `int` · Запись `set_physical_bone_chain_length` · Чтение `get_physical_bone_chain_length` · По умолчанию `0`

Количество узлов [PhysicalBone2D](type-PhysicalBone2D.md), связанных в этой модификации.

## Дополнительные методы в дампе Windows

<a id="entry-6477f2dc46b61e"></a>

### `set_physical_bone_chain_length(length: int) → void`

[skeleton_modification_2d_physicalbones.cpp, строка 185](../source/scene/7df72204ad12bc.html#f7)

Записывает значение свойства `physical_bone_chain_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dceb5e1d1142fb"></a>

### `get_physical_bone_chain_length() → int`

[skeleton_modification_2d_physicalbones.cpp, строка 181](../source/scene/7df72204ad12bc.html#f6)

Возвращает значение свойства `physical_bone_chain_length`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/2d/skeleton/skeleton_modification_2d_physicalbones.cpp](../source/scene/7df72204ad12bc.html)
