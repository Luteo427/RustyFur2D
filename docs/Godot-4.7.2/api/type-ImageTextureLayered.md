# ImageTextureLayered

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ImageTextureLayered.xml)

Базовый класс для типов текстур, которые содержат данные нескольких [ImageTexture](type-ImageTexture.md). Каждое изображение имеет одинаковый размер и формат.

Базовый класс для [Texture2DArray](type-Texture2DArray.md), [Cubemap](type-Cubemap.md) и [CubemapArray](type-CubemapArray.md). Не может использоваться напрямую, но содержит все функции, необходимые для доступа к производным типам ресурсов. См. также [Texture3D](type-Texture3D.md).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-a5cee306a27429"></a>

### `create_from_images(images: Image[]) → int`

[image_texture.cpp, строка 297](../source/scene/1eee8cbb1d8927.html#f29)

Перечисление результата `Error`

Создает [ImageTextureLayered](type-ImageTextureLayered.md) из массива [Image](type-Image.md). См. `Image.create` для ожидаемого формата данных. Первое изображение определяет ширину, высоту, формат изображения и настройку mipmapping. Другие изображения *должны* иметь ту же ширину, высоту, формат изображения и настройку mipmapping.
Каждое [Image](type-Image.md) представляет один `layer`.


```
# Заполните массив изображений разными цветами.
var images = []
const LAYERS = 6
for i in LAYERS:
	var image = Image.create_empty(128, 128, false, Image.FORMAT_RGB8)
	if i % 3 == 0:
		image.fill(Color.RED)
	elif i % 3 == 1:
		image.fill(Color.GREEN)
	else:
		image.fill(Color.BLUE)
	images.push_back(image)

# Создайте и сохраните массив 2D-текстур. Массив изображений должен содержать не менее 1 изображения.
var texture_2d_array = Texture2DArray.new()
texture_2d_array.create_from_images(images)
ResourceSaver.save(texture_2d_array, "res://texture_2d_array.res", ResourceSaver.FLAG_COMPRESS)

# Создайте и сохраните кубическую карту. Массив изображений должен содержать ровно 6 изображений.
# Изображения кубической карты указаны в следующем порядке: X+, X-, Y+, Y-, Z+, Z-
# (в системе координат Годо Y+ — «вверх», а Z- — «вперед»).
var cubemap = Cubemap.new()
cubemap.create_from_images(images)
ResourceSaver.save(cubemap, "res://cubemap.res", ResourceSaver.FLAG_COMPRESS)

# Создайте и сохраните массив кубических карт. Массив изображений должен иметь число изображений, кратное 6.
# Изображения каждой кубической карты указываются в следующем порядке: X+, X-, Y+, Y-, Z+, Z-
# (в системе координат Годо Y+ — «вверх», а Z- — «вперед»).
var cubemap_array = CubemapArray.new()
cubemap_array.create_from_images(images)
ResourceSaver.save(cubemap_array, "res://cubemap_array.res", ResourceSaver.FLAG_COMPRESS)
```

<a id="entry-03b32d33d93565"></a>

### `update_layer(image: Image, layer: int) → void`

[image_texture.cpp, строка 341](../source/scene/1eee8cbb1d8927.html#f30)

Заменяет существующие данные [Image](type-Image.md) в указанном `layer` этим новым изображением.
Указанное [Image](type-Image.md) должно иметь ту же ширину, высоту, формат изображения и флаг MIP-отображения, что и остальные указанные изображения.
Если формат изображения не поддерживается, он будет распакован и преобразован в аналогичный и поддерживаемый `Image.Format`.
Обновление происходит немедленно: оно синхронизируется с рисованием.

## Реализация в исходниках

- [scene/resources/image_texture.cpp](../source/scene/1eee8cbb1d8927.html)
