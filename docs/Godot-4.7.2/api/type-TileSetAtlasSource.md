# TileSetAtlasSource

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TileSetSource](type-TileSetSource.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TileSetAtlasSource.xml)

Предоставляет 2D-текстуру атласа как набор плиток для ресурса [TileSet](type-TileSet.md).

Атлас — это сетка тайлов, расположенных на текстуре. Каждый тайл в сетке должен быть создан методом `create_tile`. Эти тайлы индексируются по их координатам в сетке.
Каждый тайл также может иметь размер в координатах сетки, занимая больше или меньше ячеек в атласе.
Альтернативные версии тайла создаются методом `create_alternative_tile` и индексируются по альтернативному идентификатору. Основной тайл (сеточный) доступен при альтернативном идентификаторе, равном 0.
Каждый альтернативный тайл имеет набор свойств, определяемых слоями [TileSet](type-TileSet.md) источника. Эти свойства хранятся в объекте TileData, доступном для чтения и изменения через `get_tile_data`.
Поскольку свойства TileData хранятся непосредственно в ресурсе TileSetAtlasSource, их также можно задать через `TileSetAtlasSource.set("<координата_x>:<координата_y>/<альтернативный_id>/<свойство_tiledata>")`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5e3a5136df717a"></a>

### `clear_tiles_outside_texture() → void`

[tile_set.cpp, строка 5251](../source/scene/2f880a9dc947a7.html#f232)

Удаляет все тайлы, которые не вписываются в доступную область текстуры. Этот метод перебирает все тайлы источника, поэтому рекомендуется заранее использовать `has_tiles_outside_texture`.

<a id="entry-567196f492f1ee"></a>

### `create_alternative_tile(atlas_coords: Vector2i, alternative_id_override: int = -1) → int`

[tile_set.cpp, строка 5397](../source/scene/2f880a9dc947a7.html#f241)

Создает альтернативный тайл для тайла с координатами `atlas_coords`. Если `alternative_id_override` равен -1, назначает автоматически сгенерированный уникальный ID, в противном случае использует указанный ID.
Возвращает новый идентификатор альтернативы или -1, если альтернатива не может быть создана с предоставленным `alternative_id_override`.

<a id="entry-ac97fdc707c299"></a>

### `create_tile(atlas_coords: Vector2i, size: Vector2i = Vector2i(1, 1)) → void`

[tile_set.cpp, строка 4992](../source/scene/2f880a9dc947a7.html#f209)

Создает новый тайл с координатами `atlas_coords` с заданным `size`.

<a id="entry-c7b29418817c6f"></a>

### `get_atlas_grid_size() → Vector2i`

[tile_set.cpp, строка 4742](../source/scene/2f880a9dc947a7.html#f205)

Модификаторы `const`

Возвращает размер сетки атласа, который зависит от того, сколько плиток может поместиться в текстуре. Таким образом, он зависит от размера `texture`, `margins` атласа и `texture_region_size` плиток.

<a id="entry-543c71b95520ce"></a>

### `get_next_alternative_tile_id(atlas_coords: Vector2i) → int`

[tile_set.cpp, строка 5454](../source/scene/2f880a9dc947a7.html#f245)

Модификаторы `const`

Возвращает альтернативный идентификатор, который вернет следующий вызов `create_alternative_tile`.

<a id="entry-406d76e6691e3c"></a>

### `get_runtime_texture() → Texture2D`

[tile_set.cpp, строка 5338](../source/scene/2f880a9dc947a7.html#f238)

Модификаторы `const`

Если `use_texture_padding` равно `false`, возвращает `texture`. В противном случае возвращает внутренний объект [ImageTexture](type-ImageTexture.md), созданный с учетом отступов.

<a id="entry-64488695b14985"></a>

### `get_runtime_tile_texture_region(atlas_coords: Vector2i, frame: int) → Rect2i`

[tile_set.cpp, строка 5346](../source/scene/2f880a9dc947a7.html#f239)

Модификаторы `const`

Возвращает область тайла с координатами `atlas_coords` для заданного `frame` внутри текстуры, возвращаемой `get_runtime_texture`.
**Примечание:** Если `use_texture_padding` равен `false`, возвращает то же, что и `get_tile_texture_region`.

<a id="entry-920071ae8dbb30"></a>

### `get_tile_animation_columns(atlas_coords: Vector2i) → int`

[tile_set.cpp, строка 5073](../source/scene/2f880a9dc947a7.html#f214)

Модификаторы `const`

Возвращает количество столбцов, которые тайл в `atlas_coords` имеет в своем макете анимации.

<a id="entry-47c45dcae40215"></a>

### `get_tile_animation_frame_duration(atlas_coords: Vector2i, frame_index: int) → float`

[tile_set.cpp, строка 5172](../source/scene/2f880a9dc947a7.html#f224)

Модификаторы `const`

Возвращает длительность кадра анимации кадра `frame_index` для тайла с координатами `atlas_coords`.

<a id="entry-bff4804355c52e"></a>

### `get_tile_animation_frames_count(atlas_coords: Vector2i) → int`

[tile_set.cpp, строка 5157](../source/scene/2f880a9dc947a7.html#f222)

Модификаторы `const`

Возвращает количество кадров анимации, которые имеет тайл с координатами `atlas_coords`.

<a id="entry-d199216b5d11bc"></a>

### `get_tile_animation_mode(atlas_coords: Vector2i) → int`

[tile_set.cpp, строка 5123](../source/scene/2f880a9dc947a7.html#f220)

Модификаторы `const`

Перечисление результата `TileSetAtlasSource.TileAnimationMode`

Возвращает режим анимации тайла по координатам `atlas_coords`. См. также `set_tile_animation_mode`.

<a id="entry-cf9cd89c2c0ec8"></a>

### `get_tile_animation_separation(atlas_coords: Vector2i) → Vector2i`

[tile_set.cpp, строка 5096](../source/scene/2f880a9dc947a7.html#f216)

Модификаторы `const`

Возвращает расстояние (как в сетке атласа) между кадрами анимированного тайла по координатам `atlas_coords`.

<a id="entry-48f81991120d45"></a>

### `get_tile_animation_speed(atlas_coords: Vector2i) → float`

[tile_set.cpp, строка 5110](../source/scene/2f880a9dc947a7.html#f218)

Модификаторы `const`

Возвращает скорость анимации тайла по координатам `atlas_coords`.

<a id="entry-2ee137c95748ed"></a>

### `get_tile_animation_total_duration(atlas_coords: Vector2i) → float`

[tile_set.cpp, строка 5178](../source/scene/2f880a9dc947a7.html#f225)

Модификаторы `const`

Возвращает общую длительность (sum of the sum) всех кадров анимации тайла по координатам `atlas_coords`. Это значение необходимо разделить на скорость анимации, чтобы получить фактическую длительность цикла анимации.

<a id="entry-83e3833360fdf8"></a>

### `get_tile_at_coords(atlas_coords: Vector2i) → Vector2i`

[tile_set.cpp, строка 5047](../source/scene/2f880a9dc947a7.html#f212)

Модификаторы `const`

Если есть тайл, покрывающий координаты `atlas_coords`, возвращает верхние левые координаты тайла (следовательно, его идентификатор координат). В противном случае возвращает `Vector2i(-1, -1)`.

<a id="entry-e0b2353e4f588d"></a>

### `get_tile_data(atlas_coords: Vector2i, alternative_tile: int) → TileData`

[tile_set.cpp, строка 5472](../source/scene/2f880a9dc947a7.html#f248)

Модификаторы `const`

Возвращает объект [TileData](type-TileData.md) для указанных координат атласа и альтернативного идентификатора.

<a id="entry-3a3a34f34002a8"></a>

### `get_tile_size_in_atlas(atlas_coords: Vector2i) → Vector2i`

[tile_set.cpp, строка 5188](../source/scene/2f880a9dc947a7.html#f226)

Модификаторы `const`

Возвращает размер тайла (в системе координат сетки) в координатах `atlas_coords`.

<a id="entry-88ae0377968bd3"></a>

### `get_tile_texture_region(atlas_coords: Vector2i, frame: int = 0) → Rect2i`

[tile_set.cpp, строка 5296](../source/scene/2f880a9dc947a7.html#f234)

Модификаторы `const`

Возвращает текстурную область тайла в текстуре атласа. Для анимированных тайлов аргумент `frame` может быть предоставлен для различных кадров анимации.

<a id="entry-facc4643e78933"></a>

### `get_tiles_to_be_removed_on_change(texture: Texture2D, margins: Vector2i, separation: Vector2i, texture_region_size: Vector2i) → PackedVector2Array`

[tile_set.cpp, строка 5265](../source/scene/2f880a9dc947a7.html#f233)

Возвращает массив идентификаторов координат плиток, которые будут автоматически удалены при изменении одного или нескольких из этих свойств: `texture`, `margins`, `separation` или `texture_region_size`. Это можно использовать для отмены изменений, которые могли бы привести к потере данных плиток.

<a id="entry-458e3c675a8a4f"></a>

### `has_room_for_tile(atlas_coords: Vector2i, size: Vector2i, animation_columns: int, animation_separation: Vector2i, frames_count: int, ignored_tile: Vector2i = Vector2i(-1, -1)) → bool`

[tile_set.cpp, строка 5203](../source/scene/2f880a9dc947a7.html#f229)

Модификаторы `const`

Возвращает, достаточно ли места в атласе для создания/изменения тайла с заданными свойствами. Если указан `ignored_tile`, действовать так, как будто заданный тайл отсутствует в атласе. Это можно использовать, когда вы хотите изменить свойства тайла.

<a id="entry-40e8726c4a8924"></a>

### `has_tiles_outside_texture() → bool`

[tile_set.cpp, строка 5231](../source/scene/2f880a9dc947a7.html#f230)

Модификаторы `const`

Проверяет, есть ли в источнике тайлы, которые не попадают в область текстуры (частично или полностью).

<a id="entry-18449fe0866579"></a>

### `move_tile_in_atlas(atlas_coords: Vector2i, new_atlas_coords: Vector2i = Vector2i(-1, -1), new_size: Vector2i = Vector2i(-1, -1)) → void`

[tile_set.cpp, строка 5362](../source/scene/2f880a9dc947a7.html#f240)

Перемещает тайл и его альтернативы из координат `atlas_coords` в координаты `new_atlas_coords` с размером `new_size`. Функция завершится ошибкой, если в указанной области уже присутствует тайл.
Если `new_atlas_coords` равен `Vector2i(-1, -1)`, сохраняются текущие координаты тайла. Если `new_size` равен `Vector2i(-1, -1)`, сохраняется текущий размер тайла.
Чтобы избежать ошибки, сначала проверьте возможность перемещения с помощью `has_room_for_tile`.

<a id="entry-688cc0a039cb46"></a>

### `remove_alternative_tile(atlas_coords: Vector2i, alternative_tile: int) → void`

[tile_set.cpp, строка 5417](../source/scene/2f880a9dc947a7.html#f242)

Удалить альтернативу тайла с альтернативным идентификатором `alternative_tile`.
Вызов этой функции с `alternative_tile`, равным 0, завершится ошибкой, так как базовая альтернатива тайла не может быть удалена.

<a id="entry-1f6f0628f3c6b8"></a>

### `remove_tile(atlas_coords: Vector2i) → void`

[tile_set.cpp, строка 5022](../source/scene/2f880a9dc947a7.html#f210)

Удалить тайл и его альтернативу по координатам `atlas_coords`.

<a id="entry-c61454cdf8d745"></a>

### `set_alternative_tile_id(atlas_coords: Vector2i, alternative_tile: int, new_id: int) → void`

[tile_set.cpp, строка 5431](../source/scene/2f880a9dc947a7.html#f243)

Измените альтернативный идентификатор тайла с `alternative_tile` на `new_id`.
Вызов этой функции с `new_id` равным 0 завершится ошибкой, так как базовую альтернативу тайла нельзя переместить.

<a id="entry-d8d43bcf35ced3"></a>

### `set_tile_animation_columns(atlas_coords: Vector2i, frame_columns: int) → void`

[tile_set.cpp, строка 5055](../source/scene/2f880a9dc947a7.html#f213)

Устанавливает количество столбцов в макете анимации тайла по координатам `atlas_coords`. Если установлено значение 0, то различные кадры анимации располагаются в атласе как одна горизонтальная линия.

<a id="entry-6e3abe347e37a5"></a>

### `set_tile_animation_frame_duration(atlas_coords: Vector2i, frame_index: int, duration: float) → void`

[tile_set.cpp, строка 5162](../source/scene/2f880a9dc947a7.html#f223)

Устанавливает кадр анимации `duration` кадра `frame_index` для тайла по координатам `atlas_coords`.

<a id="entry-062ee85d16ddde"></a>

### `set_tile_animation_frames_count(atlas_coords: Vector2i, frames_count: int) → void`

[tile_set.cpp, строка 5129](../source/scene/2f880a9dc947a7.html#f221)

Устанавливает количество кадров анимации для тайла по координатам `atlas_coords`.

<a id="entry-d588f4c5171de1"></a>

### `set_tile_animation_mode(atlas_coords: Vector2i, mode: int) → void`

[tile_set.cpp, строка 5115](../source/scene/2f880a9dc947a7.html#f219)

Аргумент `mode` · Перечисление `TileSetAtlasSource.TileAnimationMode`

Устанавливает режим анимации тайла в `atlas_coords` на `mode`. См. также `get_tile_animation_mode`.

<a id="entry-d906b51d46de43"></a>

### `set_tile_animation_separation(atlas_coords: Vector2i, separation: Vector2i) → void`

[tile_set.cpp, строка 5078](../source/scene/2f880a9dc947a7.html#f215)

Устанавливает отступ (в ячейках сетки) между каждым тайлом в макете анимации тайла по координатам `atlas_coords`.

<a id="entry-e51f2a853cb8e3"></a>

### `set_tile_animation_speed(atlas_coords: Vector2i, speed: float) → void`

[tile_set.cpp, строка 5101](../source/scene/2f880a9dc947a7.html#f217)

Устанавливает скорость анимации тайла по координатам `atlas_coords`.

## Свойства

<a id="entry-8cbcc0fd38b4fe"></a>

### `margins`

Тип `Vector2i` · Запись `set_margins` · Чтение `get_margins` · По умолчанию `Vector2i(0, 0)`

Поля в пикселях для смещения начала сетки в текстуре.

<a id="entry-213dd1d790b5dc"></a>

### `separation`

Тип `Vector2i` · Запись `set_separation` · Чтение `get_separation` · По умолчанию `Vector2i(0, 0)`

Разделение в пикселях между каждой областью текстуры тайла сетки.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

Текстура атласа.

<a id="entry-2342e2299edddc"></a>

### `texture_region_size`

Тип `Vector2i` · Запись `set_texture_region_size` · Чтение `get_texture_region_size` · По умолчанию `Vector2i(16, 16)`

Базовый размер тайла в текстуре (в пикселях). Этот размер должен быть больше или равен значению `tile_size` TileSet.

<a id="entry-b6f0d69e3fe1b5"></a>

### `use_texture_padding`

Тип `bool` · Запись `set_use_texture_padding` · Чтение `get_use_texture_padding` · По умолчанию `true`

Если `true`, генерирует внутреннюю текстуру с дополнительным отступом в один пиксель вокруг каждого тайла. Отступ текстуры позволяет избежать распространенного артефакта, когда линии появляются между тайлами.
Отключение этого параметра может привести к небольшому улучшению производительности, поскольку создание внутренней текстуры требует как памяти, так и времени обработки при изменении ресурса TileSetAtlasSource.

## Константы и перечисления

<a id="entry-54de20f437900f"></a>

### `TILE_ANIMATION_MODE_DEFAULT`

Значение `0` · Перечисление `TileAnimationMode`

Анимация плиток запускается одновременно и выглядит идентично.

<a id="entry-41ae06553bc952"></a>

### `TILE_ANIMATION_MODE_RANDOM_START_TIMES`

Значение `1` · Перечисление `TileAnimationMode`

Анимация плиток запускается в случайные моменты времени и выглядит разнообразно.

<a id="entry-0bf0a9b819b881"></a>

### `TILE_ANIMATION_MODE_MAX`

Значение `2` · Перечисление `TileAnimationMode`

Представляет размер перечисления `TileAnimationMode`.

<a id="entry-a1aca761e0ca02"></a>

### `TRANSFORM_FLIP_H`

Значение `4096`

Представляет флаг горизонтального переворота ячейки. Следует использовать напрямую с [TileMapLayer](type-TileMapLayer.md) для переворота размещенных тайлов путем изменения их альтернативных идентификаторов (ID).


```
var alternate_id = $TileMapLayer.get_cell_alternative_tile(Vector2i(2, 2))
if not alternate_id & TileSetAtlasSource.TRANSFORM_FLIP_H:
	# Если тайл еще не перевернут, переверните его.
	$TileMapLayer.set_cell(Vector2i(2, 2), source_id, atlas_coords, alternate_id | TileSetAtlasSource.TRANSFORM_FLIP_H)
```


**Примечание:** Эти преобразования можно объединить для создания эквивалента поворотов на 0, 90, 180 и 270 градусов, как показано ниже:


```
enum TileTransform {
	ROTATE_0 = 0,
	ROTATE_90 = TileSetAtlasSource.TRANSFORM_TRANSPOSE | TileSetAtlasSource.TRANSFORM_FLIP_H,
	ROTATE_180 = TileSetAtlasSource.TRANSFORM_FLIP_H | TileSetAtlasSource.TRANSFORM_FLIP_V,
	ROTATE_270 = TileSetAtlasSource.TRANSFORM_TRANSPOSE | TileSetAtlasSource.TRANSFORM_FLIP_V,
}
```

<a id="entry-0194a065140d4e"></a>

### `TRANSFORM_FLIP_V`

Значение `8192`

Представляет флаг вертикального переворота ячейки. См. `TRANSFORM_FLIP_H` для использования.

<a id="entry-82253471ab0e99"></a>

### `TRANSFORM_TRANSPOSE`

Значение `16384`

Представляет транспонированный флаг ячейки. См. `TRANSFORM_FLIP_H` для использования.

## Дополнительные методы в дампе Windows

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[tile_set.cpp, строка 4662](../source/scene/2f880a9dc947a7.html#f195)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[tile_set.cpp, строка 4677](../source/scene/2f880a9dc947a7.html#f196)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1ceb13db42d1b6"></a>

### `set_margins(margins: Vector2i) → void`

[tile_set.cpp, строка 4681](../source/scene/2f880a9dc947a7.html#f197)

Записывает значение свойства `margins`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9c19d237543273"></a>

### `get_margins() → Vector2i`

[tile_set.cpp, строка 4693](../source/scene/2f880a9dc947a7.html#f198)

Возвращает значение свойства `margins`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a36bbd81313ca8"></a>

### `set_separation(separation: Vector2i) → void`

[tile_set.cpp, строка 4697](../source/scene/2f880a9dc947a7.html#f199)

Записывает значение свойства `separation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f1d98fbd80e47e"></a>

### `get_separation() → Vector2i`

[tile_set.cpp, строка 4709](../source/scene/2f880a9dc947a7.html#f200)

Возвращает значение свойства `separation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c4f749938d293"></a>

### `set_texture_region_size(texture_region_size: Vector2i) → void`

[tile_set.cpp, строка 4713](../source/scene/2f880a9dc947a7.html#f201)

Записывает значение свойства `texture_region_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee7df07bd6340c"></a>

### `get_texture_region_size() → Vector2i`

[tile_set.cpp, строка 4725](../source/scene/2f880a9dc947a7.html#f202)

Возвращает значение свойства `texture_region_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-353be3f4c786c7"></a>

### `set_use_texture_padding(use_texture_padding: bool) → void`

[tile_set.cpp, строка 4729](../source/scene/2f880a9dc947a7.html#f203)

Записывает значение свойства `use_texture_padding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0beb030cfbb936"></a>

### `get_use_texture_padding() → bool`

[tile_set.cpp, строка 4738](../source/scene/2f880a9dc947a7.html#f204)

Возвращает значение свойства `use_texture_padding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/tile_set.cpp](../source/scene/2f880a9dc947a7.html)
