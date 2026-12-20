# MediaIOCore

[Все модули](README.md)

## `` MediaCapture:CaptureActiveSceneViewport ``

Остановить текущую запись, если она выполняется.
Затем найти и записать каждый кадр из активного SceneViewport.
Может найти SceneViewport, только когда вы играете в автономном режиме или в «New Editor Window PIE».
При уничтожении активного окна SceneViewport запись останавливается.
SceneViewport должен иметь такой же размер и формат пикселей, что и в запрошенном выводе мультимедиа.
@true, если запись успешно запущена

`` /Script/MediaIOCore.MediaCapture:CaptureActiveSceneViewport ``

## `` MediaCapture:CaptureMediaTexture ``

Остановить фактический захват, если имеется хотя бы один.
Затем записать каждый кадр для MediaTexture.
SceneViewport должен иметь такой же размер и формат пикселей, что и в запрошенном выводе мультимедиа.
@return True, если запись успешно запущена

`` /Script/MediaIOCore.MediaCapture:CaptureMediaTexture ``

## `` MediaCapture:CaptureTextureRenderTarget2D ``

Остановить фактический захват, если имеется хотя бы один.
Затем захватить каждый кадр для TextureRenderTarget2D.
TextureRenderTarget2D должен иметь такой же размер и формат пикселей, что и в запрошенном выводе мультимедиа.
@return "true", если запись успешно запущена

`` /Script/MediaIOCore.MediaCapture:CaptureTextureRenderTarget2D ``

## `` MediaCapture:GetDesiredPixelFormat ``

Получить необходимый формат пикселей текущего захвата.

`` /Script/MediaIOCore.MediaCapture:GetDesiredPixelFormat ``

## `` MediaCapture:GetDesiredSize ``

Получить необходимый размер текущего захвата.

`` /Script/MediaIOCore.MediaCapture:GetDesiredSize ``

## `` MediaCapture:GetState ``

Получить текущее состояние захвата.

`` /Script/MediaIOCore.MediaCapture:GetState ``

## `` MediaCapture:SetMediaOutput ``

Задать выход медиа. Может быть задан только при остановленной записи.

`` /Script/MediaIOCore.MediaCapture:SetMediaOutput ``

## `` MediaCapture:StopCapture ``

Остановить предыдущий запрос захвата.
@param bAllowPendingFrameToBeProcess Продолжить копирование ожидающих кадров в асинхронном режиме или немедленно остановить операцию, не копируя ожидающие кадры.

`` /Script/MediaIOCore.MediaCapture:StopCapture ``

## `` MediaCapture:UpdateTextureRenderTarget2D ``

Обновить текущий захват с каждым кадром для TextureRenderTarget2D.
TextureRenderTarget2D должен иметь такой же размер и формат пикселей, что и в запрошенном выводе мультимедиа.
@return Возвращает значение "true", если запись успешно обновлена. Если возвращается значение "false", запись была остановлена.

`` /Script/MediaIOCore.MediaCapture:UpdateTextureRenderTarget2D ``

## `` MediaOutput:CreateMediaCapture ``

Создаёт конкретную реализацию MediaCapture для MediaOutput.

`` /Script/MediaIOCore.MediaOutput:CreateMediaCapture ``

## `` MediaOutput:Validate ``

Проверить настройки вывода медиа (необходимо реализовать в дочерних классах).

@return true, если проверка прошла успешно, иначе false.

`` /Script/MediaIOCore.MediaOutput:Validate ``

