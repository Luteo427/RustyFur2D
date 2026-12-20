# FoldableGroup

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FoldableGroup.xml)

Группа складных контейнеров, позволяющая разложить не более одного контейнера одновременно.

Группа узлов, производных от [FoldableContainer](type-FoldableContainer.md). Одновременно можно развернуть только один контейнер.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-00b15449e74dae"></a>

### `get_containers() → FoldableContainer[]`

[foldable_container.cpp, строка 663](../source/scene/a432c08a031adb.html#f42)

Модификаторы `const`

Возвращает [Array](type-Array.md) из [FoldableContainer](type-FoldableContainer.md), которые имеют это в качестве своей FoldableGroup (см. `FoldableContainer.foldable_group`). Это эквивалентно [ButtonGroup](type-ButtonGroup.md), но для FoldableContainer.

<a id="entry-839b5c8b19db47"></a>

### `get_expanded_container() → FoldableContainer`

[foldable_container.cpp, строка 640](../source/scene/a432c08a031adb.html#f39)

Модификаторы `const`

Возвращает текущий развернутый контейнер.

## Свойства

<a id="entry-d0a237198d07ef"></a>

### `allow_folding_all`

Тип `bool` · Запись `set_allow_folding_all` · Чтение `is_allow_folding_all` · По умолчанию `false`

Если `true`, можно сложить все контейнеры в этой FoldableGroup'е.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `true`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для FoldableGroup.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

## Сигналы

<a id="entry-603c4264ca34bb"></a>

### `expanded(container: FoldableContainer)`

Выдается при расширении одного из контейнеров группы.

## Дополнительные методы в дампе Windows

<a id="entry-07063d5b15f920"></a>

### `set_allow_folding_all(enabled: bool) → void`

[foldable_container.cpp, строка 650](../source/scene/a432c08a031adb.html#f40)

Записывает значение свойства `allow_folding_all`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3ac7fc0902616"></a>

### `is_allow_folding_all() → bool`

[foldable_container.cpp, строка 659](../source/scene/a432c08a031adb.html#f41)

Возвращает значение свойства `allow_folding_all`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/foldable_container.cpp](../source/scene/a432c08a031adb.html)
