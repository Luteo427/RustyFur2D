# TileData

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TileData.xml)

Настройки для одного тайла в [TileSet](type-TileSet.md).

Объект [TileData](type-TileData.md) представляет отдельный тайл в [TileSet](type-TileSet.md). Обычно он редактируется с помощью редактора тайлсетов, но может быть изменён во время выполнения с помощью `TileMapLayer._tile_data_runtime_update`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-03191723238a34"></a>

### `add_collision_polygon(layer_id: int) → void`

[tile_set.cpp, строка 6399](../source/scene/2f880a9dc947a7.html#f335)

Добавляет полигон столкновения к тайлу на указанном физическом слое TileSet.

<a id="entry-8f8a4409b21302"></a>

### `add_occluder_polygon(layer_id: int) → void`

[tile_set.cpp, строка 6308](../source/scene/2f880a9dc947a7.html#f325)

Добавляет многоугольник окклюзии к тайлу на слое окклюзии TileSet с индексом `layer_id`.

<a id="entry-4cf475690940b0"></a>

### `get_collision_polygon_one_way_margin(layer_id: int, polygon_index: int) → float`

[tile_set.cpp, строка 6465](../source/scene/2f880a9dc947a7.html#f342)

Модификаторы `const`

Возвращает одностороннее поле (для односторонних платформ) полигона с индексом `polygon_index` для физического слоя TileSet с индексом `layer_id`.

<a id="entry-1e77f549689e1a"></a>

### `get_collision_polygon_points(layer_id: int, polygon_index: int) → PackedVector2Array`

[tile_set.cpp, строка 6439](../source/scene/2f880a9dc947a7.html#f338)

Модификаторы `const`

Возвращает точки полигона с индексом `polygon_index` для физического слоя TileSet с индексом `layer_id`.

<a id="entry-7b0d1b0475f896"></a>

### `get_collision_polygons_count(layer_id: int) → int`

[tile_set.cpp, строка 6394](../source/scene/2f880a9dc947a7.html#f334)

Модификаторы `const`

Возвращает количество полигонов тайла для физического слоя TileSet с индексом `layer_id`.

<a id="entry-17ef50ea1f8b05"></a>

### `get_constant_angular_velocity(layer_id: int) → float`

[tile_set.cpp, строка 6378](../source/scene/2f880a9dc947a7.html#f332)

Модификаторы `const`

Возвращает постоянную угловую скорость, применяемую к объектам при столкновении с этим тайлом.

<a id="entry-f386134ad69e06"></a>

### `get_constant_linear_velocity(layer_id: int) → Vector2`

[tile_set.cpp, строка 6367](../source/scene/2f880a9dc947a7.html#f330)

Модификаторы `const`

Возвращает постоянную линейную скорость, применяемую к объектам при столкновении с этим тайлом.

<a id="entry-07c20a41cc40cc"></a>

### `get_custom_data(layer_name: String) → Variant`

[tile_set.cpp, строка 6662](../source/scene/2f880a9dc947a7.html#f358)

Модификаторы `const`

Возвращает пользовательское значение данных для пользовательского слоя данных с именем `layer_name`. Чтобы проверить, существует ли пользовательский слой данных, используйте `has_custom_data`.

<a id="entry-ede9eb5976a3d2"></a>

### `get_custom_data_by_layer_id(layer_id: int) → Variant`

[tile_set.cpp, строка 6680](../source/scene/2f880a9dc947a7.html#f361)

Модификаторы `const`

Возвращает пользовательское значение данных для пользовательского слоя данных с индексом `layer_id`.

<a id="entry-ecc2b42ca635c5"></a>

### `get_navigation_polygon(layer_id: int, flip_h: bool = false, flip_v: bool = false, transpose: bool = false) → NavigationPolygon`

[tile_set.cpp, строка 6591](../source/scene/2f880a9dc947a7.html#f354)

Модификаторы `const`

Возвращает навигационный полигон тайла для навигационного слоя TileSet с индексом `layer_id`.
`flip_h`, `flip_v` и `transpose` позволяют преобразовать возвращаемый полигон.

<a id="entry-05c1f540183030"></a>

### `get_occluder(layer_id: int, flip_h: bool = false, flip_v: bool = false, transpose: bool = false) → OccluderPolygon2D`

[tile_set.cpp, строка 6283](../source/scene/2f880a9dc947a7.html#f322)

Модификаторы `const`

Возвращает окклюдерный полигон тайла для слоя окклюзии TileSet с индексом `layer_id`.
`flip_h`, `flip_v` и `transpose` позволяют преобразовать возвращаемый полигон.

**deprecated** Вместо этого используйте `get_occluder_polygon`.

<a id="entry-8be38c5b021847"></a>

### `get_occluder_polygon(layer_id: int, polygon_index: int, flip_h: bool = false, flip_v: bool = false, transpose: bool = false) → OccluderPolygon2D`

[tile_set.cpp, строка 6331](../source/scene/2f880a9dc947a7.html#f328)

Модификаторы `const`

Возвращает многоугольник окклюдера с индексом `polygon_index` из слоя окклюзии TileSet с индексом `layer_id`. 
Параметры `flip_h`, `flip_v` и `transpose` могут быть `true` для преобразования возвращаемого многоугольника.

<a id="entry-43539b8eaae51d"></a>

### `get_occluder_polygons_count(layer_id: int) → int`

[tile_set.cpp, строка 6303](../source/scene/2f880a9dc947a7.html#f324)

Модификаторы `const`

Возвращает количество окклюдерных полигонов тайла в слое окклюзии TileSet с индексом `layer_id`.

<a id="entry-8ea9bd410ae196"></a>

### `get_terrain_peering_bit(peering_bit: int) → int`

[tile_set.cpp, строка 6558](../source/scene/2f880a9dc947a7.html#f350)

Модификаторы `const`

Аргумент `peering_bit` · Перечисление `TileSet.CellNeighbor`

Возвращает бит ландшафа тайла для заданного направления `peering_bit`. Для проверки корректности направления используйте `is_valid_terrain_peering_bit`.

<a id="entry-3623169d4d1c84"></a>

### `has_custom_data(layer_name: String) → bool`

[tile_set.cpp, строка 6669](../source/scene/2f880a9dc947a7.html#f359)

Модификаторы `const`

Возвращает информацию о существовании пользовательского слоя данных с именем `layer_name`.

<a id="entry-f7636c28256e08"></a>

### `is_collision_polygon_one_way(layer_id: int, polygon_index: int) → bool`

[tile_set.cpp, строка 6452](../source/scene/2f880a9dc947a7.html#f340)

Модификаторы `const`

Возвращает информацию о том, включены ли односторонние столкновения для полигона с индексом `polygon_index` для физического слоя TileSet с индексом `layer_id`.

<a id="entry-d1de2645a3ca50"></a>

### `is_valid_terrain_peering_bit(peering_bit: int) → bool`

[tile_set.cpp, строка 6563](../source/scene/2f880a9dc947a7.html#f351)

Модификаторы `const`

Аргумент `peering_bit` · Перечисление `TileSet.CellNeighbor`

Возвращает, является ли заданное направление `peering_bit` допустимым для этого тайла.

<a id="entry-19dc81a1c8417e"></a>

### `remove_collision_polygon(layer_id: int, polygon_index: int) → void`

[tile_set.cpp, строка 6405](../source/scene/2f880a9dc947a7.html#f336)

Удаляет полигон с индексом `polygon_index` для физического слоя TileSet с индексом `layer_id`.

<a id="entry-2e358ae05973b2"></a>

### `remove_occluder_polygon(layer_id: int, polygon_index: int) → void`

[tile_set.cpp, строка 6314](../source/scene/2f880a9dc947a7.html#f326)

Удаляет полигон с индексом `polygon_index` для слоя окклюзии TileSet с индексом `layer_id`.

<a id="entry-c5f3980da83357"></a>

### `set_collision_polygon_one_way(layer_id: int, polygon_index: int, one_way: bool) → void`

[tile_set.cpp, строка 6445](../source/scene/2f880a9dc947a7.html#f339)

Включает/отключает односторонние столкновения на полигоне с индексом `polygon_index` для физического слоя TileSet с индексом `layer_id`.

<a id="entry-85e1db121994a8"></a>

### `set_collision_polygon_one_way_margin(layer_id: int, polygon_index: int, one_way_margin: float) → void`

[tile_set.cpp, строка 6458](../source/scene/2f880a9dc947a7.html#f341)

Устанавливает одностороннюю границу (для односторонних платформ) полигона с индексом `polygon_index` для физического слоя TileSet с индексом `layer_id`.

<a id="entry-e41ff9df7cf010"></a>

### `set_collision_polygon_points(layer_id: int, polygon_index: int, polygon: PackedVector2Array) → void`

[tile_set.cpp, строка 6412](../source/scene/2f880a9dc947a7.html#f337)

Устанавливает точки полигона с индексом `polygon_index` для физического слоя TileSet с индексом `layer_id`.

<a id="entry-875b5397e2cfd8"></a>

### `set_collision_polygons_count(layer_id: int, polygons_count: int) → void`

[tile_set.cpp, строка 6383](../source/scene/2f880a9dc947a7.html#f333)

Устанавливает количество полигонов для физического слоя TileSet с индексом `layer_id`.

<a id="entry-d21d9b48752b2e"></a>

### `set_constant_angular_velocity(layer_id: int, velocity: float) → void`

[tile_set.cpp, строка 6372](../source/scene/2f880a9dc947a7.html#f331)

Устанавливает постоянную угловую скорость. Не вращает тайл. Эта угловая скорость применяется к объектам, сталкивающимся с этим тайлом.

<a id="entry-8eddeb55e0d874"></a>

### `set_constant_linear_velocity(layer_id: int, velocity: Vector2) → void`

[tile_set.cpp, строка 6361](../source/scene/2f880a9dc947a7.html#f329)

Устанавливает постоянную линейную скорость. Не перемещает тайл. Эта линейная скорость применяется к объектам, сталкивающимся с этим тайлом. Это полезно для создания конвейерных лент.

<a id="entry-24915dfe83bfde"></a>

### `set_custom_data(layer_name: String, value: Variant) → void`

[tile_set.cpp, строка 6655](../source/scene/2f880a9dc947a7.html#f357)

Устанавливает пользовательское значение данных тайла для пользовательского слоя данных TileSet с именем `layer_name`.

<a id="entry-edfff51199f084"></a>

### `set_custom_data_by_layer_id(layer_id: int, value: Variant) → void`

[tile_set.cpp, строка 6674](../source/scene/2f880a9dc947a7.html#f360)

Устанавливает пользовательское значение данных тайла для пользовательского слоя данных TileSet с индексом `layer_id`.

<a id="entry-a188183625868f"></a>

### `set_navigation_polygon(layer_id: int, navigation_polygon: NavigationPolygon) → void`

[tile_set.cpp, строка 6584](../source/scene/2f880a9dc947a7.html#f353)

Устанавливает навигационный полигон для навигационного слоя TileSet с индексом `layer_id`.

<a id="entry-59a2e5e2435d2f"></a>

### `set_occluder(layer_id: int, occluder_polygon: OccluderPolygon2D) → void`

[tile_set.cpp, строка 6274](../source/scene/2f880a9dc947a7.html#f321)

Устанавливает окклюдер для слоя окклюзии TileSet с индексом `layer_id`.

**deprecated** Вместо этого используйте `set_occluder_polygon`.

<a id="entry-a2b2075cf39cbe"></a>

### `set_occluder_polygon(layer_id: int, polygon_index: int, polygon: OccluderPolygon2D) → void`

[tile_set.cpp, строка 6321](../source/scene/2f880a9dc947a7.html#f327)

Устанавливает окклюдер для полигона с индексом `polygon_index` в слое окклюзии TileSet с индексом `layer_id`.

<a id="entry-fc64bfc386d0d4"></a>

### `set_occluder_polygons_count(layer_id: int, polygons_count: int) → void`

[tile_set.cpp, строка 6292](../source/scene/2f880a9dc947a7.html#f323)

Устанавливает количество полигонов окклюдера в слое окклюзии TileSet с индексом `layer_id`.

<a id="entry-620dca6d8da455"></a>

### `set_terrain_peering_bit(peering_bit: int, terrain: int) → void`

[tile_set.cpp, строка 6546](../source/scene/2f880a9dc947a7.html#f349)

Аргумент `peering_bit` · Перечисление `TileSet.CellNeighbor`

Устанавливает бит ландшафта тайла для заданного направления `peering_bit`. Для проверки корректности направления используйте `is_valid_terrain_peering_bit`.

## Свойства

<a id="entry-4fde308805f181"></a>

### `flip_h`

Тип `bool` · Запись `set_flip_h` · Чтение `get_flip_h` · По умолчанию `false`

Если `true`, текстура тайла будет перевернута по горизонтали.

<a id="entry-a855dc2fbbee54"></a>

### `flip_v`

Тип `bool` · Запись `set_flip_v` · Чтение `get_flip_v` · По умолчанию `false`

Если `true`, текстура тайла будет перевернута по вертикали.

<a id="entry-2949a6d0da147b"></a>

### `material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

[Material](type-Material.md) для использования с этим [TileData](type-TileData.md). Это может быть [CanvasItemMaterial](type-CanvasItemMaterial.md) для использования шейдера по умолчанию или [ShaderMaterial](type-ShaderMaterial.md) для использования пользовательского шейдера.

<a id="entry-0504083c2bc9ba"></a>

### `modulate`

Тип `Color` · Запись `set_modulate` · Чтение `get_modulate` · По умолчанию `Color(1, 1, 1, 1)` · keywords `color, colour`

Цветовая модуляция тайла.

<a id="entry-c888a598d99e93"></a>

### `probability`

Тип `float` · Запись `set_probability` · Чтение `get_probability` · По умолчанию `1.0`

Относительная вероятность выбора этого тайла при рисовании шаблона из случайных тайлов.

<a id="entry-63ae3af95b8414"></a>

### `terrain`

Тип `int` · Запись `set_terrain` · Чтение `get_terrain` · По умолчанию `-1`

Идентификатор ландшафта из набора ландшафта, который использует тайл.

<a id="entry-ed580beb9936d9"></a>

### `terrain_set`

Тип `int` · Запись `set_terrain_set` · Чтение `get_terrain_set` · По умолчанию `-1`

Идентификатор набора ландшафта, который использует тайл.

<a id="entry-3a8dd27c199b55"></a>

### `texture_origin`

Тип `Vector2i` · Запись `set_texture_origin` · Чтение `get_texture_origin` · По умолчанию `Vector2i(0, 0)`

Смещает позицию, где отображается тайл.

<a id="entry-c4cdf178328f54"></a>

### `transpose`

Тип `bool` · Запись `set_transpose` · Чтение `get_transpose` · По умолчанию `false`

Если `true`, тайл будет отображаться транспонированным, т. е. с поменянными местами горизонтальной и вертикальной текстурой UV.

<a id="entry-2f54b3ce04f9f8"></a>

### `y_sort_origin`

Тип `int` · Запись `set_y_sort_origin` · Чтение `get_y_sort_origin` · По умолчанию `0`

Вертикальная точка тайла, используемая для определения порядка сортировки по оси Y.

<a id="entry-c2cca2f4f89b6c"></a>

### `z_index`

Тип `int` · Запись `set_z_index` · Чтение `get_z_index` · По умолчанию `0`

Индекс порядка этого тайла относительно [TileMapLayer](type-TileMapLayer.md).

## Сигналы

<a id="entry-a888c4baed88ac"></a>

### `changed()`

Выдается при изменении любого из свойств.

## Дополнительные методы в дампе Windows

<a id="entry-8ff5f8a5430998"></a>

### `set_flip_h(flip_h: bool) → void`

[tile_set.cpp, строка 6204](../source/scene/2f880a9dc947a7.html#f305)

Записывает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0781382d3b631f"></a>

### `get_flip_h() → bool`

[tile_set.cpp, строка 6209](../source/scene/2f880a9dc947a7.html#f306)

Возвращает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f955e46d533fed"></a>

### `set_flip_v(flip_v: bool) → void`

[tile_set.cpp, строка 6213](../source/scene/2f880a9dc947a7.html#f307)

Записывает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4a23e8810b5abd"></a>

### `get_flip_v() → bool`

[tile_set.cpp, строка 6219](../source/scene/2f880a9dc947a7.html#f308)

Возвращает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d2a87cf219104"></a>

### `set_transpose(transpose: bool) → void`

[tile_set.cpp, строка 6223](../source/scene/2f880a9dc947a7.html#f309)

Записывает значение свойства `transpose`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-981db35b502fe4"></a>

### `get_transpose() → bool`

[tile_set.cpp, строка 6228](../source/scene/2f880a9dc947a7.html#f310)

Возвращает значение свойства `transpose`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[tile_set.cpp, строка 6241](../source/scene/2f880a9dc947a7.html#f313)

Записывает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[tile_set.cpp, строка 6245](../source/scene/2f880a9dc947a7.html#f314)

Возвращает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4f3be9830143be"></a>

### `set_texture_origin(texture_origin: Vector2i) → void`

[tile_set.cpp, строка 6232](../source/scene/2f880a9dc947a7.html#f311)

Записывает значение свойства `texture_origin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b506b5e5314d81"></a>

### `get_texture_origin() → Vector2i`

[tile_set.cpp, строка 6237](../source/scene/2f880a9dc947a7.html#f312)

Возвращает значение свойства `texture_origin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-297027da2a69d1"></a>

### `set_modulate(modulate: Color) → void`

[tile_set.cpp, строка 6249](../source/scene/2f880a9dc947a7.html#f315)

Записывает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdc3011fb29cbd"></a>

### `get_modulate() → Color`

[tile_set.cpp, строка 6253](../source/scene/2f880a9dc947a7.html#f316)

Возвращает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4b9996d3415546"></a>

### `set_z_index(z_index: int) → void`

[tile_set.cpp, строка 6257](../source/scene/2f880a9dc947a7.html#f317)

Записывает значение свойства `z_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e5dee17880469a"></a>

### `get_z_index() → int`

[tile_set.cpp, строка 6261](../source/scene/2f880a9dc947a7.html#f318)

Возвращает значение свойства `z_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c82b9c2be8eb5a"></a>

### `set_y_sort_origin(y_sort_origin: int) → void`

[tile_set.cpp, строка 6265](../source/scene/2f880a9dc947a7.html#f319)

Записывает значение свойства `y_sort_origin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-522671438f01ce"></a>

### `get_y_sort_origin() → int`

[tile_set.cpp, строка 6269](../source/scene/2f880a9dc947a7.html#f320)

Возвращает значение свойства `y_sort_origin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-af8a7227db078d"></a>

### `set_terrain_set(terrain_set: int) → void`

[tile_set.cpp, строка 6511](../source/scene/2f880a9dc947a7.html#f345)

Записывает значение свойства `terrain_set`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bffce8d70ef2ad"></a>

### `get_terrain_set() → int`

[tile_set.cpp, строка 6528](../source/scene/2f880a9dc947a7.html#f346)

Возвращает значение свойства `terrain_set`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-77a52bbc53e5e3"></a>

### `set_terrain(terrain: int) → void`

[tile_set.cpp, строка 6532](../source/scene/2f880a9dc947a7.html#f347)

Записывает значение свойства `terrain`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb5a85d63f0a0b"></a>

### `get_terrain() → int`

[tile_set.cpp, строка 6542](../source/scene/2f880a9dc947a7.html#f348)

Возвращает значение свойства `terrain`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-45f77f345c952c"></a>

### `set_probability(probability: float) → void`

[tile_set.cpp, строка 6645](../source/scene/2f880a9dc947a7.html#f355)

Записывает значение свойства `probability`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2f13e61ca3a5d1"></a>

### `get_probability() → float`

[tile_set.cpp, строка 6650](../source/scene/2f880a9dc947a7.html#f356)

Возвращает значение свойства `probability`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/tile_set.compat.inc](../source/scene/004a18bbade2d4.html)
- [scene/resources/2d/tile_set.cpp](../source/scene/2f880a9dc947a7.html)
