# FBXState

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GLTFState](type-GLTFState.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/fbx/doc_classes/FBXState.xml)

FBXState обрабатывает данные о состоянии, импортированные из файлов FBX.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-87acbf6e603e1d"></a>

### `allow_geometry_helper_nodes`

Тип `bool` · Запись `set_allow_geometry_helper_nodes` · Чтение `get_allow_geometry_helper_nodes` · По умолчанию `false`

Если `true`, процесс импорта использовал вспомогательные узлы, называемые узлами-помощниками геометрии. Эти узлы помогают сохранить повороты и преобразования исходной 3D-модели во время импорта.

## Дополнительные методы в дампе Windows

<a id="entry-fbb54a0744c6b7"></a>

### `get_allow_geometry_helper_nodes() → bool`

[fbx_state.cpp, строка 42](../source/modules/0c86ef9a74ac2e.html#f1)

Возвращает значение свойства `allow_geometry_helper_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7cd3b66c4ab5e1"></a>

### `set_allow_geometry_helper_nodes(allow: bool) → void`

[fbx_state.cpp, строка 46](../source/modules/0c86ef9a74ac2e.html#f2)

Записывает значение свойства `allow_geometry_helper_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/fbx/fbx_state.cpp](../source/modules/0c86ef9a74ac2e.html)
