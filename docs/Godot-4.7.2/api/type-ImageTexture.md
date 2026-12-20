# ImageTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ImageTexture.xml)

[Texture2D](type-Texture2D.md) на основе [Image](type-Image.md).

[Texture2D](type-Texture2D.md) на основе [Image](type-Image.md). Для отображения изображения, необходимо создать [ImageTexture](type-ImageTexture.md) с помощью метода `create_from_image`:


```
var image = Image.load_from_file("res://icon.svg")
var texture = ImageTexture.create_from_image(image)
$Sprite2D.texture = texture
```


Таким образом, текстуры можно создавать во время выполнения, загружая изображения как из редактора, так и извне.
**Предупреждение:** Предпочтительнее загружать импортированные текстуры с помощью `@GDScript.load`, чем загружать их из файловой системы динамически с помощью `Image.load`, так как это может не работать в экспортированных проектах:


```
var texture = load("res://icon.svg")
$Sprite2D.texture = texture
```


Это связано с тем, что изображения сначала должны быть импортированы как [CompressedTexture2D](type-CompressedTexture2D.md), чтобы быть загруженными с помощью `@GDScript.load`. Если вы все равно хотите загрузить файл изображения, как и любой другой [Resource](type-Resource.md), импортируйте его как ресурс [Image](type-Image.md), а затем загрузите его обычным образом с помощью метода `@GDScript.load`.
**Примечание:** Изображение можно получить из импортированной текстуры с помощью метода `Texture2D.get_image`, который возвращает копию изображения:


```
var texture = load("res://icon.svg")
var image = texture.get_image()
```


[ImageTexture](type-ImageTexture.md) не предназначен для управления из интерфейса редактора напрямую и в основном полезен для динамического рендеринга изображений на экране с помощью кода. Если вам нужно создавать изображения процедурно из редактора, рассмотрите возможность сохранения и импорта изображений в качестве пользовательских ресурсов текстур, реализующих новый [EditorImportPlugin](type-EditorImportPlugin.md).
**Примечание:** Максимальный размер текстуры составляет 16384×16384 пикселей из-за ограничений графического оборудования.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Importing images](../manual/tutorials/assets_pipeline/importing_images.html)

## Методы

<a id="entry-7fcaf575704e19"></a>

### `create_from_image(image: Image) → ImageTexture`

[image_texture.cpp, строка 58](../source/scene/1eee8cbb1d8927.html#f1)

Модификаторы `static`

Создает новый [ImageTexture](type-ImageTexture.md) и инициализирует его, выделяя и устанавливая данные из [Image](type-Image.md).

<a id="entry-17d9e68d3cf847"></a>

### `set_image(image: Image) → void`

[image_texture.cpp, строка 68](../source/scene/1eee8cbb1d8927.html#f2)

Заменяет данные текстуры новым [Image](type-Image.md). Это перераспределит новую память для текстуры.
Если вы хотите обновить изображение, но не хотите менять его параметры (формат, размер), используйте `update` для лучшей производительности.

<a id="entry-e1de7b9a657c78"></a>

### `set_size_override(size: Vector2i) → void`

[image_texture.cpp, строка 212](../source/scene/1eee8cbb1d8927.html#f16)

Изменяет размер текстуры до указанных размеров.

<a id="entry-27472b4f14b36c"></a>

### `update(image: Image) → void`

[image_texture.cpp, строка 97](../source/scene/1eee8cbb1d8927.html#f4)

Заменяет данные текстуры новым [Image](type-Image.md).
**Примечание:** Текстуру необходимо создать с помощью `create_from_image` или сначала инициализировать с помощью метода `set_image`, прежде чем ее можно будет обновить. Новые размеры изображения, формат и конфигурация mip-карт должны соответствовать конфигурации изображения существующей текстуры.
Используйте этот метод `set_image`, если вам нужно часто обновлять текстуру, что быстрее, чем выделять дополнительную память для новой текстуры каждый раз.

## Свойства

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для ImageTexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

## Реализация в исходниках

- [scene/resources/image_texture.cpp](../source/scene/1eee8cbb1d8927.html)
