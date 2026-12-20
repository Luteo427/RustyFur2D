# BoneConstraint3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BoneConstraint3D.xml)

Узел, который может модифицировать кость Skeleton3D, связывая две кости.

Базовый класс для [SkeletonModifier3D](type-SkeletonModifier3D.md), который изменяет кость, заданную через `set_apply_bone`, на основе трансформации кости, полученной через `get_reference_bone`.
**Примечание:** Большинство методов этого класса принимают параметр `index`. Он указывает, какую запись из списка настроек следует возвращать, если IK содержит несколько записей (например, `settings/<index>/amount`).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-5970069f2f9880"></a>

### `clear_setting() → void`

Очистить все настройки.

<a id="entry-56b3c652f40241"></a>

### `get_amount(index: int) → float`

[bone_constraint_3d.cpp, строка 171](../source/scene/c9d4738a76ba2f.html#f9)

Модификаторы `const`

Возвращает примененную величину настройки в `index`.

<a id="entry-4544ef2b7fe455"></a>

### `get_apply_bone(index: int) → int`

[bone_constraint_3d.cpp, строка 204](../source/scene/c9d4738a76ba2f.html#f13)

Модификаторы `const`

Возвращает применённую настройку кости в `index`. Эта кость будет изменена.

<a id="entry-fb10861dab24d9"></a>

### `get_apply_bone_name(index: int) → String`

[bone_constraint_3d.cpp, строка 185](../source/scene/c9d4738a76ba2f.html#f11)

Модификаторы `const`

Возвращает имя применяемой кости настройки в `index`. Эта кость будет изменена.

<a id="entry-7a7d89cedc980b"></a>

### `get_reference_bone(index: int) → int`

[bone_constraint_3d.cpp, строка 248](../source/scene/c9d4738a76ba2f.html#f19)

Модификаторы `const`

Возвращает опорную кость настройки в `index`.
Эта кость будет только ссылаться на нее, но не будет изменена этим модификатором.

<a id="entry-ebf9aeed0a5ec3"></a>

### `get_reference_bone_name(index: int) → String`

[bone_constraint_3d.cpp, строка 229](../source/scene/c9d4738a76ba2f.html#f17)

Модификаторы `const`

Возвращает имя опорной кости настройки в `index`.
Эта кость будет только ссылаться на нее, но не будет изменена этим модификатором.

<a id="entry-ab4533feca454c"></a>

### `get_reference_node(index: int) → NodePath`

[bone_constraint_3d.cpp, строка 261](../source/scene/c9d4738a76ba2f.html#f21)

Модификаторы `const`

Возвращает путь к узлу-ссылке для параметра по адресу `index`.
Этот узел будет только использоваться в качестве ссылки и не будет изменяться данным модификатором.

<a id="entry-9d8f042778e260"></a>

### `get_reference_type(index: int) → int`

[bone_constraint_3d.cpp, строка 215](../source/scene/c9d4738a76ba2f.html#f15)

Модификаторы `const`

Перечисление результата `BoneConstraint3D.ReferenceType`

Возвращает целевой тип ссылки для параметра по адресу `index`. См. также `ReferenceType`.

<a id="entry-0bde975aea3f98"></a>

### `get_setting_count() → int`

[bone_constraint_3d.cpp, строка 154](../source/scene/c9d4738a76ba2f.html#f5)

Модификаторы `const`

Возвращает количество настроек в модификаторе.

<a id="entry-6d5098a0dc8b2b"></a>

### `set_amount(index: int, amount: float) → void`

[bone_constraint_3d.cpp, строка 166](../source/scene/c9d4738a76ba2f.html#f8)

Устанавливает применяемое значение параметра `index` на `amount`.

<a id="entry-968789ca02b164"></a>

### `set_apply_bone(index: int, bone: int) → void`

[bone_constraint_3d.cpp, строка 190](../source/scene/c9d4738a76ba2f.html#f12)

Устанавливает применяемую кость настройки в `index` на `bone`. Эта кость будет изменена.

<a id="entry-d6e4c1592ebc71"></a>

### `set_apply_bone_name(index: int, bone_name: String) → void`

[bone_constraint_3d.cpp, строка 176](../source/scene/c9d4738a76ba2f.html#f10)

Устанавливает применяемую кость настройки в `index` на `bone_name`. Эта кость будет изменена.

<a id="entry-36c454a4975759"></a>

### `set_reference_bone(index: int, bone: int) → void`

[bone_constraint_3d.cpp, строка 234](../source/scene/c9d4738a76ba2f.html#f18)

Устанавливает опорную кость настройки в `index` на `bone`.
Эта кость будет только ссылаться на нее, но не будет изменена этим модификатором.

<a id="entry-9b61ad0d99528e"></a>

### `set_reference_bone_name(index: int, bone_name: String) → void`

[bone_constraint_3d.cpp, строка 220](../source/scene/c9d4738a76ba2f.html#f16)

Устанавливает опорную кость настройки в `index` на `bone_name`.
Эта кость будет только ссылаться на нее, но не будет изменена этим модификатором.

<a id="entry-590be934e91261"></a>

### `set_reference_node(index: int, node: NodePath) → void`

[bone_constraint_3d.cpp, строка 253](../source/scene/c9d4738a76ba2f.html#f20)

Устанавливает путь к узлу-ссылке для параметра `index` в `node`.
Этот узел будет только использоваться в качестве ссылки и не будет изменяться этим модификатором.

<a id="entry-ef114969655bf9"></a>

### `set_reference_type(index: int, type: int) → void`

[bone_constraint_3d.cpp, строка 209](../source/scene/c9d4738a76ba2f.html#f14)

Аргумент `type` · Перечисление `BoneConstraint3D.ReferenceType`

Устанавливает целевой тип ссылки для параметра по адресу `index` равным `type`. См. также `ReferenceType`.

<a id="entry-d2137431b47e2a"></a>

### `set_setting_count(count: int) → void`

[bone_constraint_3d.cpp, строка 132](../source/scene/c9d4738a76ba2f.html#f4)

Задает количество настроек в модификаторе.

## Константы и перечисления

<a id="entry-e596b889e3ddca"></a>

### `REFERENCE_TYPE_BONE`

Значение `0` · Перечисление `ReferenceType`

В качестве опорной точки используется кость. В данном случае опорная точка находится в локальном пространстве.

<a id="entry-386d7e3a54da03"></a>

### `REFERENCE_TYPE_NODE`

Значение `1` · Перечисление `ReferenceType`

В качестве опорного объекта используется [Node3D](type-Node3D.md). В данном случае опорный объект находится в пространстве модели.
Иными словами, координаты опорного объекта обрабатываются так, как если бы он был расположен непосредственно под [Skeleton3D](type-Skeleton3D.md), который является родительским элементом для [BoneConstraint3D](type-BoneConstraint3D.md).

## Реализация в исходниках

- [scene/3d/bone_constraint_3d.cpp](../source/scene/c9d4738a76ba2f.html)
