# OpenXRAndroidThreadSettingsExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRExtensionWrapper](type-OpenXRExtensionWrapper.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRAndroidThreadSettingsExtension.xml)

Оборачивает расширение [XR_KHR_android_thread_settings](https://registry.khronos.org/OpenXR/specs/1.1/html/xrspec.html#XR_KHR_android_thread_settings).

Для комфортной работы XR-технологий важно, чтобы приложения быстро и стабильно доставляли кадры. Чтобы гарантировать, что важные потоки приложения получат свою полную долю времени, эти потоки должны быть идентифицированы для системы, которая соответствующим образом скорректирует их приоритет планирования.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-414e26d968fb1e"></a>

### `set_application_thread_type(thread_type: int, thread_id: int = 0) → bool`

[openxr_android_thread_settings_extension.cpp, строка 102](../source/modules/15c7af924c158d.html#f7)

Аргумент `thread_type` · Перечисление `OpenXRAndroidThreadSettingsExtension.ThreadType`

Устанавливает тип потока для заданного потока, чтобы среда выполнения XR могла соответствующим образом скорректировать свой приоритет планирования.
`thread_id` относится к идентификатору потока ОС (т.е. из `gettid()`). Если `thread_id` равно `0`, это устанавливает тип потока для текущего потока.
**ПРИМЕЧАНИЕ:** Идентификатор, возвращаемый `Thread.get_id`, несовместим с `thread_id`.

## Константы и перечисления

<a id="entry-4be9b80bf9082e"></a>

### `THREAD_TYPE_APPLICATION_MAIN`

Значение `0` · Перечисление `ThreadType`

Это указывает среде выполнения XR на то, что поток выполняет критически важные по времени задачи ЦП.

<a id="entry-2d7733380201f9"></a>

### `THREAD_TYPE_APPLICATION_WORKER`

Значение `1` · Перечисление `ThreadType`

Это указывает среде выполнения XR на то, что поток выполняет фоновые задачи ЦП.

<a id="entry-9dabb83150d2a6"></a>

### `THREAD_TYPE_RENDERER_MAIN`

Значение `2` · Перечисление `ThreadType`

Это указывает среде выполнения XR на то, что поток выполняет критически важные по времени задачи для графического устройства.

<a id="entry-cefa57f1a7ccb0"></a>

### `THREAD_TYPE_RENDERER_WORKER`

Значение `3` · Перечисление `ThreadType`

Это указывает среде выполнения XR на то, что поток выполняет фоновые задачи для графических устройств.

## Реализация в исходниках

- [modules/openxr/extensions/openxr_android_thread_settings_extension.cpp](../source/modules/15c7af924c158d.html)
