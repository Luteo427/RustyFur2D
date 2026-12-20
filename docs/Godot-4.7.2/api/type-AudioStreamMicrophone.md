# AudioStreamMicrophone

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamMicrophone.xml)

Воспроизводит входные аудиоданные в реальном времени.

При использовании непосредственно в узле [AudioStreamPlayer](type-AudioStreamPlayer.md) [AudioStreamMicrophone](type-AudioStreamMicrophone.md) воспроизводит вход микрофона в реальном времени. Это можно использовать вместе с [AudioEffectCapture](type-AudioEffectCapture.md) для обработки данных или их сохранения.
**Примечание:** `ProjectSettings.audio/driver/enable_input` должен быть `true` для работы аудиовхода. См. также описание этого параметра для предостережений, связанных с разрешениями и настройками конфиденциальности операционной системы.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)
- [Recording with microphone](../manual/tutorials/audio/recording_with_microphone.html)
- [Audio Mic Record Demo](https://github.com/godotengine/godot-demo-projects/tree/master/audio/mic_record)

## Реализация в исходниках

- [servers/audio/audio_stream.cpp](../source/servers/e6f0ac593f0bd3.html)
