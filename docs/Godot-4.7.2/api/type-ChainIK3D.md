# ChainIK3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [IKModifier3D](type-IKModifier3D.md) → [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ChainIK3D.xml)

[SkeletonModifier3D](type-SkeletonModifier3D.md) для применения обратной кинематики к цепочкам костей, содержащим произвольное количество костей.

Класс [SkeletonModifier3D](type-SkeletonModifier3D.md), который автоматически формирует список суставов из костей, расположенных между корневой и конечной костями.
**Примечание:** Все методы этого класса принимают параметр `index`. Он указывает, какую запись из списка настроек следует возвращать, если IK содержит несколько записей (например, `settings/<index>/root_bone_name`).

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-de2201b941ae2f"></a>

### `get_end_bone(index: int) → int`

[chain_ik_3d.cpp, строка 238](../source/scene/452ac893c14783.html#f11)

Модификаторы `const`

Возвращает индекс конечной кости цепочки костей.

<a id="entry-d91b58c4a349e7"></a>

### `get_end_bone_direction(index: int) → int`

[chain_ik_3d.cpp, строка 278](../source/scene/452ac893c14783.html#f15)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.BoneDirection`

Возвращает направление хвоста конечной кости цепочки костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-e077c7a09bda75"></a>

### `get_end_bone_length(index: int) → float`

[chain_ik_3d.cpp, строка 296](../source/scene/452ac893c14783.html#f17)

Модификаторы `const`

Возвращает длину хвостовой части конечной кости цепочки костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-1eaaeb910b89d1"></a>

### `get_end_bone_name(index: int) → String`

[chain_ik_3d.cpp, строка 214](../source/scene/452ac893c14783.html#f9)

Модификаторы `const`

Возвращает имя конечной кости цепочки костей.

<a id="entry-28bfd8ddf42dbf"></a>

### `get_joint_bone(index: int, joint: int) → int`

[chain_ik_3d.cpp, строка 326](../source/scene/452ac893c14783.html#f20)

Модификаторы `const`

Возвращает индекс кости в `joint` в списке суставов цепочки костей.

<a id="entry-46d6dce4c18db7"></a>

### `get_joint_bone_name(index: int, joint: int) → String`

[chain_ik_3d.cpp, строка 303](../source/scene/452ac893c14783.html#f18)

Модификаторы `const`

Возвращает имя кости в `joint` в списке суставов цепочки костей.

<a id="entry-eadaa3689c8d15"></a>

### `get_joint_count(index: int) → int`

[chain_ik_3d.cpp, строка 346](../source/scene/452ac893c14783.html#f23)

Модификаторы `const`

Возвращает количество суставов в списке суставов цепочки костей.

<a id="entry-88ddd4f1f5d46b"></a>

### `get_root_bone(index: int) → int`

[chain_ik_3d.cpp, строка 200](../source/scene/452ac893c14783.html#f7)

Модификаторы `const`

Возвращает индекс корневой кости цепочки костей.

<a id="entry-bb1b0cfe3d98e6"></a>

### `get_root_bone_name(index: int) → String`

[chain_ik_3d.cpp, строка 177](../source/scene/452ac893c14783.html#f5)

Модификаторы `const`

Возвращает имя корневой кости цепочки костей.

<a id="entry-cdeef7bd35e323"></a>

### `is_end_bone_extended(index: int) → bool`

[chain_ik_3d.cpp, строка 257](../source/scene/452ac893c14783.html#f13)

Модификаторы `const`

Возвращает `true`, если конечная кость удлинена и имеет хвост.

<a id="entry-bb354bdc5cfcbc"></a>

### `set_end_bone(index: int, bone: int) → void`

[chain_ik_3d.cpp, строка 219](../source/scene/452ac893c14783.html#f10)

Устанавливает индекс конечной кости в костной цепи.

<a id="entry-8597758c03e200"></a>

### `set_end_bone_direction(index: int, bone_direction: int) → void`

[chain_ik_3d.cpp, строка 262](../source/scene/452ac893c14783.html#f14)

Аргумент `bone_direction` · Перечисление `SkeletonModifier3D.BoneDirection`

Устанавливает направление хвоста конечной кости цепочки костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-3810e8096534a4"></a>

### `set_end_bone_length(index: int, length: float) → void`

[chain_ik_3d.cpp, строка 283](../source/scene/452ac893c14783.html#f16)

Устанавливает длину конечной кости цепи костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-89da4252f4d74a"></a>

### `set_end_bone_name(index: int, bone_name: String) → void`

[chain_ik_3d.cpp, строка 205](../source/scene/452ac893c14783.html#f8)

Задает имя конечной кости цепочки костей.
**Примечание:** Конечная кость должна быть корневой костью или дочерней костью корневой кости. Если они совпадают, хвостовая кость должна быть расширена с помощью `set_extend_end_bone` для изменения кости.

<a id="entry-282e6844eb0353"></a>

### `set_extend_end_bone(index: int, enabled: bool) → void`

[chain_ik_3d.cpp, строка 243](../source/scene/452ac893c14783.html#f12)

Если `enabled` равно `true`, конечная кость удлиняется, образуя хвост.
Конфигурация расширенного хвоста назначается последнему элементу в списке суставов. Другими словами, если вы установите `enabled` в `false`, конфигурация последнего элемента в списке суставов не повлияет на результат моделирования.

<a id="entry-4f3dbfab550dad"></a>

### `set_root_bone(index: int, bone: int) → void`

[chain_ik_3d.cpp, строка 182](../source/scene/452ac893c14783.html#f6)

Устанавливает индекс корневой кости цепочки костей.

<a id="entry-4ab092ffa1545c"></a>

### `set_root_bone_name(index: int, bone_name: String) → void`

[chain_ik_3d.cpp, строка 168](../source/scene/452ac893c14783.html#f4)

Задает имя корневой кости цепочки костей.

## Реализация в исходниках

- [scene/3d/chain_ik_3d.cpp](../source/scene/452ac893c14783.html)
- [scene/3d/chain_ik_3d.h](../source/scene/97e7d84d3b7f33.html)
