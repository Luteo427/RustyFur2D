# PortableCompressedTexture2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PortableCompressedTexture2D.xml)

Предоставляет сжатую текстуру для диска и/или видеопамяти в переносимом виде.

Этот класс позволяет хранить сжатые текстуры как автономные (не импортируемые) ресурсы.
Для 2D-использования (сжатые на диске, несжатые в VRAM) рекомендуются режимы с потерями и без потерь. Для 3D-использования (сжатые в VRAM) это зависит от целевой платформы.
Если вы собираетесь использовать только настольные компьютеры, рекомендуются S3TC или BPTC. Только для мобильных устройств рекомендуется ETC2.
Для портативных автономных 3D-текстур, которые работают как на настольных компьютерах, так и на мобильных устройствах, рекомендуется Basis Universal (хотя он имеет небольшую стоимость качества и более длительное время сжатия в качестве компромисса).
Этот ресурс предназначен для создания из кода.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5c356d1c67f0b6"></a>

### `create_from_image(image: Image, compression_mode: int, normal_map: bool = false, lossy_quality: float = 0.8) → void`

[portable_compressed_texture.cpp, строка 154](../source/scene/ca241dd877dc1e.html#f4)

Аргумент `compression_mode` · Перечисление `PortableCompressedTexture2D.CompressionMode`

Инициализирует сжатую текстуру из базового изображения. Необходимо указать режим сжатия.
`normal_map` рекомендуется для обеспечения оптимального качества, если это изображение будет использоваться как карта нормалей.
Если запрашивается сжатие с потерями, можно указать настройку качества. Это соответствует качеству сжатия WebP с потерями.

<a id="entry-2fab62133ba513"></a>

### `get_compression_mode() → int`

[portable_compressed_texture.cpp, строка 147](../source/scene/ca241dd877dc1e.html#f2)

Модификаторы `const`

Перечисление результата `PortableCompressedTexture2D.CompressionMode`

Возвращает используемый режим сжатия (действителен после инициализации).

<a id="entry-46eb6b9bd8b0f4"></a>

### `is_keeping_all_compressed_buffers() → bool`

[portable_compressed_texture.cpp, строка 350](../source/scene/ca241dd877dc1e.html#f19)

Модификаторы `static`

Возвращает `true`, если флаг переопределен для всех текстур этого типа.

<a id="entry-460e56dcd1cb1e"></a>

### `set_basisu_compressor_params(uastc_level: int, rdo_quality_loss: float) → void`

[portable_compressed_texture.cpp, строка 365](../source/scene/ca241dd877dc1e.html#f22)

Устанавливает параметры компрессора для сжатия Basis Universal. См. также настройки в [ResourceImporterTexture](type-ResourceImporterTexture.md).
**Примечание:** Для корректной работы этот метод необходимо вызвать перед `create_from_image`.

<a id="entry-ee8116362974f5"></a>

### `set_keep_all_compressed_buffers(keep: bool) → void`

[portable_compressed_texture.cpp, строка 346](../source/scene/ca241dd877dc1e.html#f18)

Модификаторы `static`

Если `keep` имеет значение `true`, то этот флаг переопределяется глобально для всех текстур этого типа. В основном это используется редактором.

## Свойства

<a id="entry-ee7e5371d58851"></a>

### `keep_compressed_buffer`

Тип `bool` · Запись `set_keep_compressed_buffer` · Чтение `is_keeping_compressed_buffer` · По умолчанию `false`

Если `true`, то при запуске в редакторе эта текстура будет хранить сжатые исходные данные в памяти, что позволит данным сохраняться после загрузки. В противном случае сжатые исходные данные теряются после загрузки, и текстуру нельзя будет сохранить повторно.
**Примечание:** Для корректной работы этого свойства его необходимо установить перед `create_from_image`.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для PortableCompressedTexture2D.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-60da51ef2da41a"></a>

### `size_override`

Тип `Vector2` · Запись `set_size_override` · Чтение `get_size_override` · По умолчанию `Vector2(0, 0)`

Позволяет изменить размер текстуры (только для 2D).

## Константы и перечисления

<a id="entry-e70452379c0be2"></a>

### `COMPRESSION_MODE_LOSSLESS`

Значение `0` · Перечисление `CompressionMode`

Выбирает режим упаковки переносимой сжатой текстуры · LOSSLESS.

<a id="entry-c1fe45846fbcb1"></a>

### `COMPRESSION_MODE_LOSSY`

Значение `1` · Перечисление `CompressionMode`

Выбирает режим упаковки переносимой сжатой текстуры · LOSSY.

<a id="entry-103c48a045608b"></a>

### `COMPRESSION_MODE_BASIS_UNIVERSAL`

Значение `2` · Перечисление `CompressionMode`

Выбирает режим упаковки переносимой сжатой текстуры · BASIS_UNIVERSAL.

<a id="entry-a98dbedbc816d6"></a>

### `COMPRESSION_MODE_S3TC`

Значение `3` · Перечисление `CompressionMode`

Выбирает режим упаковки переносимой сжатой текстуры · S3TC.

<a id="entry-a1fbc869d9a885"></a>

### `COMPRESSION_MODE_ETC2`

Значение `4` · Перечисление `CompressionMode`

Выбирает режим упаковки переносимой сжатой текстуры · ETC2.

<a id="entry-c93f4485d4864f"></a>

### `COMPRESSION_MODE_BPTC`

Значение `5` · Перечисление `CompressionMode`

Выбирает режим упаковки переносимой сжатой текстуры · BPTC.

<a id="entry-38dfdf9713d76d"></a>

### `COMPRESSION_MODE_ASTC`

Значение `6` · Перечисление `CompressionMode`

Выбирает режим упаковки переносимой сжатой текстуры · ASTC.

## Дополнительные методы в дампе Windows

<a id="entry-0de3c269618836"></a>

### `set_size_override(size: Vector2) → void`

[portable_compressed_texture.cpp, строка 327](../source/scene/ca241dd877dc1e.html#f15)

Записывает значение свойства `size_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb6c385546919d"></a>

### `get_size_override() → Vector2`

[portable_compressed_texture.cpp, строка 332](../source/scene/ca241dd877dc1e.html#f16)

Возвращает значение свойства `size_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-05f3d4f87a0def"></a>

### `set_keep_compressed_buffer(keep: bool) → void`

[portable_compressed_texture.cpp, строка 354](../source/scene/ca241dd877dc1e.html#f20)

Записывает значение свойства `keep_compressed_buffer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-55a7afc6467d1e"></a>

### `is_keeping_compressed_buffer() → bool`

[portable_compressed_texture.cpp, строка 361](../source/scene/ca241dd877dc1e.html#f21)

Возвращает значение свойства `keep_compressed_buffer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/portable_compressed_texture.cpp](../source/scene/ca241dd877dc1e.html)
