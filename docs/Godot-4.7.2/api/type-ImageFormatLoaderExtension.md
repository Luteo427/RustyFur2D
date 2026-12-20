# ImageFormatLoaderExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ImageFormatLoader](type-ImageFormatLoader.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ImageFormatLoaderExtension.xml)

Базовый класс для создания расширений [ImageFormatLoader](type-ImageFormatLoader.md) (добавление поддержки дополнительных форматов изображений).

Движок поддерживает несколько форматов изображений из коробки (PNG, SVG, JPEG, WebP и многие другие), но вы можете реализовать поддержку дополнительных форматов изображений, расширив этот класс.
Обязательно соблюдайте задокументированные типы возвращаемых данных и значения. Вам следует создать его экземпляр и вызвать `add_format_loader`, чтобы зарегистрировать этот загрузчик во время фазы инициализации.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-2ae5f6297f2ece"></a>

### `_get_recognized_extensions() → PackedStringArray`

Модификаторы `virtual const`

Возвращает список расширений файлов для этого формата изображения. Файлы с заданными расширениями будут рассматриваться как файлы изображений и загружаться с использованием этого класса.

<a id="entry-fb1ea43eeb8a08"></a>

### `_load_image(image: Image, fileaccess: FileAccess, flags: int, scale: float) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Аргумент `flags` · Перечисление `ImageFormatLoader.LoaderFlags` · Битовая маска `true`

Загружает содержимое `fileaccess` в предоставленный `image`.

<a id="entry-329b6bf59ade94"></a>

### `add_format_loader() → void`

[image_loader.cpp, строка 68](../source/core/ec7a7145bbfd8f.html#f4)

Добавьте этот загрузчик формата в движок, что позволит ему распознавать расширения файлов, возвращаемые `_get_recognized_extensions`.

<a id="entry-b315111d5b62b3"></a>

### `remove_format_loader() → void`

[image_loader.cpp, строка 72](../source/core/ec7a7145bbfd8f.html#f5)

Удалите этот загрузчик формата из движка.

## Реализация в исходниках

- [core/io/image_loader.cpp](../source/core/ec7a7145bbfd8f.html)
