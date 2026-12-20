# OpenXRFutureResult

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRFutureResult.xml)

Объект результата, отслеживающий асинхронный результат объекта OpenXR Future.

Объект результата, отслеживающий асинхронный результат объекта OpenXR Future. Этот объект можно использовать для отслеживания статуса результата.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-64b9e28d69412e"></a>

### `cancel_future() → void`

[openxr_future_extension.cpp, строка 97](../source/modules/f194671012b769.html#f8)

Отмена этого будущего прервет и остановит асинхронную функцию.

<a id="entry-f8532bd24967a1"></a>

### `get_future() → int`

[openxr_future_extension.cpp, строка 81](../source/modules/f194671012b769.html#f4)

Модификаторы `const`

Верните значение `XrFutureEXT`, к которому относится этот результат.

<a id="entry-52c7c120a46b1f"></a>

### `get_result_value() → Variant`

[openxr_future_extension.cpp, строка 93](../source/modules/f194671012b769.html#f7)

Модификаторы `const`

Возвращает результирующее значение нашей асинхронной функции (если установлено расширением). Тип этого результирующего значения зависит от вызываемой функции. Обратитесь к документации соответствующей функции.

<a id="entry-65ca05cb5945dd"></a>

### `get_status() → int`

[openxr_future_extension.cpp, строка 77](../source/modules/f194671012b769.html#f3)

Модификаторы `const`

Перечисление результата `OpenXRFutureResult.ResultStatus`

Возвращает статус этого результата.

<a id="entry-a4a7e203e62c45"></a>

### `set_result_value(result_value: Variant) → void`

[openxr_future_extension.cpp, строка 89](../source/modules/f194671012b769.html#f6)

Сохраняет значение результата, которое мы предоставляем пользователю.
**Примечание:** Этот метод должен вызываться только расширением OpenXR, реализующим асинхронную функцию.

## Сигналы

<a id="entry-6032daf99304a6"></a>

### `completed(result: OpenXRFutureResult)`

Испускается, когда асинхронная функция завершена или отменена.

## Константы и перечисления

<a id="entry-fa184ff024a8b3"></a>

### `RESULT_RUNNING`

Значение `0` · Перечисление `ResultStatus`

Асинхронная функция работает.

<a id="entry-debb98b4c12232"></a>

### `RESULT_FINISHED`

Значение `1` · Перечисление `ResultStatus`

Асинхронная функция завершена.

<a id="entry-213e0f1396d758"></a>

### `RESULT_CANCELLED`

Значение `2` · Перечисление `ResultStatus`

Асинхронная функция отменена.

## Реализация в исходниках

- [modules/openxr/extensions/openxr_future_extension.cpp](../source/modules/f194671012b769.html)
