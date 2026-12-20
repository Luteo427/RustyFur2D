# GradientTexture1D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GradientTexture1D.xml)

Одномерная текстура, использующая цвета, полученные из [Gradient](type-Gradient.md).

1D-текстура, которая получает цвета из [Gradient](type-Gradient.md) для заполнения данных текстуры. Текстура заполняется путем выборки градиента для каждого пикселя. Поэтому текстура не обязательно представляет собой точную копию градиента, так как она может пропускать некоторые цвета, если пикселей недостаточно. См. также [GradientTexture2D](type-GradientTexture2D.md), [CurveTexture](type-CurveTexture.md) и [CurveXYZTexture](type-CurveXYZTexture.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-5e56ff836f8eb9"></a>

### `gradient`

Тип `Gradient` · Запись `set_gradient` · Чтение `get_gradient`

[Gradient](type-Gradient.md), используемый для заливки текстуры.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для GradientTexture1D.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-025799a412afc0"></a>

### `use_hdr`

Тип `bool` · Запись `set_use_hdr` · Чтение `is_using_hdr` · По умолчанию `false`

Если `true`, сгенерированная текстура будет поддерживать высокий динамический диапазон (формат `Image.FORMAT_RGBAF`). Это позволяет работать эффектам свечения, если `Environment.glow_enabled` имеет значение `true`. Если `false`, сгенерированная текстура будет использовать низкий динамический диапазон; слишком яркие цвета будут ограничены (формат `Image.FORMAT_RGBA8`).

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `int` · Запись `set_width` · Чтение `get_width` · По умолчанию `256`

Количество образцов цвета, которые будут получены из [Gradient](type-Gradient.md).

## Дополнительные методы в дампе Windows

<a id="entry-ef6159302220d6"></a>

### `set_gradient(gradient: Gradient) → void`

[gradient_texture.cpp, строка 64](../source/scene/07c3cddd567720.html#f3)

Записывает значение свойства `gradient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1226d50aef0564"></a>

### `get_gradient() → Gradient`

[gradient_texture.cpp, строка 79](../source/scene/07c3cddd567720.html#f4)

Возвращает значение свойства `gradient`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6bc67f80791973"></a>

### `set_width(width: int) → void`

[gradient_texture.cpp, строка 145](../source/scene/07c3cddd567720.html#f7)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ab7e30e98d0255"></a>

### `set_use_hdr(enabled: bool) → void`

[gradient_texture.cpp, строка 156](../source/scene/07c3cddd567720.html#f9)

Записывает значение свойства `use_hdr`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-352790ff8436e4"></a>

### `is_using_hdr() → bool`

[gradient_texture.cpp, строка 166](../source/scene/07c3cddd567720.html#f10)

Возвращает значение свойства `use_hdr`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/gradient_texture.cpp](../source/scene/07c3cddd567720.html)
- [scene/resources/gradient_texture.h](../source/scene/1f9e366bd3aad8.html)
