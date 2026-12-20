# DrawableTexture2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/DrawableTexture2D.xml)

2D текстура, поддерживающая отрисовку самой на себя с помощью вызовов Blit.

2D текстура, которую можно изменять с помощью вызовов blit, копируя изображение с целевой текстуры на себя. В основном предназначена для управления в коде; пользователь должен вызвать `setup` для инициализации состояния перед отрисовкой. Каждый вызов `blit_rect` принимает как минимум прямоугольник (область для отрисовки) и другую текстуру (что именно нужно отрисовать). Вызовы отрисовки используют шейдер Texture_Blit для обработки и вычисления результата, пиксель за пикселем. Пользователи могут предоставлять собственные ShaderMaterial с пользовательскими шейдерами Texture_Blit для более сложных сценариев поведения.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-cc8f19e81936d3"></a>

### `blit_rect(rect: Rect2i, source: Texture2D, modulate: Color = Color(1, 1, 1, 1), mipmap: int = 0, material: Material = null) → void`

[drawable_texture_2d.cpp, строка 153](../source/scene/01694f409156b7.html#f15)

Рисует на заданном `rect` участке этой текстуры, копируя изображение из заданного `source`. В качестве цвета для шейдера можно передать `modulate`, но по умолчанию он белый. Значение `mipmap` позволяет указать отрисовку на более низком уровне мипмапа. Параметр `material` может принимать объект ShaderMaterial с шейдером TextureBlit для настройки поведения отрисовки.

**experimental** 

<a id="entry-361a4a8317f74e"></a>

### `blit_rect_multi(rect: Rect2i, sources: Texture2D[], extra_targets: DrawableTexture2D[], modulate: Color = Color(1, 1, 1, 1), mipmap: int = 0, material: Material = null) → void`

[drawable_texture_2d.cpp, строка 183](../source/scene/01694f409156b7.html#f16)

Рисует на заданном `rect` участке этой текстуры, а также на не более чем 3 объектах DrawableTexture `extra_targets`. Все `extra_targets` должны иметь тот же размер и формат DrawableFormat, что и исходный целевой объект, иначе шейдер может завершиться ошибкой. Ожидает до 4 объектов Texture `sources`, но заменит отсутствующие `sources` текстурами Black по умолчанию.

**experimental** 

<a id="entry-3da6cc507b9e03"></a>

### `generate_mipmaps() → void`

[drawable_texture_2d.cpp, строка 225](../source/scene/01694f409156b7.html#f18)

Пересчитывает мипмапы для этой текстуры по запросу.

<a id="entry-2583cbe210c641"></a>

### `get_use_mipmaps() → bool`

[drawable_texture_2d.cpp, строка 118](../source/scene/01694f409156b7.html#f10)

Модификаторы `const`

Возвращает `true`, если для этого объекта DrawableTexture задано использование мипмапов.

<a id="entry-0f7173f3223839"></a>

### `set_format(format: int) → void`

Аргумент `format` · Перечисление `DrawableTexture2D.DrawableFormat`

Задает формат этого DrawableTexture.

<a id="entry-80ddd237fa3e8e"></a>

### `set_use_mipmaps(mipmaps: bool) → void`

[drawable_texture_2d.cpp, строка 109](../source/scene/01694f409156b7.html#f9)

Определяет, следует ли использовать мипмапы для этого объекта DrawableTexture.

<a id="entry-7ffaa4463aa1f9"></a>

### `setup(width: int, height: int, format: int, color: Color = Color(1, 1, 1, 1), use_mipmaps: bool = false) → void`

[drawable_texture_2d.cpp, строка 60](../source/scene/01694f409156b7.html#f3)

Аргумент `format` · Перечисление `DrawableTexture2D.DrawableFormat`

Инициализирует DrawableTexture белой текстурой заданных параметров: `width`, `height` и `format`.

**experimental** 

## Свойства

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для DrawableTexture2D.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

## Константы и перечисления

<a id="entry-d4fc5e19d96661"></a>

### `DRAWABLE_FORMAT_RGBA8`

Значение `0` · Перечисление `DrawableFormat`

Текстурный формат OpenGL RGBA, состоящий из четырех компонентов, каждый с 8-битной глубиной цвета.

<a id="entry-18b57294d6bbfa"></a>

### `DRAWABLE_FORMAT_RGBA8_SRGB`

Значение `1` · Перечисление `DrawableFormat`

Текстурный формат OpenGL RGBA с четырьмя компонентами, каждый с 8-битной глубиной цвета.
При отрисовке выполняется преобразование цветового пространства sRGB в линейное.

<a id="entry-5b7f4e9db24b6a"></a>

### `DRAWABLE_FORMAT_RGBAH`

Значение `2` · Перечисление `DrawableFormat`

Текстурный формат OpenGL GL_RGBA16F, состоящий из четырех компонентов, каждый из которых представляет собой 16-битное значение с плавающей запятой "половинной точности".

<a id="entry-60eb88399ba65a"></a>

### `DRAWABLE_FORMAT_RGBAF`

Значение `3` · Перечисление `DrawableFormat`

Текстурный формат OpenGL GL_RGBA32F, состоящий из четырех компонентов, каждый из которых представляет собой 32-битное значение с плавающей запятой.

## Реализация в исходниках

- [scene/resources/drawable_texture_2d.cpp](../source/scene/01694f409156b7.html)
