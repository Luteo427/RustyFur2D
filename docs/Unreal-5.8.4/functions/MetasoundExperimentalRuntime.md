# MetasoundExperimentalRuntime

[Все модули](README.md)

## `` MetasoundCatCastingOptionsHelper:GetCastingOptions_AudioMixerOnly ``

Только стандартные форматы AudioMixer: моно 1.0, стерео 2.0, квадро 4.0, 5.1, 7.1.
Для раскрывающегося меню пользовательского формата источника MetaSound — должно соответствовать форматам, которые AudioMixer может чередовать.

`` /Script/MetasoundExperimentalRuntime.MetasoundCatCastingOptionsHelper:GetCastingOptions_AudioMixerOnly ``

## `` MetasoundCatCastingOptionsHelper:GetCastingOptions_DiscreteOnly ``

Только дискретные форматы (совместимые с микшером). Исключает звуковое поле, амбиофонию, композит.

`` /Script/MetasoundExperimentalRuntime.MetasoundCatCastingOptionsHelper:GetCastingOptions_DiscreteOnly ``

