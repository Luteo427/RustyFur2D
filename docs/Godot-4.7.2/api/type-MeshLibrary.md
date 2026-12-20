# MeshLibrary

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MeshLibrary.xml)

Библиотека мешей.

Библиотека сеток. Содержит список ресурсов [Mesh](type-Mesh.md), каждый из которых имеет имя и идентификатор. Каждый элемент может также включать формы столкновений и навигации. Этот ресурс используется в [GridMap](type-GridMap.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2739)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)

## Методы

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[mesh_library.cpp, строка 285](../source/scene/dcfff3d34fb8a0.html#f24)

Очистить библиотеку.

<a id="entry-9061145da589f0"></a>

### `create_item(id: int) → void`

[mesh_library.cpp, строка 162](../source/scene/dcfff3d34fb8a0.html#f3)

Создает новый элемент в библиотеке с указанным идентификатором.
Вы можете получить неиспользованный идентификатор из `get_last_unused_item_id`.

<a id="entry-647a324e840296"></a>

### `find_item_by_name(name: String) → int`

[mesh_library.cpp, строка 302](../source/scene/dcfff3d34fb8a0.html#f26)

Модификаторы `const`

Возвращает первый элемент с указанным именем или `-1`, если элемент не найден.

<a id="entry-73e313f3f848ae"></a>

### `get_item_count() → int`

[mesh_library.h, строка 116](../source/scene/54bdce04942ec9.html#f0)

Модификаторы `const`

Возвращает количество элементов, присутствующих в библиотеке.

<a id="entry-0826ccb7ac69af"></a>

### `get_item_list() → PackedInt32Array`

[mesh_library.cpp, строка 291](../source/scene/dcfff3d34fb8a0.html#f25)

Модификаторы `const`

Возвращает список используемых идентификаторов элементов.

<a id="entry-20dddab891527c"></a>

### `get_item_mesh(id: int) → Mesh`

[mesh_library.cpp, строка 232](../source/scene/dcfff3d34fb8a0.html#f14)

Модификаторы `const`

Возвращает сетку элемента.

<a id="entry-162d73abc27e8e"></a>

### `get_item_mesh_cast_shadow(id: int) → int`

[mesh_library.cpp, строка 242](../source/scene/dcfff3d34fb8a0.html#f16)

Модификаторы `const`

Перечисление результата `RenderingServer.ShadowCastingSetting`

Возвращает режим отбрасывания тени элементом.

<a id="entry-3bc44805c28c79"></a>

### `get_item_mesh_transform(id: int) → Transform3D`

[mesh_library.cpp, строка 237](../source/scene/dcfff3d34fb8a0.html#f15)

Модификаторы `const`

Возвращает преобразование, примененное к сетке элемента.

<a id="entry-673fad9a4b476a"></a>

### `get_item_name(id: int) → String`

[mesh_library.cpp, строка 227](../source/scene/dcfff3d34fb8a0.html#f13)

Модификаторы `const`

Возвращает имя элемента.

<a id="entry-075ce4673852b9"></a>

### `get_item_navigation_layers(id: int) → int`

[mesh_library.cpp, строка 264](../source/scene/dcfff3d34fb8a0.html#f20)

Модификаторы `const`

Возвращает битовую маску слоев навигации элемента.

<a id="entry-2fe5979551cb91"></a>

### `get_item_navigation_mesh(id: int) → NavigationMesh`

[mesh_library.cpp, строка 254](../source/scene/dcfff3d34fb8a0.html#f18)

Модификаторы `const`

Возвращает навигационную сетку элемента.

<a id="entry-814d64a8c45d43"></a>

### `get_item_navigation_mesh_transform(id: int) → Transform3D`

[mesh_library.cpp, строка 259](../source/scene/dcfff3d34fb8a0.html#f19)

Модификаторы `const`

Возвращает преобразование, примененное к навигационной сетке элемента.

<a id="entry-0ffb98f210f4a9"></a>

### `get_item_preview(id: int) → Texture2D`

[mesh_library.cpp, строка 269](../source/scene/dcfff3d34fb8a0.html#f21)

Модификаторы `const`

При запуске в редакторе возвращает сгенерированный предварительный просмотр элемента (3D-рендеринг в изометрической перспективе). При использовании в запущенном проекте возвращает вручную определенный предварительный просмотр элемента, который можно задать с помощью `set_item_preview`. Возвращает пустой [Texture2D](type-Texture2D.md), если предварительный просмотр не был задан вручную в запущенном проекте.

<a id="entry-b4db5fb0468918"></a>

### `get_item_shapes(id: int) → Array`

[mesh_library.cpp, строка 248](../source/scene/dcfff3d34fb8a0.html#f17)

Модификаторы `const`

Возвращает формы столкновения элемента. 
Массив состоит из каждого [Shape3D](type-Shape3D.md), за которым следует его [Transform3D](type-Transform3D.md).

<a id="entry-8e0541661b6901"></a>

### `get_last_unused_item_id() → int`

[mesh_library.cpp, строка 311](../source/scene/dcfff3d34fb8a0.html#f27)

Модификаторы `const`

Получает неиспользованный идентификатор для нового элемента.

<a id="entry-124957215a0af1"></a>

### `remove_item(id: int) → void`

[mesh_library.cpp, строка 278](../source/scene/dcfff3d34fb8a0.html#f23)

Удаление элемента.

<a id="entry-221ea7704bc7e8"></a>

### `set_item_mesh(id: int, mesh: Mesh) → void`

[mesh_library.cpp, строка 176](../source/scene/dcfff3d34fb8a0.html#f5)

Устанавливает сетку элемента.

<a id="entry-55c71246601376"></a>

### `set_item_mesh_cast_shadow(id: int, shadow_casting_setting: int) → void`

[mesh_library.cpp, строка 188](../source/scene/dcfff3d34fb8a0.html#f7)

Аргумент `shadow_casting_setting` · Перечисление `RenderingServer.ShadowCastingSetting`

Устанавливает режим отбрасывания тени элемента на `shadow_casting_setting`.

<a id="entry-622e43f7263703"></a>

### `set_item_mesh_transform(id: int, mesh_transform: Transform3D) → void`

[mesh_library.cpp, строка 182](../source/scene/dcfff3d34fb8a0.html#f6)

Устанавливает преобразование, применяемое к сетке элемента.

<a id="entry-199846b21c1929"></a>

### `set_item_name(id: int, name: String) → void`

[mesh_library.cpp, строка 170](../source/scene/dcfff3d34fb8a0.html#f4)

Задает имя элемента.
Это имя отображается в редакторе. Его также можно использовать для поиска элемента позже с помощью `find_item_by_name`.

<a id="entry-aca3b66db10112"></a>

### `set_item_navigation_layers(id: int, navigation_layers: int) → void`

[mesh_library.cpp, строка 215](../source/scene/dcfff3d34fb8a0.html#f11)

Устанавливает битовую маску слоев навигации элемента.

<a id="entry-00e70b9845ca9c"></a>

### `set_item_navigation_mesh(id: int, navigation_mesh: NavigationMesh) → void`

[mesh_library.cpp, строка 203](../source/scene/dcfff3d34fb8a0.html#f9)

Устанавливает навигационную сетку элемента.

<a id="entry-31607f3f4fb155"></a>

### `set_item_navigation_mesh_transform(id: int, navigation_mesh: Transform3D) → void`

[mesh_library.cpp, строка 209](../source/scene/dcfff3d34fb8a0.html#f10)

Устанавливает преобразование, применяемое к навигационной сетке элемента.

<a id="entry-6f3661e7eff46c"></a>

### `set_item_preview(id: int, texture: Texture2D) → void`

[mesh_library.cpp, строка 221](../source/scene/dcfff3d34fb8a0.html#f12)

Устанавливает текстуру для использования в качестве значка предварительного просмотра элемента в редакторе.

<a id="entry-603f6cbf4975b5"></a>

### `set_item_shapes(id: int, shapes: Array) → void`

[mesh_library.cpp, строка 195](../source/scene/dcfff3d34fb8a0.html#f8)

Устанавливает формы столкновения элемента. 
Массив должен состоять из объектов [Shape3D](type-Shape3D.md), за каждым из которых следует [Transform3D](type-Transform3D.md), который будет применен к нему. Для форм, которые не должны иметь преобразования, используйте `Transform3D.IDENTITY`.

## Реализация в исходниках

- [scene/resources/3d/mesh_library.cpp](../source/scene/dcfff3d34fb8a0.html)
- [scene/resources/3d/mesh_library.h](../source/scene/54bdce04942ec9.html)
