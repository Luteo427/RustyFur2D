# VisualShader

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shader](type-Shader.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShader.xml)

Пользовательская шейдерная программа с визуальным редактором.

Этот класс предоставляет графический визуальный редактор для создания [Shader](type-Shader.md). Хотя [VisualShader](type-VisualShader.md) не требуют кодирования, они разделяют ту же логику с шейдерами скриптов. Они используют [VisualShaderNode](type-VisualShaderNode.md), которые могут быть соединены друг с другом для управления потоком шейдера. Граф визуального шейдера преобразуется в шейдер скрипта за кулисами.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using VisualShaders](../manual/tutorials/shaders/visual_shaders.html)

## Методы

<a id="entry-dd3d47596ad77b"></a>

### `add_node(type: int, node: VisualShaderNode, position: Vector2, id: int) → void`

[visual_shader.cpp, строка 934](../source/modules/e5cf25a250a153.html#f92)

Аргумент `type` · Перечисление `VisualShader.Type`

Добавляет указанный `node` в шейдер.

<a id="entry-4c9af2e4644399"></a>

### `add_varying(name: String, mode: int, type: int) → void`

[visual_shader.cpp, строка 830](../source/modules/e5cf25a250a153.html#f80)

Аргумент `mode` · Перечисление `VisualShader.VaryingMode`

Аргумент `type` · Перечисление `VisualShader.VaryingType`

Добавляет в шейдер новый узел переменного значения.

<a id="entry-1c23137185d677"></a>

### `attach_node_to_frame(type: int, id: int, frame: int) → void`

[visual_shader.cpp, строка 1257](../source/modules/e5cf25a250a153.html#f107)

Аргумент `type` · Перечисление `VisualShader.Type`

Прикрепляет указанный узел к указанному фрейму.

<a id="entry-eaf0d4b4cc1f9b"></a>

### `can_connect_nodes(type: int, from_node: int, from_port: int, to_node: int, to_port: int) → bool`

[visual_shader.cpp, строка 1205](../source/modules/e5cf25a250a153.html#f105)

Модификаторы `const`

Аргумент `type` · Перечисление `VisualShader.Type`

Возвращает `true`, если указанные узлы и порты могут быть соединены вместе.

<a id="entry-9354c43d49df32"></a>

### `connect_nodes(type: int, from_node: int, from_port: int, to_node: int, to_port: int) → int`

[visual_shader.cpp, строка 1342](../source/modules/e5cf25a250a153.html#f111)

Перечисление результата `Error`

Аргумент `type` · Перечисление `VisualShader.Type`

Соединяет указанные узлы и порты.

<a id="entry-20fd12b95b07d7"></a>

### `connect_nodes_forced(type: int, from_node: int, from_port: int, to_node: int, to_port: int) → void`

[visual_shader.cpp, строка 1313](../source/modules/e5cf25a250a153.html#f110)

Аргумент `type` · Перечисление `VisualShader.Type`

Подключает указанные узлы и порты, даже если они не могут быть подключены. Такое подключение недействительно и не будет работать должным образом.

<a id="entry-30a34c6bcdb75b"></a>

### `detach_node_from_frame(type: int, id: int) → void`

[visual_shader.cpp, строка 1272](../source/modules/e5cf25a250a153.html#f108)

Аргумент `type` · Перечисление `VisualShader.Type`

Отсоединяет указанный узел от фрейма, к которому он прикреплен.

<a id="entry-42000095bb5e4a"></a>

### `disconnect_nodes(type: int, from_node: int, from_port: int, to_node: int, to_port: int) → void`

[visual_shader.cpp, строка 1397](../source/modules/e5cf25a250a153.html#f112)

Аргумент `type` · Перечисление `VisualShader.Type`

Соединяет указанные узлы и порты.

<a id="entry-a1dfea206e0440"></a>

### `get_node(type: int, id: int) → VisualShaderNode`

[visual_shader.cpp, строка 1013](../source/modules/e5cf25a250a153.html#f96)

Модификаторы `const`

Аргумент `type` · Перечисление `VisualShader.Type`

Возвращает экземпляр узла шейдера с указанными `type` и `id`.

<a id="entry-3b2e9cad0254b8"></a>

### `get_node_connections(type: int) → Dictionary[]`

[visual_shader.cpp, строка 1431](../source/modules/e5cf25a250a153.html#f114)

Модификаторы `const`

Аргумент `type` · Перечисление `VisualShader.Type`

Возвращает список подключенных узлов указанного типа.

<a id="entry-89f68c6b609e7d"></a>

### `get_node_list(type: int) → PackedInt32Array`

[visual_shader.cpp, строка 1023](../source/modules/e5cf25a250a153.html#f97)

Модификаторы `const`

Аргумент `type` · Перечисление `VisualShader.Type`

Возвращает список всех узлов шейдера указанного типа.

<a id="entry-3ea78636535a26"></a>

### `get_node_position(type: int, id: int) → Vector2`

[visual_shader.cpp, строка 1006](../source/modules/e5cf25a250a153.html#f95)

Модификаторы `const`

Аргумент `type` · Перечисление `VisualShader.Type`

Возвращает положение указанного узла в графе шейдера.

<a id="entry-b1448b873f9a2d"></a>

### `get_valid_node_id(type: int) → int`

[visual_shader.cpp, строка 1035](../source/modules/e5cf25a250a153.html#f98)

Модификаторы `const`

Аргумент `type` · Перечисление `VisualShader.Type`

Возвращает следующий действительный ID узла, который можно добавить в граф шейдера.

<a id="entry-3d0fc60f39f82d"></a>

### `has_varying(name: String) → bool`

[visual_shader.cpp, строка 853](../source/modules/e5cf25a250a153.html#f82)

Модификаторы `const`

Возвращает `true`, если шейдер имеет переменную с указанным `name`.

<a id="entry-22f55d201f076c"></a>

### `is_node_connection(type: int, from_node: int, from_port: int, to_node: int, to_port: int) → bool`

[visual_shader.cpp, строка 1138](../source/modules/e5cf25a250a153.html#f102)

Модификаторы `const`

Аргумент `type` · Перечисление `VisualShader.Type`

Возвращает `true`, если указанный узел и порт существуют.

<a id="entry-846a0acbf6b619"></a>

### `remove_node(type: int, id: int) → void`

[visual_shader.cpp, строка 1051](../source/modules/e5cf25a250a153.html#f100)

Аргумент `type` · Перечисление `VisualShader.Type`

Удаляет указанный узел из шейдера.

<a id="entry-03b347e3e6dae1"></a>

### `remove_varying(name: String) → void`

[visual_shader.cpp, строка 841](../source/modules/e5cf25a250a153.html#f81)

Удаляет узел переменного значения с указанным `name`. Выводит ошибку, если узел с таким именем не найден.

<a id="entry-f958b8fa3b3d38"></a>

### `replace_node(type: int, id: int, new_class: StringName) → void`

[visual_shader.cpp, строка 1080](../source/modules/e5cf25a250a153.html#f101)

Аргумент `type` · Перечисление `VisualShader.Type`

Заменяет указанный узел узлом нового типа класса.

<a id="entry-cedad6591a7abe"></a>

### `set_mode(mode: int) → void`

[visual_shader.cpp, строка 1440](../source/modules/e5cf25a250a153.html#f115)

Аргумент `mode` · Перечисление `Shader.Mode`

Устанавливает режим этого шейдера.

<a id="entry-358fc7ddf9c630"></a>

### `set_node_position(type: int, id: int, position: Vector2) → void`

[visual_shader.cpp, строка 968](../source/modules/e5cf25a250a153.html#f93)

Аргумент `type` · Перечисление `VisualShader.Type`

Устанавливает положение указанного узла.

## Свойства

<a id="entry-21e28328cfb774"></a>

### `graph_offset`

Тип `Vector2` · Запись `set_graph_offset` · Чтение `get_graph_offset`

Устарело.

**deprecated** Это свойство ничего не делает и всегда равно нулю.

## Константы и перечисления

<a id="entry-927dff003548cf"></a>

### `TYPE_VERTEX`

Значение `0` · Перечисление `Type`

Вершинный шейдер, работающий с вершинами.

<a id="entry-9491c9ed8cb75b"></a>

### `TYPE_FRAGMENT`

Значение `1` · Перечисление `Type`

Фрагментный шейдер, работающий с фрагментами (пикселями).

<a id="entry-bbd080f574727b"></a>

### `TYPE_LIGHT`

Значение `2` · Перечисление `Type`

Шейдер для расчета освещения.

<a id="entry-1cd130aa512b52"></a>

### `TYPE_START`

Значение `3` · Перечисление `Type`

Функция для «стартового» этапа шейдера частиц.

<a id="entry-0b4fdac2761bf3"></a>

### `TYPE_PROCESS`

Значение `4` · Перечисление `Type`

Функция для этапа «обработки» шейдера частиц.

<a id="entry-9b1e13abf6b911"></a>

### `TYPE_COLLIDE`

Значение `5` · Перечисление `Type`

Функция для этапа «столкновения» (обработчик столкновений частиц) шейдера частиц.

<a id="entry-02aa12e4a77c6d"></a>

### `TYPE_START_CUSTOM`

Значение `6` · Перечисление `Type`

Функция для «стартового» этапа шейдера частиц с настраиваемым выводом.

<a id="entry-e01f4f7f5bd2c2"></a>

### `TYPE_PROCESS_CUSTOM`

Значение `7` · Перечисление `Type`

Функция для этапа «обработки» шейдера частиц с настраиваемым выводом.

<a id="entry-227670ab78b097"></a>

### `TYPE_SKY`

Значение `8` · Перечисление `Type`

Шейдер для неба трехмерной среды.

<a id="entry-e87e6c39d2e4f3"></a>

### `TYPE_FOG`

Значение `9` · Перечисление `Type`

Вычислительный шейдер, который запускается для каждого фрокселя карты объемного тумана.

<a id="entry-f1e6f87bcb1096"></a>

### `TYPE_TEXTURE_BLIT`

Значение `10` · Перечисление `Type`

Шейдер, используемый для обработки вызовов blit к DrawableTexture.

<a id="entry-5ca9c4d5435dd7"></a>

### `TYPE_MAX`

Значение `11` · Перечисление `Type`

Представляет размер перечисления `Type`.

<a id="entry-b9c34a2c663fda"></a>

### `VARYING_MODE_VERTEX_TO_FRAG_LIGHT`

Значение `0` · Перечисление `VaryingMode`

Переменная передается из функции `Vertex` в функции `Fragment` и `Light`.

<a id="entry-2985365e4d9857"></a>

### `VARYING_MODE_FRAG_TO_LIGHT`

Значение `1` · Перечисление `VaryingMode`

Переменная передается из функции `Fragment` в функцию `Light`.

<a id="entry-f1a0778f76896d"></a>

### `VARYING_MODE_MAX`

Значение `2` · Перечисление `VaryingMode`

Представляет размер перечисления `VaryingMode`.

<a id="entry-34884b107129e9"></a>

### `VARYING_TYPE_FLOAT`

Значение `0` · Перечисление `VaryingType`

Varying имеет тип [float](type-float.md).

<a id="entry-9f0720303ff12b"></a>

### `VARYING_TYPE_INT`

Значение `1` · Перечисление `VaryingType`

Varying имеет тип [int](type-int.md).

<a id="entry-ca6787e846ef62"></a>

### `VARYING_TYPE_UINT`

Значение `2` · Перечисление `VaryingType`

Varying имеет тип unsigned [int](type-int.md).

<a id="entry-cdb47bca049fe6"></a>

### `VARYING_TYPE_VECTOR_2D`

Значение `3` · Перечисление `VaryingType`

Varying имеет тип [Vector2](type-Vector2.md).

<a id="entry-43fb4597d76b0e"></a>

### `VARYING_TYPE_VECTOR_3D`

Значение `4` · Перечисление `VaryingType`

Varying имеет тип [Vector3](type-Vector3.md).

<a id="entry-c385920c2f70c8"></a>

### `VARYING_TYPE_VECTOR_4D`

Значение `5` · Перечисление `VaryingType`

Varying имеет тип [Vector4](type-Vector4.md).

<a id="entry-c50179fde5da68"></a>

### `VARYING_TYPE_BOOLEAN`

Значение `6` · Перечисление `VaryingType`

Varying имеет тип [bool](type-bool.md).

<a id="entry-fab8f537105327"></a>

### `VARYING_TYPE_TRANSFORM`

Значение `7` · Перечисление `VaryingType`

Varying имеет тип [Transform3D](type-Transform3D.md).

<a id="entry-0f2cb6d7dd4eac"></a>

### `VARYING_TYPE_MAX`

Значение `8` · Перечисление `VaryingType`

Представляет размер перечисления `VaryingType`.

<a id="entry-b4440db6078abf"></a>

### `NODE_ID_INVALID`

Значение `-1`

Указывает на недопустимый узел [VisualShader](type-VisualShader.md).

<a id="entry-f3b8fec0afe3cc"></a>

### `NODE_ID_OUTPUT`

Значение `0`

Указывает выходной узел [VisualShader](type-VisualShader.md).

## Дополнительные методы в дампе Windows

<a id="entry-16151661dc487b"></a>

### `set_graph_offset(offset: Vector2) → void`

[visual_shader.cpp, строка 1510](../source/modules/e5cf25a250a153.html#f118)

Записывает значение свойства `graph_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc336707423c4e"></a>

### `get_graph_offset() → Vector2`

[visual_shader.cpp, строка 1514](../source/modules/e5cf25a250a153.html#f119)

Возвращает значение свойства `graph_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
- [modules/visual_shader/visual_shader.h](../source/modules/d97ec04b4ad085.html)
