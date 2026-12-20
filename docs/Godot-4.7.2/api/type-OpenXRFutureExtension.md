# OpenXRFutureExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRExtensionWrapper](type-OpenXRExtensionWrapper.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRFutureExtension.xml)

Расширение OpenXR Future позволяет использовать асинхронные API.

Это расширение поддержки в OpenXR, которое позволяет другим расширениям OpenXR запускать асинхронные функции и получать обратный вызов после завершения этой функции. Оно не предназначено для использования в GDScript, но к нему можно получить доступ из GDExtension.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-a0b93037c858ca"></a>

### `cancel_future(future: int) → void`

[openxr_future_extension.cpp, строка 201](../source/modules/f194671012b769.html#f21)

Отменяет выполняемое будущее. `future` должен быть значением `XrFutureEXT`, ранее возвращенным API, запустившим асинхронную функцию.

<a id="entry-72512ad9488722"></a>

### `is_active() → bool`

[openxr_future_extension.cpp, строка 182](../source/modules/f194671012b769.html#f18)

Модификаторы `const`

Возвращает `true`, если в используемой среде выполнения OpenXR доступны фьючерсы (futures). Эта функция вернет пригодный для использования результат только после инициализации OpenXR.

<a id="entry-19e2c16f8d9943"></a>

### `register_future(future: int, on_success: Callable = Callable()) → OpenXRFutureResult`

[openxr_future_extension.cpp, строка 186](../source/modules/f194671012b769.html#f19)

Зарегистрируйте объект OpenXR Future, чтобы мы могли отслеживать завершение. `future` должен быть значением `XrFutureEXT`, ранее возвращенным API, который запустил асинхронную функцию.
Вы можете дополнительно указать `on_success`, он будет вызван при успешном завершении future.
Или вы можете использовать возвращенный объект [OpenXRFutureResult](type-OpenXRFutureResult.md), чтобы `await` его сигнала `OpenXRFutureResult.completed`.


```
var future_result = OpenXRFutureExtension.register_future(future)
await future_result.completed
if future_result.get_status() == OpenXRFutureResult.RESULT_FINISHED:
	# Управляйте своим успехом
	pass
```

## Реализация в исходниках

- [modules/openxr/extensions/openxr_future_extension.cpp](../source/modules/f194671012b769.html)
