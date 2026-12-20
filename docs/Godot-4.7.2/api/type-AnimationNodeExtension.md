# AnimationNodeExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeExtension.xml)

Базовый класс для расширения [AnimationRootNode](type-AnimationRootNode.md) из GDScript, C# или C++.

[AnimationNodeExtension](type-AnimationNodeExtension.md) раскрывает API [AnimationRootNode](type-AnimationRootNode.md), позволяя пользователям расширять его из GDScript, C# или C++. Этот класс не предназначен для прямого использования, а для расширения другими классами. Он используется для создания пользовательских узлов для системы [AnimationTree](type-AnimationTree.md).

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-78712d8cad44ca"></a>

### `_process_animation_node(playback_info: PackedFloat64Array, test_only: bool) → PackedFloat32Array`

Модификаторы `virtual required`

Версия метода `AnimationNode._process`, которая должна быть переопределена пользовательскими узлами. Возвращает [PackedFloat32Array](type-PackedFloat32Array.md) с обработанными данными анимации.
Параметр [PackedFloat64Array](type-PackedFloat64Array.md) содержит информацию о воспроизведении, включающую следующие значения, закодированные как числа с плавающей точкой (по порядку): время воспроизведения и дельта, время начала и окончания, был ли запрошен поиск (закодирован как число с плавающей точкой больше `0`), был ли запрос поиска запрошен извне (закодирован как число с плавающей точкой больше `0`), текущий `Animation.LoopedFlag` (закодирован как число с плавающей точкой) и текущий вес смешивания.
Функция должна возвращать [PackedFloat32Array](type-PackedFloat32Array.md) временной информации узла, содержащей следующие значения (по порядку): длина анимации, временная позиция, дельта, `Animation.LoopMode` (закодировано как float), заканчивается ли анимация (закодировано как float больше `0`) и бесконечна ли анимация (закодировано как float больше `0`). Все значения должны быть включены в возвращаемый массив.

<a id="entry-deb35252c7b8b0"></a>

### `get_remaining_time(node_info: PackedFloat32Array, break_loop: bool) → float`

[animation_node_extension.cpp, строка 51](../source/scene/c91a525301f352.html#f2)

Модификаторы `static`

Возвращает оставшееся время анимации для заданной информации узла. Для циклических анимаций оставшееся время будет возвращено только если `break_loop` равен `true`, в противном случае будет возвращено большое целочисленное значение.

<a id="entry-c4d7e313f2d152"></a>

### `is_looping(node_info: PackedFloat32Array) → bool`

[animation_node_extension.cpp, строка 47](../source/scene/c91a525301f352.html#f1)

Модификаторы `static`

Возвращает `true`, если анимация для заданного `node_info` является циклической.

## Реализация в исходниках

- [scene/animation/animation_node_extension.cpp](../source/scene/c91a525301f352.html)
