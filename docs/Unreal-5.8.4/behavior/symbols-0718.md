# Записи 717001–718000

[По модулям](README.md) · [Предыдущий том](symbols-0717.md) · [Следующий том](symbols-0719.md)

<a id="sym-717001"></a>

## cv::structured_light::GrayCodePattern::getNumberOfPatternImages

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/graycodepattern.hpp, строка 98 · prototype

```
CV_WRAP size_t cv::structured_light::GrayCodePattern::getNumberOfPatternImages() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717002"></a>

## cv::structured_light::GrayCodePattern::setWhiteThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/graycodepattern.hpp, строка 108 · prototype

```
CV_WRAP void cv::structured_light::GrayCodePattern::setWhiteThreshold(size_t value)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717003"></a>

## cv::structured_light::GrayCodePattern::setBlackThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/graycodepattern.hpp, строка 118 · prototype

```
CV_WRAP void cv::structured_light::GrayCodePattern::setBlackThreshold(size_t value)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717004"></a>

## cv::structured_light::GrayCodePattern::getImagesForShadowMasks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/graycodepattern.hpp, строка 130 · prototype

```
CV_WRAP void cv::structured_light::GrayCodePattern::getImagesForShadowMasks(InputOutputArray blackImage,InputOutputArray whiteImage) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717005"></a>

## cv::structured_light::GrayCodePattern::getProjPixel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/graycodepattern.hpp, строка 143 · prototype

```
CV_WRAP bool cv::structured_light::GrayCodePattern::getProjPixel(InputArrayOfArrays patternImages,int x,int y,CV_OUT Point & projPix) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717006"></a>

## cv::structured_light::SinusoidalPattern::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/sinusoidalpattern.hpp, строка 84 · prototype

```
CV_WRAP cv::structured_light::SinusoidalPattern::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-717007"></a>

## cv::structured_light::SinusoidalPattern::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/sinusoidalpattern.hpp, строка 100 · prototype

```
CV_WRAP Ptr<SinusoidalPattern> cv::structured_light::SinusoidalPattern::create(Ptr<SinusoidalPattern::Params> parameters=makePtr<SinusoidalPattern::Params> ())
```

Комментарий исходника

```
@brief Constructor.
@param parameters SinusoidalPattern parameters SinusoidalPattern::Params: width, height of the projector and patterns parameters.
```

<a id="sym-717008"></a>

## cv::structured_light::SinusoidalPattern::computePhaseMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/sinusoidalpattern.hpp, строка 110 · prototype

```
CV_WRAP void cv::structured_light::SinusoidalPattern::computePhaseMap(InputArrayOfArrays patternImages,OutputArray wrappedPhaseMap,OutputArray shadowMask=noArray (),InputArray fundamental=noArray ())
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717009"></a>

## cv::structured_light::SinusoidalPattern::unwrapPhaseMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/sinusoidalpattern.hpp, строка 122 · prototype

```
CV_WRAP void cv::structured_light::SinusoidalPattern::unwrapPhaseMap(InputArray wrappedPhaseMap,OutputArray unwrappedPhaseMap,cv::Size camSize,InputArray shadowMask=noArray ())
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717010"></a>

## cv::structured_light::SinusoidalPattern::findProCamMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/sinusoidalpattern.hpp, строка 133 · prototype

```
CV_WRAP void cv::structured_light::SinusoidalPattern::findProCamMatches(InputArray projUnwrappedPhaseMap,InputArray camUnwrappedPhaseMap,OutputArrayOfArrays matches)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717011"></a>

## cv::structured_light::SinusoidalPattern::computeDataModulationTerm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/sinusoidalpattern.hpp, строка 143 · prototype

```
CV_WRAP void cv::structured_light::SinusoidalPattern::computeDataModulationTerm(InputArrayOfArrays patternImages,OutputArray dataModulationTerm,InputArray shadowMask)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717012"></a>

## cv::structured_light::StructuredLightPattern::generate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/structured_light.hpp, строка 69 · prototype

```
CV_WRAP bool cv::structured_light::StructuredLightPattern::generate(OutputArrayOfArrays patternImages)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717013"></a>

## cv::structured_light::StructuredLightPattern::decode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/structured_light/structured_light.hpp, строка 81 · prototype

```
CV_WRAP bool cv::structured_light::StructuredLightPattern::decode(const std::vector<std::vector<Mat>> & patternImages,OutputArray disparityMap,InputArrayOfArrays blackImages=noArray (),InputArrayOfArrays whiteImages=noArray (),int flags=DECODE_3D_UNDERWORLD) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717014"></a>

## cv::superres::FrameSource::~FrameSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 69 · prototype

```
cv::superres::FrameSource::~FrameSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-717015"></a>

## cv::superres::FrameSource::nextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 71 · prototype

```
void cv::superres::FrameSource::nextFrame(OutputArray frame)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717016"></a>

## cv::superres::FrameSource::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 72 · prototype

```
void cv::superres::FrameSource::reset()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717017"></a>

## cv::superres::createFrameSource_Empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 75 · prototype

```
CV_EXPORTS Ptr<FrameSource> cv::superres::createFrameSource_Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-717018"></a>

## cv::superres::createFrameSource_Video

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 77 · prototype

```
CV_EXPORTS Ptr<FrameSource> cv::superres::createFrameSource_Video(const String & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-717019"></a>

## cv::superres::createFrameSource_Video_CUDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 78 · prototype

```
CV_EXPORTS Ptr<FrameSource> cv::superres::createFrameSource_Video_CUDA(const String & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-717020"></a>

## cv::superres::createFrameSource_Camera

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 80 · prototype

```
CV_EXPORTS Ptr<FrameSource> cv::superres::createFrameSource_Camera(int deviceId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717021"></a>

## cv::superres::SuperResolution::setInput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 94 · prototype

```
void cv::superres::SuperResolution::setInput(const Ptr<FrameSource> & frameSource)
```

Комментарий исходника

```
@brief Set input frame source for Super Resolution algorithm.

@param frameSource Input frame source
```

<a id="sym-717022"></a>

## cv::superres::SuperResolution::nextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 100 · prototype

```
void cv::superres::SuperResolution::nextFrame(OutputArray frame)
```

Комментарий исходника

```
@brief Process next frame from input and return output result.

@param frame Output result
```

<a id="sym-717023"></a>

## cv::superres::SuperResolution::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 101 · prototype

```
void cv::superres::SuperResolution::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-717024"></a>

## cv::superres::SuperResolution::collectGarbage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 105 · prototype

```
void cv::superres::SuperResolution::collectGarbage()
```

Комментарий исходника

```
@brief Clear all inner buffers.
```

<a id="sym-717025"></a>

## cv::superres::SuperResolution::getScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 109 · prototype

```
int cv::superres::SuperResolution::getScale() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717026"></a>

## cv::superres::SuperResolution::setScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 111 · prototype

```
void cv::superres::SuperResolution::setScale(int val)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717027"></a>

## cv::superres::SuperResolution::getIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 115 · prototype

```
int cv::superres::SuperResolution::getIterations() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717028"></a>

## cv::superres::SuperResolution::setIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 117 · prototype

```
void cv::superres::SuperResolution::setIterations(int val)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717029"></a>

## cv::superres::SuperResolution::getTau

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 121 · prototype

```
double cv::superres::SuperResolution::getTau() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717030"></a>

## cv::superres::SuperResolution::setTau

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 123 · prototype

```
void cv::superres::SuperResolution::setTau(double val)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717031"></a>

## cv::superres::SuperResolution::getLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 127 · prototype

```
double cv::superres::SuperResolution::getLambda() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717032"></a>

## cv::superres::SuperResolution::setLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 129 · prototype

```
void cv::superres::SuperResolution::setLambda(double val)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717033"></a>

## cv::superres::SuperResolution::getAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 133 · prototype

```
double cv::superres::SuperResolution::getAlpha() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717034"></a>

## cv::superres::SuperResolution::setAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 135 · prototype

```
void cv::superres::SuperResolution::setAlpha(double val)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717035"></a>

## cv::superres::SuperResolution::getKernelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 139 · prototype

```
int cv::superres::SuperResolution::getKernelSize() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717036"></a>

## cv::superres::SuperResolution::setKernelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 141 · prototype

```
void cv::superres::SuperResolution::setKernelSize(int val)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717037"></a>

## cv::superres::SuperResolution::getBlurKernelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 145 · prototype

```
int cv::superres::SuperResolution::getBlurKernelSize() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717038"></a>

## cv::superres::SuperResolution::setBlurKernelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 147 · prototype

```
void cv::superres::SuperResolution::setBlurKernelSize(int val)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717039"></a>

## cv::superres::SuperResolution::getBlurSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 151 · prototype

```
double cv::superres::SuperResolution::getBlurSigma() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717040"></a>

## cv::superres::SuperResolution::setBlurSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 153 · prototype

```
void cv::superres::SuperResolution::setBlurSigma(double val)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717041"></a>

## cv::superres::SuperResolution::getTemporalAreaRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 157 · prototype

```
int cv::superres::SuperResolution::getTemporalAreaRadius() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717042"></a>

## cv::superres::SuperResolution::setTemporalAreaRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 159 · prototype

```
void cv::superres::SuperResolution::setTemporalAreaRadius(int val)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717043"></a>

## cv::superres::SuperResolution::getOpticalFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 163 · prototype

```
Ptr<cv::superres::DenseOpticalFlowExt> cv::superres::SuperResolution::getOpticalFlow() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717044"></a>

## cv::superres::SuperResolution::setOpticalFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 165 · prototype

```
void cv::superres::SuperResolution::setOpticalFlow(const Ptr<cv::superres::DenseOpticalFlowExt> & val)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717045"></a>

## cv::superres::SuperResolution::SuperResolution

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 168 · prototype

```
cv::superres::SuperResolution::SuperResolution()
```

Реализация для этой записи пока не установлена.

<a id="sym-717046"></a>

## cv::superres::SuperResolution::initImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 170 · prototype

```
void cv::superres::SuperResolution::initImpl(Ptr<FrameSource> & frameSource)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717047"></a>

## cv::superres::SuperResolution::processImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 171 · prototype

```
void cv::superres::SuperResolution::processImpl(Ptr<FrameSource> & frameSource,OutputArray output)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717048"></a>

## cv::superres::createSuperResolution_BTVL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 199 · prototype

```
CV_EXPORTS Ptr<SuperResolution> cv::superres::createSuperResolution_BTVL1()
```

Комментарий исходника

```
@brief Create Bilateral TV-L1 Super Resolution.

This class implements Super Resolution algorithm described in the papers @cite Farsiu03 and
@cite Mitzel09 .

Here are important members of the class that control the algorithm, which you can set after
constructing the class instance:

-   **int scale** Scale factor.
-   **int iterations** Iteration count.
-   **double tau** Asymptotic value of steepest descent method.
-   **double lambda** Weight parameter to balance data term and smoothness term.
-   **double alpha** Parameter of spacial distribution in Bilateral-TV.
-   **int btvKernelSize** Kernel size of Bilateral-TV filter.
-   **int blurKernelSize** Gaussian blur kernel size.
-   **double blurSigma** Gaussian blur sigma.
-   **int temporalAreaRadius** Radius of the temporal search area.
-   **Ptr\<DenseOpticalFlowExt\> opticalFlow** Dense optical flow algorithm.
```

<a id="sym-717049"></a>

## cv::superres::createSuperResolution_BTVL1_CUDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres.hpp, строка 200 · prototype

```
CV_EXPORTS Ptr<SuperResolution> cv::superres::createSuperResolution_BTVL1_CUDA()
```

Реализация для этой записи пока не установлена.

<a id="sym-717050"></a>

## cv::superres::DenseOpticalFlowExt::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 59 · prototype

```
void cv::superres::DenseOpticalFlowExt::calc(InputArray frame0,InputArray frame1,OutputArray flow1,OutputArray flow2=noArray ())
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717051"></a>

## cv::superres::DenseOpticalFlowExt::collectGarbage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 60 · prototype

```
void cv::superres::DenseOpticalFlowExt::collectGarbage()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717052"></a>

## cv::superres::FarnebackOpticalFlow::getPyrScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 68 · prototype

```
double cv::superres::FarnebackOpticalFlow::getPyrScale() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717053"></a>

## cv::superres::FarnebackOpticalFlow::setPyrScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 70 · prototype

```
void cv::superres::FarnebackOpticalFlow::setPyrScale(double val)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717054"></a>

## cv::superres::FarnebackOpticalFlow::getLevelsNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 72 · prototype

```
int cv::superres::FarnebackOpticalFlow::getLevelsNumber() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717055"></a>

## cv::superres::FarnebackOpticalFlow::setLevelsNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 74 · prototype

```
void cv::superres::FarnebackOpticalFlow::setLevelsNumber(int val)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717056"></a>

## cv::superres::FarnebackOpticalFlow::getWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 76 · prototype

```
int cv::superres::FarnebackOpticalFlow::getWindowSize() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717057"></a>

## cv::superres::FarnebackOpticalFlow::setWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 78 · prototype

```
void cv::superres::FarnebackOpticalFlow::setWindowSize(int val)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717058"></a>

## cv::superres::FarnebackOpticalFlow::getIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 80 · prototype

```
int cv::superres::FarnebackOpticalFlow::getIterations() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717059"></a>

## cv::superres::FarnebackOpticalFlow::setIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 82 · prototype

```
void cv::superres::FarnebackOpticalFlow::setIterations(int val)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717060"></a>

## cv::superres::FarnebackOpticalFlow::getPolyN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 84 · prototype

```
int cv::superres::FarnebackOpticalFlow::getPolyN() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717061"></a>

## cv::superres::FarnebackOpticalFlow::setPolyN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 86 · prototype

```
void cv::superres::FarnebackOpticalFlow::setPolyN(int val)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717062"></a>

## cv::superres::FarnebackOpticalFlow::getPolySigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 88 · prototype

```
double cv::superres::FarnebackOpticalFlow::getPolySigma() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717063"></a>

## cv::superres::FarnebackOpticalFlow::setPolySigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 90 · prototype

```
void cv::superres::FarnebackOpticalFlow::setPolySigma(double val)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717064"></a>

## cv::superres::FarnebackOpticalFlow::getFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 92 · prototype

```
int cv::superres::FarnebackOpticalFlow::getFlags() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717065"></a>

## cv::superres::FarnebackOpticalFlow::setFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 94 · prototype

```
void cv::superres::FarnebackOpticalFlow::setFlags(int val)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717066"></a>

## cv::superres::createOptFlow_Farneback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 96 · prototype

```
CV_EXPORTS Ptr<FarnebackOpticalFlow> cv::superres::createOptFlow_Farneback()
```

Реализация для этой записи пока не установлена.

<a id="sym-717067"></a>

## cv::superres::createOptFlow_Farneback_CUDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 97 · prototype

```
CV_EXPORTS Ptr<FarnebackOpticalFlow> cv::superres::createOptFlow_Farneback_CUDA()
```

Реализация для этой записи пока не установлена.

<a id="sym-717068"></a>

## cv::superres::DualTVL1OpticalFlow::getTau

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 107 · prototype

```
double cv::superres::DualTVL1OpticalFlow::getTau() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717069"></a>

## cv::superres::DualTVL1OpticalFlow::setTau

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 109 · prototype

```
void cv::superres::DualTVL1OpticalFlow::setTau(double val)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717070"></a>

## cv::superres::DualTVL1OpticalFlow::getLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 111 · prototype

```
double cv::superres::DualTVL1OpticalFlow::getLambda() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717071"></a>

## cv::superres::DualTVL1OpticalFlow::setLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 113 · prototype

```
void cv::superres::DualTVL1OpticalFlow::setLambda(double val)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717072"></a>

## cv::superres::DualTVL1OpticalFlow::getTheta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 115 · prototype

```
double cv::superres::DualTVL1OpticalFlow::getTheta() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717073"></a>

## cv::superres::DualTVL1OpticalFlow::setTheta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 117 · prototype

```
void cv::superres::DualTVL1OpticalFlow::setTheta(double val)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717074"></a>

## cv::superres::DualTVL1OpticalFlow::getScalesNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 119 · prototype

```
int cv::superres::DualTVL1OpticalFlow::getScalesNumber() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717075"></a>

## cv::superres::DualTVL1OpticalFlow::setScalesNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 121 · prototype

```
void cv::superres::DualTVL1OpticalFlow::setScalesNumber(int val)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717076"></a>

## cv::superres::DualTVL1OpticalFlow::getWarpingsNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 123 · prototype

```
int cv::superres::DualTVL1OpticalFlow::getWarpingsNumber() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717077"></a>

## cv::superres::DualTVL1OpticalFlow::setWarpingsNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 125 · prototype

```
void cv::superres::DualTVL1OpticalFlow::setWarpingsNumber(int val)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717078"></a>

## cv::superres::DualTVL1OpticalFlow::getEpsilon

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 127 · prototype

```
double cv::superres::DualTVL1OpticalFlow::getEpsilon() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717079"></a>

## cv::superres::DualTVL1OpticalFlow::setEpsilon

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 129 · prototype

```
void cv::superres::DualTVL1OpticalFlow::setEpsilon(double val)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717080"></a>

## cv::superres::DualTVL1OpticalFlow::getIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 131 · prototype

```
int cv::superres::DualTVL1OpticalFlow::getIterations() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717081"></a>

## cv::superres::DualTVL1OpticalFlow::setIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 133 · prototype

```
void cv::superres::DualTVL1OpticalFlow::setIterations(int val)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717082"></a>

## cv::superres::DualTVL1OpticalFlow::getUseInitialFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 135 · prototype

```
bool cv::superres::DualTVL1OpticalFlow::getUseInitialFlow() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717083"></a>

## cv::superres::DualTVL1OpticalFlow::setUseInitialFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 137 · prototype

```
void cv::superres::DualTVL1OpticalFlow::setUseInitialFlow(bool val)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717084"></a>

## cv::superres::createOptFlow_DualTVL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 139 · prototype

```
CV_EXPORTS Ptr<DualTVL1OpticalFlow> cv::superres::createOptFlow_DualTVL1()
```

Реализация для этой записи пока не установлена.

<a id="sym-717085"></a>

## cv::superres::createOptFlow_DualTVL1_CUDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 140 · prototype

```
CV_EXPORTS Ptr<DualTVL1OpticalFlow> cv::superres::createOptFlow_DualTVL1_CUDA()
```

Реализация для этой записи пока не установлена.

<a id="sym-717086"></a>

## cv::superres::BroxOpticalFlow::getAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 148 · prototype

```
double cv::superres::BroxOpticalFlow::getAlpha() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717087"></a>

## cv::superres::BroxOpticalFlow::setAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 150 · prototype

```
void cv::superres::BroxOpticalFlow::setAlpha(double val)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717088"></a>

## cv::superres::BroxOpticalFlow::getGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 153 · prototype

```
double cv::superres::BroxOpticalFlow::getGamma() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717089"></a>

## cv::superres::BroxOpticalFlow::setGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 155 · prototype

```
void cv::superres::BroxOpticalFlow::setGamma(double val)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717090"></a>

## cv::superres::BroxOpticalFlow::getScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 158 · prototype

```
double cv::superres::BroxOpticalFlow::getScaleFactor() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717091"></a>

## cv::superres::BroxOpticalFlow::setScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 160 · prototype

```
void cv::superres::BroxOpticalFlow::setScaleFactor(double val)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717092"></a>

## cv::superres::BroxOpticalFlow::getInnerIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 163 · prototype

```
int cv::superres::BroxOpticalFlow::getInnerIterations() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717093"></a>

## cv::superres::BroxOpticalFlow::setInnerIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 165 · prototype

```
void cv::superres::BroxOpticalFlow::setInnerIterations(int val)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717094"></a>

## cv::superres::BroxOpticalFlow::getOuterIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 168 · prototype

```
int cv::superres::BroxOpticalFlow::getOuterIterations() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717095"></a>

## cv::superres::BroxOpticalFlow::setOuterIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 170 · prototype

```
void cv::superres::BroxOpticalFlow::setOuterIterations(int val)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717096"></a>

## cv::superres::BroxOpticalFlow::getSolverIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 173 · prototype

```
int cv::superres::BroxOpticalFlow::getSolverIterations() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717097"></a>

## cv::superres::BroxOpticalFlow::setSolverIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 175 · prototype

```
void cv::superres::BroxOpticalFlow::setSolverIterations(int val)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717098"></a>

## cv::superres::createOptFlow_Brox_CUDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 177 · prototype

```
CV_EXPORTS Ptr<BroxOpticalFlow> cv::superres::createOptFlow_Brox_CUDA()
```

Реализация для этой записи пока не установлена.

<a id="sym-717099"></a>

## cv::superres::PyrLKOpticalFlow::getWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 184 · prototype

```
int cv::superres::PyrLKOpticalFlow::getWindowSize() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717100"></a>

## cv::superres::PyrLKOpticalFlow::setWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 186 · prototype

```
void cv::superres::PyrLKOpticalFlow::setWindowSize(int val)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717101"></a>

## cv::superres::PyrLKOpticalFlow::getMaxLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 188 · prototype

```
int cv::superres::PyrLKOpticalFlow::getMaxLevel() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717102"></a>

## cv::superres::PyrLKOpticalFlow::setMaxLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 190 · prototype

```
void cv::superres::PyrLKOpticalFlow::setMaxLevel(int val)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717103"></a>

## cv::superres::PyrLKOpticalFlow::getIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 192 · prototype

```
int cv::superres::PyrLKOpticalFlow::getIterations() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717104"></a>

## cv::superres::PyrLKOpticalFlow::setIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 194 · prototype

```
void cv::superres::PyrLKOpticalFlow::setIterations(int val)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717105"></a>

## cv::superres::createOptFlow_PyrLK_CUDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/superres/optical_flow.hpp, строка 196 · prototype

```
CV_EXPORTS Ptr<PyrLKOpticalFlow> cv::superres::createOptFlow_PyrLK_CUDA()
```

Реализация для этой записи пока не установлена.

<a id="sym-717106"></a>

## cv::text::ERStat::ERStat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 70 · prototype

```
cv::text::ERStat::ERStat(int level=256,int pixel=0,int x=0,int y=0)
```

Комментарий исходника

```
! Constructor
```

<a id="sym-717107"></a>

## cv::text::ERStat::~ERStat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 72 · function

```
cv::text::ERStat::~ERStat()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-717108"></a>

## cv::text::ERFilter::Callback::~Callback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 130 · function

```
cv::text::ERFilter::Callback::~Callback()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-717109"></a>

## cv::text::ERFilter::Callback::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 135 · prototype

```
double cv::text::ERFilter::Callback::eval(const ERStat & stat)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717110"></a>

## cv::text::ERFilter::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 151 · prototype

```
void cv::text::ERFilter::run(InputArray image,std::vector<ERStat> & regions)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717111"></a>

## cv::text::ERFilter::setCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 155 · prototype

```
void cv::text::ERFilter::setCallback(const Ptr<ERFilter::Callback> & cb)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717112"></a>

## cv::text::ERFilter::setThresholdDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 156 · prototype

```
void cv::text::ERFilter::setThresholdDelta(int thresholdDelta)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717113"></a>

## cv::text::ERFilter::setMinArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 157 · prototype

```
void cv::text::ERFilter::setMinArea(float minArea)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717114"></a>

## cv::text::ERFilter::setMaxArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 158 · prototype

```
void cv::text::ERFilter::setMaxArea(float maxArea)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717115"></a>

## cv::text::ERFilter::setMinProbability

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 159 · prototype

```
void cv::text::ERFilter::setMinProbability(float minProbability)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717116"></a>

## cv::text::ERFilter::setMinProbabilityDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 160 · prototype

```
void cv::text::ERFilter::setMinProbabilityDiff(float minProbabilityDiff)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717117"></a>

## cv::text::ERFilter::setNonMaxSuppression

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 161 · prototype

```
void cv::text::ERFilter::setNonMaxSuppression(bool nonMaxSuppression)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717118"></a>

## cv::text::ERFilter::getNumRejected

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 162 · prototype

```
int cv::text::ERFilter::getNumRejected() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717119"></a>

## cv::text::createERFilterNM1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 187 · prototype

```
CV_EXPORTS_W Ptr<ERFilter> cv::text::createERFilterNM1(const Ptr<ERFilter::Callback> & cb,int thresholdDelta=1,float minArea=(float)0.00025,float maxArea=(float)0.13,float minProbability=(float)0.4,bool nonMaxSuppression=true,float minProbabilityDiff=(float)0.1)
```

Комментарий исходника

```
@brief Create an Extremal Region Filter for the 1st stage classifier of N&M algorithm @cite Neumann12.

@param  cb :   Callback with the classifier. Default classifier can be implicitly load with function
loadClassifierNM1, e.g. from file in samples/cpp/trained_classifierNM1.xml
@param  thresholdDelta :   Threshold step in subsequent thresholds when extracting the component tree
@param  minArea :   The minimum area (% of image size) allowed for retreived ER's
@param  maxArea :   The maximum area (% of image size) allowed for retreived ER's
@param  minProbability :   The minimum probability P(er|character) allowed for retreived ER's
@param  nonMaxSuppression :   Whenever non-maximum suppression is done over the branch probabilities
@param  minProbabilityDiff :   The minimum probability difference between local maxima and local minima ERs

The component tree of the image is extracted by a threshold increased step by step from 0 to 255,
incrementally computable descriptors (aspect_ratio, compactness, number of holes, and number of
horizontal crossings) are computed for each ER and used as features for a classifier which estimates
the class-conditional probability P(er|character). The value of P(er|character) is tracked using the
inclusion relation of ER across all thresholds and only the ERs which correspond to local maximum of
the probability P(er|character) are selected (if the local maximum of the probability is above a
global limit pmin and the difference between local maximum and local minimum is greater than
minProbabilityDiff).
```

<a id="sym-717120"></a>

## cv::text::createERFilterNM2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 204 · prototype

```
CV_EXPORTS_W Ptr<ERFilter> cv::text::createERFilterNM2(const Ptr<ERFilter::Callback> & cb,float minProbability=(float)0.3)
```

Комментарий исходника

```
@brief Create an Extremal Region Filter for the 2nd stage classifier of N&M algorithm @cite Neumann12.

@param  cb :   Callback with the classifier. Default classifier can be implicitly load with function
loadClassifierNM2, e.g. from file in samples/cpp/trained_classifierNM2.xml
@param  minProbability :   The minimum probability P(er|character) allowed for retreived ER's

In the second stage, the ERs that passed the first stage are classified into character and
non-character classes using more informative but also more computationally expensive features. The
classifier uses all the features calculated in the first stage and the following additional
features: hole area ratio, convex hull ratio, and number of outer inflexion points.
```

<a id="sym-717121"></a>

## cv::text::createERFilterNM1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 212 · prototype

```
CV_EXPORTS_W Ptr<ERFilter> cv::text::createERFilterNM1(const String & filename,int thresholdDelta=1,float minArea=(float)0.00025,float maxArea=(float)0.13,float minProbability=(float)0.4,bool nonMaxSuppression=true,float minProbabilityDiff=(float)0.1)
```

Комментарий исходника

```
@brief Reads an Extremal Region Filter for the 1st stage classifier of N&M algorithm
from the provided path e.g. /path/to/cpp/trained_classifierNM1.xml

@overload
```

<a id="sym-717122"></a>

## cv::text::createERFilterNM2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 223 · prototype

```
CV_EXPORTS_W Ptr<ERFilter> cv::text::createERFilterNM2(const String & filename,float minProbability=(float)0.3)
```

Комментарий исходника

```
@brief Reads an Extremal Region Filter for the 2nd stage classifier of N&M algorithm
from the provided path e.g. /path/to/cpp/trained_classifierNM2.xml

@overload
```

<a id="sym-717123"></a>

## cv::text::loadClassifierNM1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 232 · prototype

```
CV_EXPORTS_W Ptr<ERFilter::Callback> cv::text::loadClassifierNM1(const String & filename)
```

Комментарий исходника

```
@brief Allow to implicitly load the default classifier when creating an ERFilter object.

@param filename The XML or YAML file with the classifier model (e.g. trained_classifierNM1.xml)

returns a pointer to ERFilter::Callback.
```

<a id="sym-717124"></a>

## cv::text::loadClassifierNM2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 240 · prototype

```
CV_EXPORTS_W Ptr<ERFilter::Callback> cv::text::loadClassifierNM2(const String & filename)
```

Комментарий исходника

```
@brief Allow to implicitly load the default classifier when creating an ERFilter object.

@param filename The XML or YAML file with the classifier model (e.g. trained_classifierNM2.xml)

returns a pointer to ERFilter::Callback.
```

<a id="sym-717125"></a>

## cv::text::computeNMChannels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 262 · prototype

```
CV_EXPORTS_W void cv::text::computeNMChannels(InputArray _src,CV_OUT OutputArrayOfArrays _channels,int _mode=ERFILTER_NM_RGBLGrad)
```

Комментарий исходника

```
@brief Compute the different channels to be processed independently in the N&M algorithm @cite Neumann12.

@param _src Source image. Must be RGB CV_8UC3.

@param _channels Output vector\<Mat\> where computed channels are stored.

@param _mode Mode of operation. Currently the only available options are:
*ERFILTER_NM_RGBLGrad** (used by default) and **ERFILTER_NM_IHSGrad**.

In N&M algorithm, the combination of intensity (I), hue (H), saturation (S), and gradient magnitude
channels (Grad) are used in order to obtain high localization recall. This implementation also
provides an alternative combination of red (R), green (G), blue (B), lightness (L), and gradient
magnitude (Grad).
```

<a id="sym-717126"></a>

## cv::text::erGrouping

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 316 · prototype

```
CV_EXPORTS void cv::text::erGrouping(InputArray img,InputArrayOfArrays channels,std::vector<std::vector<ERStat>> & regions,std::vector<std::vector<Vec2i>> & groups,std::vector<Rect> & groups_rects,int method=ERGROUPING_ORIENTATION_HORIZ,const std::string & filename=std::string (),float minProbablity=0.5)
```

Комментарий исходника

```
@brief Find groups of Extremal Regions that are organized as text blocks.

@param img Original RGB or Greyscale image from wich the regions were extracted.

@param channels Vector of single channel images CV_8UC1 from wich the regions were extracted.

@param regions Vector of ER's retrieved from the ERFilter algorithm from each channel.

@param groups The output of the algorithm is stored in this parameter as set of lists of indexes to
provided regions.

@param groups_rects The output of the algorithm are stored in this parameter as list of rectangles.

@param method Grouping method (see text::erGrouping_Modes). Can be one of ERGROUPING_ORIENTATION_HORIZ,
ERGROUPING_ORIENTATION_ANY.

@param filename The XML or YAML file with the classifier model (e.g.
samples/trained_classifier_erGrouping.xml). Only to use when grouping method is
ERGROUPING_ORIENTATION_ANY.

@param minProbablity The minimum probability for accepting a group. Only to use when grouping
method is ERGROUPING_ORIENTATION_ANY.
```

<a id="sym-717127"></a>

## cv::text::erGrouping

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 324 · prototype

```
CV_EXPORTS_W void cv::text::erGrouping(InputArray image,InputArray channel,std::vector<std::vector<Point>> regions,CV_OUT std::vector<Rect> & groups_rects,int method=ERGROUPING_ORIENTATION_HORIZ,const String & filename=String (),float minProbablity=(float)0.5)
```

Реализация для этой записи пока не установлена.

<a id="sym-717128"></a>

## cv::text::MSERsToERStats

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 347 · prototype

```
CV_EXPORTS void cv::text::MSERsToERStats(InputArray image,std::vector<std::vector<Point>> & contours,std::vector<std::vector<ERStat>> & regions)
```

Комментарий исходника

```
@brief Converts MSER contours (vector\<Point\>) to ERStat regions.

@param image Source image CV_8UC1 from which the MSERs where extracted.

@param contours Input vector with all the contours (vector\<Point\>).

@param regions Output where the ERStat regions are stored.

It takes as input the contours provided by the OpenCV MSER feature detector and returns as output
two vectors of ERStats. This is because MSER() output contains both MSER+ and MSER- regions in a
single vector\<Point\>, the function separates them in two different vectors (this is as if the
ERStats where extracted from two different channels).

An example of MSERsToERStats in use can be found in the text detection webcam_demo:
<https://github.com/opencv/opencv_contrib/blob/master/modules/text/samples/webcam_demo.cpp>
```

<a id="sym-717129"></a>

## cv::text::detectRegions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 351 · prototype

```
CV_EXPORTS_W void cv::text::detectRegions(InputArray image,const Ptr<ERFilter> & er_filter1,const Ptr<ERFilter> & er_filter2,CV_OUT std::vector<std::vector<Point>> & regions)
```

Комментарий исходника

```
Utility funtion for scripting
```

<a id="sym-717130"></a>

## cv::text::detectRegions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/erfilter.hpp, строка 366 · prototype

```
CV_EXPORTS_W void cv::text::detectRegions(InputArray image,const Ptr<ERFilter> & er_filter1,const Ptr<ERFilter> & er_filter2,CV_OUT std::vector<Rect> & groups_rects,int method=ERGROUPING_ORIENTATION_HORIZ,const String & filename=String (),float minProbability=(float)0.5)
```

Комментарий исходника

```
@brief Extracts text regions from image.

@param image Source image where text blocks needs to be extracted from.  Should be CV_8UC3 (color).
@param er_filter1 Extremal Region Filter for the 1st stage classifier of N&M algorithm @cite Neumann12
@param er_filter2 Extremal Region Filter for the 2nd stage classifier of N&M algorithm @cite Neumann12
@param groups_rects Output list of rectangle blocks with text
@param method Grouping method (see text::erGrouping_Modes). Can be one of ERGROUPING_ORIENTATION_HORIZ, ERGROUPING_ORIENTATION_ANY.
@param filename The XML or YAML file with the classifier model (e.g. samples/trained_classifier_erGrouping.xml). Only to use when grouping method is ERGROUPING_ORIENTATION_ANY.
@param minProbability The minimum probability for accepting a group. Only to use when grouping method is ERGROUPING_ORIENTATION_ANY.
```

<a id="sym-717131"></a>

## cv::text::BaseOCR::~BaseOCR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 95 · function

```
cv::text::BaseOCR::~BaseOCR()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-717132"></a>

## cv::text::BaseOCR::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 96 · prototype

```
void cv::text::BaseOCR::run(Mat & image,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=0)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717133"></a>

## cv::text::BaseOCR::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 99 · prototype

```
void cv::text::BaseOCR::run(Mat & image,Mat & mask,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=0)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717134"></a>

## cv::text::OCRTesseract::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 135 · prototype

```
void cv::text::OCRTesseract::run(Mat & image,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=0)
```

Комментарий исходника

```
@brief Recognize text using the tesseract-ocr API.

Takes image on input and returns recognized text in the output_text parameter. Optionally
provides also the Rects for individual text elements found (e.g. words), and the list of those
text elements with their confidence values.

@param image Input image CV_8UC1 or CV_8UC3
@param output_text Output text of the tesseract-ocr.
@param component_rects If provided the method will output a list of Rects for the individual
text elements found (e.g. words or text lines).
@param component_texts If provided the method will output a list of text strings for the
recognition of individual text elements found (e.g. words or text lines).
@param component_confidences If provided the method will output a list of confidence values
for the recognition of individual text elements found (e.g. words or text lines).
@param component_level OCR_LEVEL_WORD (by default), or OCR_LEVEL_TEXTLINE.
```

<a id="sym-717135"></a>

## cv::text::OCRTesseract::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 139 · prototype

```
void cv::text::OCRTesseract::run(Mat & image,Mat & mask,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717136"></a>

## cv::text::OCRTesseract::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 144 · prototype

```
CV_WRAP String cv::text::OCRTesseract::run(InputArray image,int min_confidence,int component_level=0)
```

Комментарий исходника

```
aliases for scripting
```

<a id="sym-717137"></a>

## cv::text::OCRTesseract::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 146 · prototype

```
CV_WRAP String cv::text::OCRTesseract::run(InputArray image,InputArray mask,int min_confidence,int component_level=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717138"></a>

## cv::text::OCRTesseract::setWhiteList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 148 · prototype

```
CV_WRAP void cv::text::OCRTesseract::setWhiteList(const String & char_whitelist)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717139"></a>

## cv::text::OCRTesseract::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 165 · prototype

```
CV_WRAP Ptr<OCRTesseract> cv::text::OCRTesseract::create(const char * datapath=NULL,const char * language=NULL,const char * char_whitelist=NULL,int oem=OEM_DEFAULT,int psmode=PSM_AUTO)
```

Комментарий исходника

```
@brief Creates an instance of the OCRTesseract class. Initializes Tesseract.

@param datapath the name of the parent directory of tessdata ended with "/", or NULL to use the
system's default directory.
@param language an ISO 639-3 code or NULL will default to "eng".
@param char_whitelist specifies the list of characters used for recognition. NULL defaults to
"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".
@param oem tesseract-ocr offers different OCR Engine Modes (OEM), by default
tesseract::OEM_DEFAULT is used. See the tesseract-ocr API documentation for other possible
values.
@param psmode tesseract-ocr offers different Page Segmentation Modes (PSM) tesseract::PSM_AUTO
(fully automatic layout analysis) is used. See the tesseract-ocr API documentation for other
possible values.
```

<a id="sym-717140"></a>

## cv::text::OCRHMMDecoder::ClassifierCallback::~ClassifierCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 207 · function

```
cv::text::OCRHMMDecoder::ClassifierCallback::~ClassifierCallback()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-717141"></a>

## cv::text::OCRHMMDecoder::ClassifierCallback::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 216 · prototype

```
void cv::text::OCRHMMDecoder::ClassifierCallback::eval(InputArray image,std::vector<int> & out_class,std::vector<double> & out_confidence)
```

Комментарий исходника

```
@brief The character classifier must return a (ranked list of) class(es) id('s)

@param image Input image CV_8UC1 or CV_8UC3 with a single letter.
@param out_class The classifier returns the character class categorical label, or list of
class labels, to which the input image corresponds.
@param out_confidence The classifier returns the probability of the input image
corresponding to each classes in out_class.
```

<a id="sym-717142"></a>

## cv::text::OCRHMMDecoder::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 241 · prototype

```
void cv::text::OCRHMMDecoder::run(Mat & image,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=0)
```

Комментарий исходника

```
@brief Recognize text using HMM.

Takes binary image on input and returns recognized text in the output_text parameter. Optionally
provides also the Rects for individual text elements found (e.g. words), and the list of those
text elements with their confidence values.

@param image Input binary image CV_8UC1 with a single text line (or word).

@param output_text Output text. Most likely character sequence found by the HMM decoder.

@param component_rects If provided the method will output a list of Rects for the individual
text elements found (e.g. words).

@param component_texts If provided the method will output a list of text strings for the
recognition of individual text elements found (e.g. words).

@param component_confidences If provided the method will output a list of confidence values
for the recognition of individual text elements found (e.g. words).

@param component_level Only OCR_LEVEL_WORD is supported.
```

<a id="sym-717143"></a>

## cv::text::OCRHMMDecoder::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 268 · prototype

```
void cv::text::OCRHMMDecoder::run(Mat & image,Mat & mask,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=0)
```

Комментарий исходника

```
@brief Recognize text using HMM.

Takes an image and a mask (where each connected component corresponds to a segmented character)
on input and returns recognized text in the output_text parameter. Optionally
provides also the Rects for individual text elements found (e.g. words), and the list of those
text elements with their confidence values.

@param image Input image CV_8UC1 or CV_8UC3 with a single text line (or word).
@param mask Input binary image CV_8UC1 same size as input image. Each connected component in mask corresponds to a segmented character in the input image.

@param output_text Output text. Most likely character sequence found by the HMM decoder.

@param component_rects If provided the method will output a list of Rects for the individual
text elements found (e.g. words).

@param component_texts If provided the method will output a list of text strings for the
recognition of individual text elements found (e.g. words).

@param component_confidences If provided the method will output a list of confidence values
for the recognition of individual text elements found (e.g. words).

@param component_level Only OCR_LEVEL_WORD is supported.
```

<a id="sym-717144"></a>

## cv::text::OCRHMMDecoder::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 273 · prototype

```
CV_WRAP String cv::text::OCRHMMDecoder::run(InputArray image,int min_confidence,int component_level=0)
```

Комментарий исходника

```
aliases for scripting
```

<a id="sym-717145"></a>

## cv::text::OCRHMMDecoder::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 275 · prototype

```
CV_WRAP String cv::text::OCRHMMDecoder::run(InputArray image,InputArray mask,int min_confidence,int component_level=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717146"></a>

## cv::text::OCRHMMDecoder::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 294 · prototype

```
CV_WRAP Ptr<OCRHMMDecoder> cv::text::OCRHMMDecoder::create(const Ptr<OCRHMMDecoder::ClassifierCallback> classifier,const String & vocabulary,InputArray transition_probabilities_table,InputArray emission_probabilities_table,int mode=OCR_DECODER_VITERBI)
```

Реализация для этой записи пока не установлена.

<a id="sym-717147"></a>

## cv::text::OCRHMMDecoder::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 307 · prototype

```
CV_WRAP Ptr<OCRHMMDecoder> cv::text::OCRHMMDecoder::create(const String & filename,const String & vocabulary,InputArray transition_probabilities_table,InputArray emission_probabilities_table,int mode=OCR_DECODER_VITERBI,int classifier=OCR_KNN_CLASSIFIER)
```

Комментарий исходника

```
@brief Creates an instance of the OCRHMMDecoder class. Loads and initializes HMMDecoder from the specified path

@overload
```

<a id="sym-717148"></a>

## cv::text::loadOCRHMMClassifierNM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 341 · prototype

```
CV_EXPORTS_W Ptr<OCRHMMDecoder::ClassifierCallback> cv::text::loadOCRHMMClassifierNM(const String & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-717149"></a>

## cv::text::loadOCRHMMClassifierCNN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 354 · prototype

```
CV_EXPORTS_W Ptr<OCRHMMDecoder::ClassifierCallback> cv::text::loadOCRHMMClassifierCNN(const String & filename)
```

Комментарий исходника

```
@brief Allow to implicitly load the default character classifier when creating an OCRHMMDecoder object.

@param filename The XML or YAML file with the classifier model (e.g. OCRBeamSearch_CNN_model_data.xml.gz)

The CNN default classifier is based in the scene text recognition method proposed by Adam Coates &
Andrew NG in [Coates11a]. The character classifier consists in a Single Layer Convolutional Neural Network and
a linear classifier. It is applied to the input image in a sliding window fashion, providing a set of recognitions
at each window location.

@deprecated use loadOCRHMMClassifier instead
```

<a id="sym-717150"></a>

## cv::text::loadOCRHMMClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 363 · prototype

```
CV_EXPORTS_W Ptr<OCRHMMDecoder::ClassifierCallback> cv::text::loadOCRHMMClassifier(const String & filename,int classifier)
```

Комментарий исходника

```
@brief Allow to implicitly load the default character classifier when creating an OCRHMMDecoder object.

@param filename The XML or YAML file with the classifier model (e.g. OCRBeamSearch_CNN_model_data.xml.gz)

@param classifier Can be one of classifier_type enum values.
```

<a id="sym-717151"></a>

## cv::text::createOCRHMMTransitionsTable

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 379 · prototype

```
CV_EXPORTS void cv::text::createOCRHMMTransitionsTable(std::string & vocabulary,std::vector<std::string> & lexicon,OutputArray transition_probabilities_table)
```

Комментарий исходника

```
@brief Utility function to create a tailored language model transitions table from a given list of words (lexicon).

@param vocabulary The language vocabulary (chars when ASCII English text).

@param lexicon The list of words that are expected to be found in a particular image.

@param transition_probabilities_table Output table with transition probabilities between character pairs. cols == rows == vocabulary.size().

The function calculate frequency statistics of character pairs from the given lexicon and fills the output transition_probabilities_table with them. The transition_probabilities_table can be used as input in the OCRHMMDecoder::create() and OCRBeamSearchDecoder::create() methods.
@note
   -   (C++) An alternative would be to load the default generic language transition table provided in the text module samples folder (created from ispell 42869 english words list) :
           <https://github.com/opencv/opencv_contrib/blob/master/modules/text/samples/OCRHMM_transitions_table.xml>
```

<a id="sym-717152"></a>

## cv::text::createOCRHMMTransitionsTable

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 381 · prototype

```
CV_EXPORTS_W Mat cv::text::createOCRHMMTransitionsTable(const String & vocabulary,std::vector<cv::String> & lexicon)
```

Реализация для этой записи пока не установлена.

<a id="sym-717153"></a>

## cv::text::OCRBeamSearchDecoder::ClassifierCallback::~ClassifierCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 409 · function

```
cv::text::OCRBeamSearchDecoder::ClassifierCallback::~ClassifierCallback()
```

AST · строки 409–409

```
409 Пустое тело функции.
```

<a id="sym-717154"></a>

## cv::text::OCRBeamSearchDecoder::ClassifierCallback::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 418 · prototype

```
void cv::text::OCRBeamSearchDecoder::ClassifierCallback::eval(InputArray image,std::vector<std::vector<double>> & recognition_probabilities,std::vector<int> & oversegmentation)
```

Комментарий исходника

```
@brief The character classifier must return a (ranked list of) class(es) id('s)

@param image Input image CV_8UC1 or CV_8UC3 with a single letter.
@param recognition_probabilities For each of the N characters found the classifier returns a list with
class probabilities for each class.
@param oversegmentation The classifier returns a list of N+1 character locations' x-coordinates,
including 0 as start-sequence location.
```

<a id="sym-717155"></a>

## cv::text::OCRBeamSearchDecoder::ClassifierCallback::getWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 420 · function

```
int cv::text::OCRBeamSearchDecoder::ClassifierCallback::getWindowSize()
```

AST · строки 420–420

```
420 Возвращает 0
```

<a id="sym-717156"></a>

## cv::text::OCRBeamSearchDecoder::ClassifierCallback::getStepSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 421 · function

```
int cv::text::OCRBeamSearchDecoder::ClassifierCallback::getStepSize()
```

AST · строки 421–421

```
421 Возвращает 0
```

<a id="sym-717157"></a>

## cv::text::OCRBeamSearchDecoder::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 446 · prototype

```
void cv::text::OCRBeamSearchDecoder::run(Mat & image,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=0)
```

Комментарий исходника

```
@brief Recognize text using Beam Search.

Takes image on input and returns recognized text in the output_text parameter. Optionally
provides also the Rects for individual text elements found (e.g. words), and the list of those
text elements with their confidence values.

@param image Input binary image CV_8UC1 with a single text line (or word).

@param output_text Output text. Most likely character sequence found by the HMM decoder.

@param component_rects If provided the method will output a list of Rects for the individual
text elements found (e.g. words).

@param component_texts If provided the method will output a list of text strings for the
recognition of individual text elements found (e.g. words).

@param component_confidences If provided the method will output a list of confidence values
for the recognition of individual text elements found (e.g. words).

@param component_level Only OCR_LEVEL_WORD is supported.
```

<a id="sym-717158"></a>

## cv::text::OCRBeamSearchDecoder::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 450 · prototype

```
void cv::text::OCRBeamSearchDecoder::run(Mat & image,Mat & mask,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717159"></a>

## cv::text::OCRBeamSearchDecoder::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 455 · prototype

```
CV_WRAP String cv::text::OCRBeamSearchDecoder::run(InputArray image,int min_confidence,int component_level=0)
```

Комментарий исходника

```
aliases for scripting
```

<a id="sym-717160"></a>

## cv::text::OCRBeamSearchDecoder::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 457 · prototype

```
CV_WRAP String cv::text::OCRBeamSearchDecoder::run(InputArray image,InputArray mask,int min_confidence,int component_level=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717161"></a>

## cv::text::OCRBeamSearchDecoder::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 478 · prototype

```
CV_WRAP Ptr<OCRBeamSearchDecoder> cv::text::OCRBeamSearchDecoder::create(const Ptr<OCRBeamSearchDecoder::ClassifierCallback> classifier,const std::string & vocabulary,InputArray transition_probabilities_table,InputArray emission_probabilities_table,text::decoder_mode mode=OCR_DECODER_VITERBI,int beam_size=500)
```

Реализация для этой записи пока не установлена.

<a id="sym-717162"></a>

## cv::text::OCRBeamSearchDecoder::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 495 · prototype

```
Ptr<OCRBeamSearchDecoder> cv::text::OCRBeamSearchDecoder::create(const String & filename,const String & vocabulary,InputArray transition_probabilities_table,InputArray emission_probabilities_table,text::decoder_mode mode=OCR_DECODER_VITERBI,int beam_size=500)
```

Реализация для этой записи пока не установлена.

<a id="sym-717163"></a>

## cv::text::loadOCRBeamSearchClassifierCNN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 525 · prototype

```
CV_EXPORTS_W Ptr<OCRBeamSearchDecoder::ClassifierCallback> cv::text::loadOCRBeamSearchClassifierCNN(const String & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-717164"></a>

## cv::text::OCRHolisticWordRecognizer::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 539 · prototype

```
void cv::text::OCRHolisticWordRecognizer::run(Mat & image,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=OCR_LEVEL_WORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-717165"></a>

## cv::text::OCRHolisticWordRecognizer::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 569 · prototype

```
void cv::text::OCRHolisticWordRecognizer::run(Mat & image,Mat & mask,std::string & output_text,std::vector<Rect> * component_rects=NULL,std::vector<std::string> * component_texts=NULL,std::vector<float> * component_confidences=NULL,int component_level=OCR_LEVEL_WORD)
```

Комментарий исходника

```
@brief Recognize text using a segmentation based word-spotting/classifier cnn.

Takes image on input and returns recognized text in the output_text parameter. Optionally
provides also the Rects for individual text elements found (e.g. words), and the list of those
text elements with their confidence values.

@param image Input image CV_8UC1 or CV_8UC3

@param mask is totally ignored and is only available for compatibillity reasons

@param output_text Output text of the the word spoting, always one that exists in the dictionary.

@param component_rects Not applicable for word spotting can be be NULL if not, a single elemnt will
be put in the vector.

@param component_texts Not applicable for word spotting can be be NULL if not, a single elemnt will
be put in the vector.

@param component_confidences Not applicable for word spotting can be be NULL if not, a single elemnt will
be put in the vector.

@param component_level must be OCR_LEVEL_WORD.
```

<a id="sym-717166"></a>

## cv::text::OCRHolisticWordRecognizer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/ocr.hpp, строка 579 · prototype

```
Ptr<OCRHolisticWordRecognizer> cv::text::OCRHolisticWordRecognizer::create(const std::string & archFilename,const std::string & weightsFilename,const std::string & wordsFilename)
```

Комментарий исходника

```
@brief Creates an instance of the OCRHolisticWordRecognizer class.
```

<a id="sym-717167"></a>

## cv::text::detectTextSWT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/swt_text_detection.hpp, строка 20 · prototype

```
CV_EXPORTS_W void cv::text::detectTextSWT(InputArray input,CV_OUT std::vector<cv::Rect> & result,bool dark_on_light,OutputArray & draw=noArray (),OutputArray & chainBBs=noArray ())
```

Комментарий исходника

```
@brief Applies the Stroke Width Transform operator followed by filtering of connected components of similar Stroke Widths to return letter candidates. It also chain them by proximity and size, saving the result in chainBBs.
@param input the input image with 3 channels.
@param result a vector of resulting bounding boxes where probability of finding text is high
@param dark_on_light a boolean value signifying whether the text is darker or lighter than the background, it is observed to reverse the gradient obtained from Scharr operator, and significantly affect the result.
@param draw an optional Mat of type CV_8UC3 which visualises the detected letters using bounding boxes.
@param chainBBs an optional parameter which chains the letter candidates according to heuristics in the paper and returns all possible regions where text is likely to occur.
```

<a id="sym-717168"></a>

## cv::text::TextDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/textDetector.hpp, строка 30 · prototype

```
CV_WRAP void cv::text::TextDetector::detect(InputArray inputImage,CV_OUT std::vector<Rect> & Bbox,CV_OUT std::vector<float> & confidence)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717169"></a>

## cv::text::TextDetector::~TextDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/textDetector.hpp, строка 31 · function

```
cv::text::TextDetector::~TextDetector()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-717170"></a>

## cv::text::TextDetectorCNN::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/textDetector.hpp, строка 51 · prototype

```
CV_WRAP void cv::text::TextDetectorCNN::detect(InputArray inputImage,CV_OUT std::vector<Rect> & Bbox,CV_OUT std::vector<float> & confidence)
```

Комментарий исходника

```
@overload

@param inputImage an image expected to be a CV_U8C3 of any size
@param Bbox a vector of Rect that will store the detected word bounding box
@param confidence a vector of float that will be updated with the confidence the classifier has for the selected bounding box
```

<a id="sym-717171"></a>

## cv::text::TextDetectorCNN::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/textDetector.hpp, строка 60 · prototype

```
Ptr<TextDetectorCNN> cv::text::TextDetectorCNN::create(const String & modelArchFilename,const String & modelWeightsFilename,std::vector<Size> detectionSizes)
```

Комментарий исходника

```
@brief Creates an instance of the TextDetectorCNN class using the provided parameters.

@param modelArchFilename the relative or absolute path to the prototxt file describing the classifiers architecture.
@param modelWeightsFilename the relative or absolute path to the file containing the pretrained weights of the model in caffe-binary form.
@param detectionSizes a list of sizes for multiscale detection. The values`[(300,300),(700,500),(700,300),(700,700),(1600,1600)]` are
recommended in @cite LiaoSBWL17 to achieve the best quality.
```

<a id="sym-717172"></a>

## cv::text::TextDetectorCNN::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/text/textDetector.hpp, строка 65 · prototype

```
CV_WRAP Ptr<TextDetectorCNN> cv::text::TextDetectorCNN::create(const String & modelArchFilename,const String & modelWeightsFilename)
```

Комментарий исходника

```
@overload
```

<a id="sym-717173"></a>

## cv::tracking::TrackerCSRT::TrackerCSRT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking.hpp, строка 37 · prototype

```
cv::tracking::TrackerCSRT::TrackerCSRT()
```

Вхождение вызова · строки 37–37

```
37 В теле другой функции вызывается TrackerCSRT(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717174"></a>

## cv::tracking::TrackerCSRT::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking.hpp, строка 43 · prototype

```
CV_WRAP cv::tracking::TrackerCSRT::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-717175"></a>

## cv::tracking::TrackerCSRT::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking.hpp, строка 81 · prototype

```
CV_WRAP Ptr<TrackerCSRT> cv::tracking::TrackerCSRT::create(const TrackerCSRT::Params & parameters=TrackerCSRT::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-717176"></a>

## cv::tracking::TrackerCSRT::setInitialMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking.hpp, строка 86 · prototype

```
CV_WRAP void cv::tracking::TrackerCSRT::setInitialMask(InputArray mask)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717177"></a>

## cv::tracking::TrackerKCF::TrackerKCF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking.hpp, строка 101 · prototype

```
cv::tracking::TrackerKCF::TrackerKCF()
```

Вхождение вызова · строки 101–101

```
101 В теле другой функции вызывается TrackerKCF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717178"></a>

## cv::tracking::TrackerKCF::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking.hpp, строка 119 · prototype

```
CV_WRAP cv::tracking::TrackerKCF::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-717179"></a>

## cv::tracking::TrackerKCF::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking.hpp, строка 141 · prototype

```
CV_WRAP Ptr<TrackerKCF> cv::tracking::TrackerKCF::create(const TrackerKCF::Params & parameters=TrackerKCF::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-717180"></a>

## cv::tracking::TrackerKCF::setFeatureExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking.hpp, строка 148 · prototype

```
void cv::tracking::TrackerKCF::setFeatureExtractor(FeatureExtractorCallbackFN callback,bool pca_func=false)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717181"></a>

## cv::detail::tracking::contrib_feature::calcNormFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 106 · prototype

```
float cv::detail::tracking::contrib_feature::calcNormFactor(const Mat & sum,const Mat & sqSum)
```

Реализация для этой записи пока не установлена.

<a id="sym-717182"></a>

## cv::detail::tracking::contrib_feature::_writeFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 109 · function

```
void cv::detail::tracking::contrib_feature::_writeFeatures(const std::vector<Feature> features,FileStorage & fs,const Mat & featureMap)
```

AST · строки 109–121

```
111 Операция — fs << FEATURES << "["
112 Объявляет — const Mat_<int>& featureMap_ = (const Mat_<int>&) featureMap;
113 Цикл — for ( int fi = 0; fi < featureMap.cols; fi++ )
114   Если ( featureMap_( 0, fi ) >= 0 )
116     Операция — fs << "{"
117     Вызывает features[fi].write( fs )
118     Операция — fs << "}"
120 Операция — fs << "]"
```

<a id="sym-717183"></a>

## cv::detail::tracking::contrib_feature::CvParams::CvParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 126 · prototype

```
cv::detail::tracking::contrib_feature::CvParams::CvParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-717184"></a>

## cv::detail::tracking::contrib_feature::CvParams::~CvParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 127 · function

```
cv::detail::tracking::contrib_feature::CvParams::~CvParams()
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-717185"></a>

## cv::detail::tracking::contrib_feature::CvParams::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 131 · prototype

```
void cv::detail::tracking::contrib_feature::CvParams::write(FileStorage & fs) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717186"></a>

## cv::detail::tracking::contrib_feature::CvParams::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 132 · prototype

```
bool cv::detail::tracking::contrib_feature::CvParams::read(const FileNode & node)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717187"></a>

## cv::detail::tracking::contrib_feature::CvParams::printDefaults

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 134 · prototype

```
void cv::detail::tracking::contrib_feature::CvParams::printDefaults() const
```

Комментарий исходника

```
from|to screen
```

<a id="sym-717188"></a>

## cv::detail::tracking::contrib_feature::CvParams::printAttrs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 135 · prototype

```
void cv::detail::tracking::contrib_feature::CvParams::printAttrs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717189"></a>

## cv::detail::tracking::contrib_feature::CvParams::scanAttr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 136 · prototype

```
bool cv::detail::tracking::contrib_feature::CvParams::scanAttr(const std::string prmName,const std::string val)
```

Реализация для этой записи пока не установлена.

<a id="sym-717190"></a>

## cv::detail::tracking::contrib_feature::CvFeatureParams::CvFeatureParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 150 · prototype

```
cv::detail::tracking::contrib_feature::CvFeatureParams::CvFeatureParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-717191"></a>

## cv::detail::tracking::contrib_feature::CvFeatureParams::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 151 · prototype

```
void cv::detail::tracking::contrib_feature::CvFeatureParams::init(const CvFeatureParams & fp)
```

Реализация для этой записи пока не установлена.

<a id="sym-717192"></a>

## cv::detail::tracking::contrib_feature::CvFeatureParams::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 152 · prototype

```
void cv::detail::tracking::contrib_feature::CvFeatureParams::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717193"></a>

## cv::detail::tracking::contrib_feature::CvFeatureParams::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 153 · prototype

```
bool cv::detail::tracking::contrib_feature::CvFeatureParams::read(const FileNode & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-717194"></a>

## cv::detail::tracking::contrib_feature::CvFeatureParams::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 154 · prototype

```
Ptr<CvFeatureParams> cv::detail::tracking::contrib_feature::CvFeatureParams::create(CvFeatureParams::FeatureType featureType)
```

Реализация для этой записи пока не установлена.

<a id="sym-717195"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::~CvFeatureEvaluator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 163 · function

```
cv::detail::tracking::contrib_feature::CvFeatureEvaluator::~CvFeatureEvaluator()
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-717196"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 166 · prototype

```
void cv::detail::tracking::contrib_feature::CvFeatureEvaluator::init(const CvFeatureParams * _featureParams,int _maxSampleCount,Size _winSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-717197"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::setImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 167 · prototype

```
void cv::detail::tracking::contrib_feature::CvFeatureEvaluator::setImage(const Mat & img,uchar clsLabel,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717198"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::writeFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 168 · prototype

```
void cv::detail::tracking::contrib_feature::CvFeatureEvaluator::writeFeatures(FileStorage & fs,const Mat & featureMap) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717199"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 169 · prototype

```
float cv::detail::tracking::contrib_feature::CvFeatureEvaluator::operator ()(int featureIdx,int sampleIdx)
```

Явное объявление · строки 169–169

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-717200"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 170 · prototype

```
Ptr<CvFeatureEvaluator> cv::detail::tracking::contrib_feature::CvFeatureEvaluator::create(CvFeatureParams::FeatureType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-717201"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getNumFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 172 · function

```
int cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getNumFeatures() const
```

AST · строки 172–175

```
174 Возвращает numFeatures
```

<a id="sym-717202"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getMaxCatCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 176 · function

```
int cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getMaxCatCount() const
```

AST · строки 176–179

```
178 Возвращает featureParams->maxCatCount
```

<a id="sym-717203"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getFeatureSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 180 · function

```
int cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getFeatureSize() const
```

AST · строки 180–183

```
182 Возвращает featureParams->featSize
```

<a id="sym-717204"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getCls

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 184 · function

```
const Mat & cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getCls() const
```

Границы Ctags · строки 184–187

```
186 Возвращает cls
```

<a id="sym-717205"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getCls

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 188 · function

```
float cv::detail::tracking::contrib_feature::CvFeatureEvaluator::getCls(int si) const
```

AST · строки 188–191

```
190 Возвращает cls.at<float>( si, 0 )
```

<a id="sym-717206"></a>

## cv::detail::tracking::contrib_feature::CvFeatureEvaluator::generateFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 193 · prototype

```
void cv::detail::tracking::contrib_feature::CvFeatureEvaluator::generateFeatures()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717207"></a>

## cv::detail::tracking::contrib_feature::CvHaarFeatureParams::CvHaarFeatureParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 206 · prototype

```
cv::detail::tracking::contrib_feature::CvHaarFeatureParams::CvHaarFeatureParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-717208"></a>

## cv::detail::tracking::contrib_feature::CvHaarFeatureParams::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 208 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarFeatureParams::init(const CvFeatureParams & fp)
```

Реализация для этой записи пока не установлена.

<a id="sym-717209"></a>

## cv::detail::tracking::contrib_feature::CvHaarFeatureParams::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 209 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarFeatureParams::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717210"></a>

## cv::detail::tracking::contrib_feature::CvHaarFeatureParams::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 210 · prototype

```
bool cv::detail::tracking::contrib_feature::CvHaarFeatureParams::read(const FileNode & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-717211"></a>

## cv::detail::tracking::contrib_feature::CvHaarFeatureParams::printDefaults

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 212 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarFeatureParams::printDefaults() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717212"></a>

## cv::detail::tracking::contrib_feature::CvHaarFeatureParams::printAttrs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 213 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarFeatureParams::printAttrs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717213"></a>

## cv::detail::tracking::contrib_feature::CvHaarFeatureParams::scanAttr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 214 · prototype

```
bool cv::detail::tracking::contrib_feature::CvHaarFeatureParams::scanAttr(const std::string prm,const std::string val)
```

Реализация для этой записи пока не установлена.

<a id="sym-717214"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::FeatureHaar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 228 · prototype

```
cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::FeatureHaar(Size patchSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-717215"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 229 · prototype

```
bool cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::eval(const Mat & image,Rect ROI,float * result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717216"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getNumAreas

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 230 · prototype

```
int cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getNumAreas()
```

Реализация для этой записи пока не установлена.

<a id="sym-717217"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 231 · prototype

```
const std::vector<float> & cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getWeights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717218"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getAreas

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 232 · prototype

```
const std::vector<Rect> & cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getAreas() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717219"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 233 · function

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::write(FileStorage) const
```

AST · строки 233–235

```
234 Пустое тело функции.
```

<a id="sym-717220"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getInitMean

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 237 · prototype

```
float cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getInitMean() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717221"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getInitSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 238 · prototype

```
float cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getInitSigma() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717222"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::generateRandomFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 246 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::generateRandomFeature(Size imageSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-717223"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getSum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 247 · prototype

```
float cv::detail::tracking::contrib_feature::CvHaarEvaluator::FeatureHaar::getSum(const Mat & image,Rect imgROI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717224"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 258 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::init(const CvFeatureParams * _featureParams,int _maxSampleCount,Size _winSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-717225"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::setImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 259 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::setImage(const Mat & img,uchar clsLabel=0,int idx=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-717226"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 260 · prototype

```
float cv::detail::tracking::contrib_feature::CvHaarEvaluator::operator ()(int featureIdx,int sampleIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717227"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::writeFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 261 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::writeFeatures(FileStorage & fs,const Mat & featureMap) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717228"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::writeFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 262 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::writeFeature(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717229"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::getFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 263 · prototype

```
const std::vector<CvHaarEvaluator::FeatureHaar> & cv::detail::tracking::contrib_feature::CvHaarEvaluator::getFeatures() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717230"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::getFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 264 · function

```
CvHaarEvaluator::FeatureHaar & cv::detail::tracking::contrib_feature::CvHaarEvaluator::getFeatures(int idx)
```

Возвращает результат индексирования features значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа features.

Границы Ctags · строки 264–267

```
266 Возвращает features[idx]
```

<a id="sym-717231"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::setWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 268 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::setWinSize(Size patchSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-717232"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::setWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 269 · prototype

```
Size cv::detail::tracking::contrib_feature::CvHaarEvaluator::setWinSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717233"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::generateFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 270 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::generateFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-717234"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::generateFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 278 · prototype

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::generateFeatures(int numFeatures)
```

Реализация для этой записи пока не установлена.

<a id="sym-717235"></a>

## cv::detail::tracking::contrib_feature::CvHaarEvaluator::compute_integral

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 285 · function

```
void cv::detail::tracking::contrib_feature::CvHaarEvaluator::compute_integral(const cv::Mat & img,std::vector<cv::Mat_<float>> & ii_imgs)
```

AST · строки 285–290

```
287 Объявляет — Mat ii_img;
288 Вызывает integral( img, ii_img, CV_32F )
289 Вызывает split( ii_img, ii_imgs )
```

<a id="sym-717236"></a>

## cv::detail::tracking::contrib_feature::CvHOGFeatureParams::CvHOGFeatureParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 298 · prototype

```
cv::detail::tracking::contrib_feature::CvHOGFeatureParams::CvHOGFeatureParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-717237"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::~CvHOGEvaluator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 304 · function

```
cv::detail::tracking::contrib_feature::CvHOGEvaluator::~CvHOGEvaluator()
```

AST · строки 304–306

```
305 Пустое тело функции.
```

<a id="sym-717238"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 307 · prototype

```
void cv::detail::tracking::contrib_feature::CvHOGEvaluator::init(const CvFeatureParams * _featureParams,int _maxSampleCount,Size _winSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-717239"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::setImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 308 · prototype

```
void cv::detail::tracking::contrib_feature::CvHOGEvaluator::setImage(const Mat & img,uchar clsLabel,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717240"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 309 · prototype

```
float cv::detail::tracking::contrib_feature::CvHOGEvaluator::operator ()(int varIdx,int sampleIdx)
```

[Разбор связанной реализации](symbols-0718.md#sym-717249)

<a id="sym-717241"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::writeFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 310 · prototype

```
void cv::detail::tracking::contrib_feature::CvHOGEvaluator::writeFeatures(FileStorage & fs,const Mat & featureMap) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717242"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::generateFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 312 · prototype

```
void cv::detail::tracking::contrib_feature::CvHOGEvaluator::generateFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-717243"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::integralHistogram

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 313 · prototype

```
void cv::detail::tracking::contrib_feature::CvHOGEvaluator::integralHistogram(const Mat & img,std::vector<Mat> & histogram,Mat & norm,int nbins) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717244"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::Feature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 317 · prototype

```
cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::Feature()
```

Реализация для этой записи пока не установлена.

<a id="sym-717245"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::Feature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 318 · prototype

```
cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::Feature(int offset,int x,int y,int cellW,int cellH)
```

Реализация для этой записи пока не установлена.

<a id="sym-717246"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 319 · prototype

```
float cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::calc(const std::vector<Mat> & _hists,const Mat & _normSum,size_t y,int featComponent) const
```

[Разбор связанной реализации](symbols-0718.md#sym-717250)

<a id="sym-717247"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 320 · prototype

```
void cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717248"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 321 · prototype

```
void cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::write(FileStorage & fs,int varIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717249"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 336 · function

```
float cv::detail::tracking::contrib_feature::CvHOGEvaluator::operator ()(int varIdx,int sampleIdx)
```

AST · строки 336–342

```
338 Объявляет — int featureIdx = varIdx / ( N_BINS * N_CELLS );
339 Объявляет — int componentIdx = varIdx % ( N_BINS * N_CELLS );
341 Возвращает features[featureIdx].calc( hist, normSum, sampleIdx, componentIdx )
```

<a id="sym-717250"></a>

## cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 344 · function

```
float cv::detail::tracking::contrib_feature::CvHOGEvaluator::Feature::calc(const std::vector<Mat> & _hists,const Mat & _normSum,size_t y,int featComponent) const
```

Границы Ctags · строки 344–360

```
346 Объявляет — float normFactor;
347 Объявляет — float res;
349 Объявляет — int binIdx = featComponent % N_BINS;
350 Объявляет — int cellIdx = featComponent / N_BINS;
352 Объявляет — const float *phist = _hists[binIdx].ptr<float>( (int) y );
353 Записывает в res значение phist[fastRect[cellIdx].p0] - phist[fastRect[cellIdx].p1] - phist[fastRect[cellIdx].p2] + phist[fastRect[cellIdx].p3]
355 Объявляет — const float *pnormSum = _normSum.ptr<float>( (int) y );
356 Записывает в normFactor значение (float) ( pnormSum[fastRect[0].p0] - pnormSum[fastRect[1].p1] - pnormSum[fastRect[2].p2] + pnormSum[fastRect[3].p3] )
357 Записывает в res значение ( res > 0.001f ) ? ( res / ( normFactor + 0.001f ) ) : 0.f
359 Возвращает res
```

<a id="sym-717251"></a>

## cv::detail::tracking::contrib_feature::CvLBPFeatureParams::CvLBPFeatureParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 364 · prototype

```
cv::detail::tracking::contrib_feature::CvLBPFeatureParams::CvLBPFeatureParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-717252"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::~CvLBPEvaluator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 371 · function

```
cv::detail::tracking::contrib_feature::CvLBPEvaluator::~CvLBPEvaluator()
```

AST · строки 371–373

```
372 Пустое тело функции.
```

<a id="sym-717253"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 374 · prototype

```
void cv::detail::tracking::contrib_feature::CvLBPEvaluator::init(const CvFeatureParams * _featureParams,int _maxSampleCount,Size _winSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-717254"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::setImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 375 · prototype

```
void cv::detail::tracking::contrib_feature::CvLBPEvaluator::setImage(const Mat & img,uchar clsLabel,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717255"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 376 · function

```
float cv::detail::tracking::contrib_feature::CvLBPEvaluator::operator ()(int featureIdx,int sampleIdx)
```

AST · строки 376–379

```
378 Возвращает (float) features[featureIdx].calc( sum, sampleIdx )
```

<a id="sym-717256"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::writeFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 380 · prototype

```
void cv::detail::tracking::contrib_feature::CvLBPEvaluator::writeFeatures(FileStorage & fs,const Mat & featureMap) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717257"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::generateFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 382 · prototype

```
void cv::detail::tracking::contrib_feature::CvLBPEvaluator::generateFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-717258"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::Feature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 387 · prototype

```
cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::Feature()
```

Реализация для этой записи пока не установлена.

<a id="sym-717259"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::Feature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 388 · prototype

```
cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::Feature(int offset,int x,int y,int _block_w,int _block_h)
```

Реализация для этой записи пока не установлена.

<a id="sym-717260"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 389 · prototype

```
uchar cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::calc(const Mat & _sum,size_t y) const
```

[Разбор связанной реализации](symbols-0718.md#sym-717262)

<a id="sym-717261"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 390 · prototype

```
void cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717262"></a>

## cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/feature.hpp, строка 400 · function

```
uchar cv::detail::tracking::contrib_feature::CvLBPEvaluator::Feature::calc(const Mat & _sum,size_t y) const
```

Границы Ctags · строки 400–413

```
402 Объявляет — const int* psum = _sum.ptr<int>( (int) y );
403 Объявляет — int cval = psum[p[5]] - psum[p[6]] - psum[p[9]] + psum[p[10]];
405 Возвращает (uchar) ( ( psum[p[0]] - psum[p[1]] - psum[p[4]] + psum[p[5]] >= cval ? 128 : 0 ) | // 0 ( psum[p[1]] - psum[p[2]] - psum[p[5]] + psum[p[6]] >= cval ? 64 : 0 ) | // 1 ( psum[p[2]] - psum[p[3]] - psum[p[6]] + psum[p[7]] >= cval ? 32 : 0 ) | // 2 ( psum[p[6]] - psum[p[7]] - psum[p[10]] + psum[p[11]] >= cval ? 16 : 0 ) | // 5 ( psum[p[10]] - psum[p[11]] - psum[p[14]] + psum[p[15]] >= cval ? 8 : 0 ) | // 8 ( psum[p[9]] - psum[p[10]] - psum[p[13]] + psum[p[14]] >= cval ? 4 : 0 ) | // 7 ( psum[p[8]] - psum[p[9]] - psum[p[12]] + psum[p[13]] >= cval ? 2 : 0 ) | // 6 ( psum[p[4]] - psum[p[5]] - psum[p[8]] + psum[p[9]] >= cval ? 1 : 0 ) )
```

<a id="sym-717263"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::~UnscentedKalmanFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 63 · function

```
cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::~UnscentedKalmanFilter()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-717264"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::predict

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 69 · prototype

```
Mat cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::predict(InputArray control=noArray ())
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717265"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::correct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 75 · prototype

```
Mat cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::correct(InputArray measurement)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717266"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::getProcessNoiseCov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 80 · prototype

```
Mat cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::getProcessNoiseCov() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717267"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::getMeasurementNoiseCov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 85 · prototype

```
Mat cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::getMeasurementNoiseCov() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717268"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::getErrorCov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 90 · prototype

```
Mat cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::getErrorCov() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717269"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::getState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 95 · prototype

```
Mat cv::detail::tracking::kalman_filters::UnscentedKalmanFilter::getState() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717270"></a>

## cv::detail::tracking::kalman_filters::UkfSystemModel::~UkfSystemModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 106 · function

```
cv::detail::tracking::kalman_filters::UkfSystemModel::~UkfSystemModel()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-717271"></a>

## cv::detail::tracking::kalman_filters::UkfSystemModel::stateConversionFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 114 · prototype

```
void cv::detail::tracking::kalman_filters::UkfSystemModel::stateConversionFunction(const Mat & x_k,const Mat & u_k,const Mat & v_k,Mat & x_kplus1)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717272"></a>

## cv::detail::tracking::kalman_filters::UkfSystemModel::measurementFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 120 · prototype

```
void cv::detail::tracking::kalman_filters::UkfSystemModel::measurementFunction(const Mat & x_k,const Mat & n_k,Mat & z_k)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717273"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilterParams::UnscentedKalmanFilterParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 152 · function

```
cv::detail::tracking::kalman_filters::UnscentedKalmanFilterParams::UnscentedKalmanFilterParams()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-717274"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilterParams::UnscentedKalmanFilterParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 163 · prototype

```
cv::detail::tracking::kalman_filters::UnscentedKalmanFilterParams::UnscentedKalmanFilterParams(int dp,int mp,int cp,double processNoiseCovDiag,double measurementNoiseCovDiag,Ptr<UkfSystemModel> dynamicalSystem,int type=CV_64F)
```

Комментарий исходника

```
@param dp - dimensionality of the state vector,
@param mp - dimensionality of the measurement vector,
@param cp - dimensionality of the control vector,
@param processNoiseCovDiag - value of elements on main diagonal process noise cross-covariance matrix,
@param measurementNoiseCovDiag - value of elements on main diagonal measurement noise cross-covariance matrix,
@param dynamicalSystem - ptr to object of the class containing functions for computing the next state and the measurement,
@param type - type of the created matrices that should be CV_32F or CV_64F.
```

<a id="sym-717275"></a>

## cv::detail::tracking::kalman_filters::UnscentedKalmanFilterParams::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 175 · prototype

```
void cv::detail::tracking::kalman_filters::UnscentedKalmanFilterParams::init(int dp,int mp,int cp,double processNoiseCovDiag,double measurementNoiseCovDiag,Ptr<UkfSystemModel> dynamicalSystem,int type=CV_64F)
```

Комментарий исходника

```
The function for initialization of Unscented Kalman filter
@param dp - dimensionality of the state vector,
@param mp - dimensionality of the measurement vector,
@param cp - dimensionality of the control vector,
@param processNoiseCovDiag - value of elements on main diagonal process noise cross-covariance matrix,
@param measurementNoiseCovDiag - value of elements on main diagonal measurement noise cross-covariance matrix,
@param dynamicalSystem - ptr to object of the class containing functions for computing the next state and the measurement,
@param type - type of the created matrices that should be CV_32F or CV_64F.
```

<a id="sym-717276"></a>

## cv::detail::tracking::kalman_filters::AugmentedUnscentedKalmanFilterParams::AugmentedUnscentedKalmanFilterParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 186 · function

```
cv::detail::tracking::kalman_filters::AugmentedUnscentedKalmanFilterParams::AugmentedUnscentedKalmanFilterParams()
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-717277"></a>

## cv::detail::tracking::kalman_filters::AugmentedUnscentedKalmanFilterParams::AugmentedUnscentedKalmanFilterParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 197 · prototype

```
cv::detail::tracking::kalman_filters::AugmentedUnscentedKalmanFilterParams::AugmentedUnscentedKalmanFilterParams(int dp,int mp,int cp,double processNoiseCovDiag,double measurementNoiseCovDiag,Ptr<UkfSystemModel> dynamicalSystem,int type=CV_64F)
```

Комментарий исходника

```
@param dp - dimensionality of the state vector,
@param mp - dimensionality of the measurement vector,
@param cp - dimensionality of the control vector,
@param processNoiseCovDiag - value of elements on main diagonal process noise cross-covariance matrix,
@param measurementNoiseCovDiag - value of elements on main diagonal measurement noise cross-covariance matrix,
@param dynamicalSystem - ptr to object of the class containing functions for computing the next state and the measurement,
@param type - type of the created matrices that should be CV_32F or CV_64F.
```

<a id="sym-717278"></a>

## cv::detail::tracking::kalman_filters::AugmentedUnscentedKalmanFilterParams::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 209 · prototype

```
void cv::detail::tracking::kalman_filters::AugmentedUnscentedKalmanFilterParams::init(int dp,int mp,int cp,double processNoiseCovDiag,double measurementNoiseCovDiag,Ptr<UkfSystemModel> dynamicalSystem,int type=CV_64F)
```

Комментарий исходника

```
The function for initialization of Augmented Unscented Kalman filter
@param dp - dimensionality of the state vector,
@param mp - dimensionality of the measurement vector,
@param cp - dimensionality of the control vector,
@param processNoiseCovDiag - value of elements on main diagonal process noise cross-covariance matrix,
@param measurementNoiseCovDiag - value of elements on main diagonal measurement noise cross-covariance matrix,
@param dynamicalSystem - object of the class containing functions for computing the next state and the measurement,
@param type - type of the created matrices that should be CV_32F or CV_64F.
```

<a id="sym-717279"></a>

## cv::detail::tracking::kalman_filters::createUnscentedKalmanFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 219 · prototype

```
CV_EXPORTS Ptr<UnscentedKalmanFilter> cv::detail::tracking::kalman_filters::createUnscentedKalmanFilter(const UnscentedKalmanFilterParams & params)
```

Комментарий исходника

```
@brief Unscented Kalman Filter factory method

The class implements an Unscented Kalman filter <https://en.wikipedia.org/wiki/Kalman_filter#Unscented_Kalman_filter>.
@param params - an object of the UnscentedKalmanFilterParams class containing UKF parameters.
@return pointer to the object of the UnscentedKalmanFilterImpl class implementing UnscentedKalmanFilter.
```

<a id="sym-717280"></a>

## cv::detail::tracking::kalman_filters::createAugmentedUnscentedKalmanFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/kalman_filters.hpp, строка 227 · prototype

```
CV_EXPORTS Ptr<UnscentedKalmanFilter> cv::detail::tracking::kalman_filters::createAugmentedUnscentedKalmanFilter(const AugmentedUnscentedKalmanFilterParams & params)
```

Комментарий исходника

```
@brief Augmented Unscented Kalman Filter factory method

The class implements an Augmented Unscented Kalman filter http://becs.aalto.fi/en/research/bayes/ekfukf/documentation.pdf, page 31-33.
AUKF is more accurate than UKF but its computational complexity is larger.
@param params - an object of the AugmentedUnscentedKalmanFilterParams class containing AUKF parameters.
@return pointer to the object of the AugmentedUnscentedKalmanFilterImpl class implementing UnscentedKalmanFilter.
```

<a id="sym-717281"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::StrongClassifierDirectSelection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 69 · prototype

```
cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::StrongClassifierDirectSelection(int numBaseClf,int numWeakClf,Size patchSz,const Rect & sampleROI,bool useFeatureEx=false,int iterationInit=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717282"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::~StrongClassifierDirectSelection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 71 · prototype

```
cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::~StrongClassifierDirectSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-717283"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::initBaseClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 73 · prototype

```
void cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::initBaseClassifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-717284"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 75 · prototype

```
bool cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::update(const Mat & image,int target,float importance=1.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717285"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 76 · prototype

```
float cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::eval(const Mat & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-717286"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getSelectedWeakClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 77 · prototype

```
std::vector<int> cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getSelectedWeakClassifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-717287"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::classifySmooth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 78 · prototype

```
float cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::classifySmooth(const std::vector<Mat> & images,const Rect & sampleROI,int & idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717288"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getNumBaseClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 79 · prototype

```
int cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getNumBaseClassifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-717289"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getPatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 80 · prototype

```
Size cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getPatchSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717290"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 81 · prototype

```
Rect cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getROI() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717291"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getUseFeatureExchange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 82 · prototype

```
bool cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getUseFeatureExchange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717292"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getReplacedClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 83 · prototype

```
int cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getReplacedClassifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717293"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::replaceWeakClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 85 · prototype

```
void cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::replaceWeakClassifier(int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717294"></a>

## cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getSwappedClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 86 · prototype

```
int cv::detail::tracking::online_boosting::StrongClassifierDirectSelection::getSwappedClassifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717295"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::BaseClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 116 · prototype

```
cv::detail::tracking::online_boosting::BaseClassifier::BaseClassifier(int numWeakClassifier,int iterationInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-717296"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::BaseClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 117 · prototype

```
cv::detail::tracking::online_boosting::BaseClassifier::BaseClassifier(int numWeakClassifier,int iterationInit,WeakClassifierHaarFeature ** weakCls)
```

Реализация для этой записи пока не установлена.

<a id="sym-717297"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::getReferenceWeakClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 119 · function

```
WeakClassifierHaarFeature ** cv::detail::tracking::online_boosting::BaseClassifier::getReferenceWeakClassifier()
```

AST · строки 119–122

```
121 Возвращает weakClassifier
```

<a id="sym-717298"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::trainClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 124 · prototype

```
void cv::detail::tracking::online_boosting::BaseClassifier::trainClassifier(const Mat & image,int target,float importance,std::vector<bool> & errorMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-717299"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::selectBestClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 125 · prototype

```
int cv::detail::tracking::online_boosting::BaseClassifier::selectBestClassifier(std::vector<bool> & errorMask,float importance,std::vector<float> & errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-717300"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::computeReplaceWeakestClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 126 · prototype

```
int cv::detail::tracking::online_boosting::BaseClassifier::computeReplaceWeakestClassifier(const std::vector<float> & errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-717301"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::replaceClassifierStatistic

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 127 · prototype

```
void cv::detail::tracking::online_boosting::BaseClassifier::replaceClassifierStatistic(int sourceIndex,int targetIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-717302"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::getIdxOfNewWeakClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 128 · function

```
int cv::detail::tracking::online_boosting::BaseClassifier::getIdxOfNewWeakClassifier()
```

AST · строки 128–131

```
130 Возвращает m_idxOfNewWeakClassifier
```

<a id="sym-717303"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 133 · prototype

```
int cv::detail::tracking::online_boosting::BaseClassifier::eval(const Mat & image)
```

Реализация для этой записи пока не установлена.

<a id="sym-717304"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::~BaseClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 134 · prototype

```
cv::detail::tracking::online_boosting::BaseClassifier::~BaseClassifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-717305"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::getError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 135 · prototype

```
float cv::detail::tracking::online_boosting::BaseClassifier::getError(int curWeakClassifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-717306"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::getErrors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 136 · prototype

```
void cv::detail::tracking::online_boosting::BaseClassifier::getErrors(float * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-717307"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::getSelectedClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 137 · prototype

```
int cv::detail::tracking::online_boosting::BaseClassifier::getSelectedClassifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717308"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::replaceWeakClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 138 · prototype

```
void cv::detail::tracking::online_boosting::BaseClassifier::replaceWeakClassifier(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-717309"></a>

## cv::detail::tracking::online_boosting::BaseClassifier::generateRandomClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 142 · prototype

```
void cv::detail::tracking::online_boosting::BaseClassifier::generateRandomClassifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-717310"></a>

## cv::detail::tracking::online_boosting::EstimatedGaussDistribution::EstimatedGaussDistribution

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 158 · prototype

```
cv::detail::tracking::online_boosting::EstimatedGaussDistribution::EstimatedGaussDistribution()
```

Реализация для этой записи пока не установлена.

<a id="sym-717311"></a>

## cv::detail::tracking::online_boosting::EstimatedGaussDistribution::EstimatedGaussDistribution

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 159 · prototype

```
cv::detail::tracking::online_boosting::EstimatedGaussDistribution::EstimatedGaussDistribution(float P_mean,float R_mean,float P_sigma,float R_sigma)
```

Реализация для этой записи пока не установлена.

<a id="sym-717312"></a>

## cv::detail::tracking::online_boosting::EstimatedGaussDistribution::~EstimatedGaussDistribution

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 160 · prototype

```
cv::detail::tracking::online_boosting::EstimatedGaussDistribution::~EstimatedGaussDistribution()
```

Реализация для этой записи пока не установлена.

<a id="sym-717313"></a>

## cv::detail::tracking::online_boosting::EstimatedGaussDistribution::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 161 · prototype

```
void cv::detail::tracking::online_boosting::EstimatedGaussDistribution::update(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-717314"></a>

## cv::detail::tracking::online_boosting::EstimatedGaussDistribution::getMean

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 162 · prototype

```
float cv::detail::tracking::online_boosting::EstimatedGaussDistribution::getMean()
```

Реализация для этой записи пока не установлена.

<a id="sym-717315"></a>

## cv::detail::tracking::online_boosting::EstimatedGaussDistribution::getSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 163 · prototype

```
float cv::detail::tracking::online_boosting::EstimatedGaussDistribution::getSigma()
```

Реализация для этой записи пока не установлена.

<a id="sym-717316"></a>

## cv::detail::tracking::online_boosting::EstimatedGaussDistribution::setValues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 164 · prototype

```
void cv::detail::tracking::online_boosting::EstimatedGaussDistribution::setValues(float mean,float sigma)
```

Реализация для этой записи пока не установлена.

<a id="sym-717317"></a>

## cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::WeakClassifierHaarFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 181 · prototype

```
cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::WeakClassifierHaarFeature()
```

Реализация для этой записи пока не установлена.

<a id="sym-717318"></a>

## cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::~WeakClassifierHaarFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 182 · prototype

```
cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::~WeakClassifierHaarFeature()
```

Реализация для этой записи пока не установлена.

<a id="sym-717319"></a>

## cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 184 · prototype

```
bool cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::update(float value,int target)
```

Реализация для этой записи пока не установлена.

<a id="sym-717320"></a>

## cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 185 · prototype

```
int cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::eval(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-717321"></a>

## cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::getInitialDistribution

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 193 · prototype

```
void cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::getInitialDistribution(EstimatedGaussDistribution * distribution)
```

Реализация для этой записи пока не установлена.

<a id="sym-717322"></a>

## cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::generateRandomClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 194 · prototype

```
void cv::detail::tracking::online_boosting::WeakClassifierHaarFeature::generateRandomClassifier(EstimatedGaussDistribution * m_posSamples,EstimatedGaussDistribution * m_negSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-717323"></a>

## cv::detail::tracking::online_boosting::Detector::Detector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 202 · prototype

```
cv::detail::tracking::online_boosting::Detector::Detector(StrongClassifierDirectSelection * classifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-717324"></a>

## cv::detail::tracking::online_boosting::Detector::~Detector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 204 · prototype

```
cv::detail::tracking::online_boosting::Detector::~Detector(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-717325"></a>

## cv::detail::tracking::online_boosting::Detector::classifySmooth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 207 · prototype

```
void cv::detail::tracking::online_boosting::Detector::classifySmooth(const std::vector<Mat> & image,float minMargin=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717326"></a>

## cv::detail::tracking::online_boosting::Detector::getNumDetections

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 210 · prototype

```
int cv::detail::tracking::online_boosting::Detector::getNumDetections()
```

Реализация для этой записи пока не установлена.

<a id="sym-717327"></a>

## cv::detail::tracking::online_boosting::Detector::getConfidence

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 212 · prototype

```
float cv::detail::tracking::online_boosting::Detector::getConfidence(int patchIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717328"></a>

## cv::detail::tracking::online_boosting::Detector::getConfidenceOfDetection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 214 · prototype

```
float cv::detail::tracking::online_boosting::Detector::getConfidenceOfDetection(int detectionIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717329"></a>

## cv::detail::tracking::online_boosting::Detector::getConfidenceOfBestDetection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 216 · function

```
float cv::detail::tracking::online_boosting::Detector::getConfidenceOfBestDetection()
```

AST · строки 216–219

```
218 Возвращает m_maxConfidence
```

<a id="sym-717330"></a>

## cv::detail::tracking::online_boosting::Detector::getPatchIdxOfBestDetection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 222 · prototype

```
int cv::detail::tracking::online_boosting::Detector::getPatchIdxOfBestDetection()
```

Реализация для этой записи пока не установлена.

<a id="sym-717331"></a>

## cv::detail::tracking::online_boosting::Detector::getPatchIdxOfDetection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 225 · prototype

```
int cv::detail::tracking::online_boosting::Detector::getPatchIdxOfDetection(int detectionIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717332"></a>

## cv::detail::tracking::online_boosting::Detector::getIdxDetections

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 228 · function

```
const std::vector<int> & cv::detail::tracking::online_boosting::Detector::getIdxDetections() const
```

AST · строки 228–231

```
230 Возвращает m_idxDetections
```

<a id="sym-717333"></a>

## cv::detail::tracking::online_boosting::Detector::getConfidences

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 234 · function

```
const std::vector<float> & cv::detail::tracking::online_boosting::Detector::getConfidences() const
```

AST · строки 234–237

```
236 Возвращает m_confidences
```

<a id="sym-717334"></a>

## cv::detail::tracking::online_boosting::Detector::getConfImageDisplay

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 241 · function

```
const cv::Mat & cv::detail::tracking::online_boosting::Detector::getConfImageDisplay() const
```

AST · строки 241–244

```
243 Возвращает m_confImageDisplay
```

<a id="sym-717335"></a>

## cv::detail::tracking::online_boosting::Detector::prepareConfidencesMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 249 · prototype

```
void cv::detail::tracking::online_boosting::Detector::prepareConfidencesMemory(int numPatches)
```

Реализация для этой записи пока не установлена.

<a id="sym-717336"></a>

## cv::detail::tracking::online_boosting::Detector::prepareDetectionsMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 251 · prototype

```
void cv::detail::tracking::online_boosting::Detector::prepareDetectionsMemory(int numDetections)
```

Реализация для этой записи пока не установлена.

<a id="sym-717337"></a>

## cv::detail::tracking::online_boosting::ClassifierThreshold::ClassifierThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 270 · prototype

```
cv::detail::tracking::online_boosting::ClassifierThreshold::ClassifierThreshold(EstimatedGaussDistribution * posSamples,EstimatedGaussDistribution * negSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-717338"></a>

## cv::detail::tracking::online_boosting::ClassifierThreshold::~ClassifierThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 271 · prototype

```
cv::detail::tracking::online_boosting::ClassifierThreshold::~ClassifierThreshold()
```

Реализация для этой записи пока не установлена.

<a id="sym-717339"></a>

## cv::detail::tracking::online_boosting::ClassifierThreshold::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 273 · prototype

```
void cv::detail::tracking::online_boosting::ClassifierThreshold::update(float value,int target)
```

Реализация для этой записи пока не установлена.

<a id="sym-717340"></a>

## cv::detail::tracking::online_boosting::ClassifierThreshold::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 274 · prototype

```
int cv::detail::tracking::online_boosting::ClassifierThreshold::eval(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-717341"></a>

## cv::detail::tracking::online_boosting::ClassifierThreshold::getDistribution

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineBoosting.hpp, строка 276 · prototype

```
void * cv::detail::tracking::online_boosting::ClassifierThreshold::getDistribution(int target)
```

Реализация для этой записи пока не установлена.

<a id="sym-717342"></a>

## cv::ClfMilBoost::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 64 · prototype

```
cv::ClfMilBoost::Params::Params()
```

Вхождение вызова · строки 64–64

```
64 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717343"></a>

## cv::ClfMilBoost::ClfMilBoost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 70 · prototype

```
cv::ClfMilBoost::ClfMilBoost()
```

Реализация для этой записи пока не установлена.

<a id="sym-717344"></a>

## cv::ClfMilBoost::~ClfMilBoost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 71 · prototype

```
cv::ClfMilBoost::~ClfMilBoost()
```

Реализация для этой записи пока не установлена.

<a id="sym-717345"></a>

## cv::ClfMilBoost::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 72 · prototype

```
void cv::ClfMilBoost::init(const ClfMilBoost::Params & parameters=ClfMilBoost::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-717346"></a>

## cv::ClfMilBoost::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 73 · prototype

```
void cv::ClfMilBoost::update(const Mat & posx,const Mat & negx)
```

Реализация для этой записи пока не установлена.

<a id="sym-717347"></a>

## cv::ClfMilBoost::classify

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 74 · prototype

```
std::vector<float> cv::ClfMilBoost::classify(const Mat & x,bool logR=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-717348"></a>

## cv::ClfMilBoost::sigmoid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 76 · function

```
float cv::ClfMilBoost::sigmoid(float x)
```

AST · строки 76–79

```
78 Возвращает 1.0f / ( 1.0f + exp( -x ) )
```

<a id="sym-717349"></a>

## cv::ClfOnlineStump::ClfOnlineStump

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 100 · prototype

```
cv::ClfOnlineStump::ClfOnlineStump()
```

Реализация для этой записи пока не установлена.

<a id="sym-717350"></a>

## cv::ClfOnlineStump::ClfOnlineStump

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 101 · prototype

```
cv::ClfOnlineStump::ClfOnlineStump(int ind)
```

Реализация для этой записи пока не установлена.

<a id="sym-717351"></a>

## cv::ClfOnlineStump::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 102 · prototype

```
void cv::ClfOnlineStump::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-717352"></a>

## cv::ClfOnlineStump::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 103 · prototype

```
void cv::ClfOnlineStump::update(const Mat & posx,const Mat & negx,const cv::Mat_<float> & posw=cv::Mat_<float> (),const cv::Mat_<float> & negw=cv::Mat_<float> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-717353"></a>

## cv::ClfOnlineStump::classify

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 104 · prototype

```
bool cv::ClfOnlineStump::classify(const Mat & x,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-717354"></a>

## cv::ClfOnlineStump::classifyF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 105 · prototype

```
float cv::ClfOnlineStump::classifyF(const Mat & x,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-717355"></a>

## cv::ClfOnlineStump::classifySetF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/onlineMIL.hpp, строка 106 · prototype

```
std::vector<float> cv::ClfOnlineStump::classifySetF(const Mat & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-717356"></a>

## cv::detail::tracking::tld::tld_InitDataset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tldDataset.hpp, строка 56 · prototype

```
CV_EXPORTS cv::Rect2d cv::detail::tracking::tld::tld_InitDataset(int videoInd,const char * rootPath="TLD_dataset",int datasetInd=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717357"></a>

## cv::detail::tracking::tld::tld_getNextDatasetFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tldDataset.hpp, строка 57 · prototype

```
CV_EXPORTS cv::String cv::detail::tracking::tld::tld_getNextDatasetFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-717358"></a>

## cv::TrackerFeature::~TrackerFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 74 · prototype

```
cv::TrackerFeature::~TrackerFeature()
```

Реализация для этой записи пока не установлена.

<a id="sym-717359"></a>

## cv::TrackerFeature::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 80 · prototype

```
void cv::TrackerFeature::compute(const std::vector<Mat> & images,Mat & response)
```

Комментарий исходника

```
@brief Compute the features in the images collection
@param images The images
@param response The output response
```

<a id="sym-717360"></a>

## cv::TrackerFeature::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 95 · prototype

```
Ptr<TrackerFeature> cv::TrackerFeature::create(const String & trackerFeatureType)
```

Комментарий исходника

```
@brief Create TrackerFeature by tracker feature type
@param trackerFeatureType The TrackerFeature name

The modes available now:

-   "HAAR" -- Haar Feature-based

The modes that will be available soon:

-   "HOG" -- Histogram of Oriented Gradients features
-   "LBP" -- Local Binary Pattern features
-   "FEATURE2D" -- All types of Feature2D
```

<a id="sym-717361"></a>

## cv::TrackerFeature::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 103 · prototype

```
void cv::TrackerFeature::selection(Mat & response,int npoints)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717362"></a>

## cv::TrackerFeature::getClassName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 107 · prototype

```
String cv::TrackerFeature::getClassName() const
```

Комментарий исходника

```
@brief Get the name of the specific TrackerFeature
```

<a id="sym-717363"></a>

## cv::TrackerFeature::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 111 · prototype

```
bool cv::TrackerFeature::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717364"></a>

## cv::TrackerFeatureSet::TrackerFeatureSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 132 · prototype

```
cv::TrackerFeatureSet::TrackerFeatureSet()
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается TrackerFeatureSet(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717365"></a>

## cv::TrackerFeatureSet::~TrackerFeatureSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 134 · prototype

```
cv::TrackerFeatureSet::~TrackerFeatureSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-717366"></a>

## cv::TrackerFeatureSet::extraction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 139 · prototype

```
void cv::TrackerFeatureSet::extraction(const std::vector<Mat> & images)
```

Комментарий исходника

```
@brief Extract features from the images collection
@param images The input images
```

<a id="sym-717367"></a>

## cv::TrackerFeatureSet::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 143 · prototype

```
void cv::TrackerFeatureSet::selection()
```

Комментарий исходника

```
@brief Identify most effective features for all feature types (optional)
```

<a id="sym-717368"></a>

## cv::TrackerFeatureSet::removeOutliers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 147 · prototype

```
void cv::TrackerFeatureSet::removeOutliers()
```

Комментарий исходника

```
@brief Remove outliers for all feature types (optional)
```

<a id="sym-717369"></a>

## cv::TrackerFeatureSet::addTrackerFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 174 · prototype

```
bool cv::TrackerFeatureSet::addTrackerFeature(String trackerFeatureType)
```

Комментарий исходника

```
@brief Add TrackerFeature in the collection. Return true if TrackerFeature is added, false otherwise
@param trackerFeatureType The TrackerFeature name

The modes available now:

-   "HAAR" -- Haar Feature-based

The modes that will be available soon:

-   "HOG" -- Histogram of Oriented Gradients features
-   "LBP" -- Local Binary Pattern features
-   "FEATURE2D" -- All types of Feature2D

Example TrackerFeatureSet::addTrackerFeature : :
@code
//sample usage:

Ptr<TrackerFeature> trackerFeature = new TrackerFeatureHAAR( HAARparameters );
featureSet->addTrackerFeature( trackerFeature );

//or add CSC sampler with default parameters
//featureSet->addTrackerFeature( "HAAR" );
@endcode
@note If you use the second method, you must initialize the TrackerFeature
```

<a id="sym-717370"></a>

## cv::TrackerFeatureSet::addTrackerFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 179 · prototype

```
bool cv::TrackerFeatureSet::addTrackerFeature(Ptr<TrackerFeature> & feature)
```

Комментарий исходника

```
@overload
@param feature The TrackerFeature class
```

<a id="sym-717371"></a>

## cv::TrackerFeatureSet::getTrackerFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 183 · prototype

```
const std::vector<std::pair<String,Ptr<TrackerFeature>>> & cv::TrackerFeatureSet::getTrackerFeature() const
```

Комментарий исходника

```
@brief Get the TrackerFeature collection (TrackerFeature name, TrackerFeature pointer)
```

<a id="sym-717372"></a>

## cv::TrackerFeatureSet::getResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 189 · prototype

```
const std::vector<Mat> & cv::TrackerFeatureSet::getResponses() const
```

Комментарий исходника

```
@brief Get the responses

@note Be sure to call extraction before getResponses Example TrackerFeatureSet::getResponses : :
```

<a id="sym-717373"></a>

## cv::TrackerFeatureSet::clearResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 193 · prototype

```
void cv::TrackerFeatureSet::clearResponses()
```

Реализация для этой записи пока не установлена.

<a id="sym-717374"></a>

## cv::TrackerSamplerAlgorithm::~TrackerSamplerAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 212 · prototype

```
cv::TrackerSamplerAlgorithm::~TrackerSamplerAlgorithm()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-717375"></a>

## cv::TrackerSamplerAlgorithm::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 222 · prototype

```
Ptr<TrackerSamplerAlgorithm> cv::TrackerSamplerAlgorithm::create(const String & trackerSamplerType)
```

Комментарий исходника

```
@brief Create TrackerSamplerAlgorithm by tracker sampler type.
@param trackerSamplerType The trackerSamplerType name

The modes available now:

-   "CSC" -- Current State Center
-   "CS" -- Current State
```

<a id="sym-717376"></a>

## cv::TrackerSamplerAlgorithm::sampling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 233 · prototype

```
bool cv::TrackerSamplerAlgorithm::sampling(const Mat & image,Rect boundingBox,std::vector<Mat> & sample)
```

Комментарий исходника

```
@brief Computes the regions starting from a position in an image.

Return true if samples are computed, false otherwise

@param image The current frame
@param boundingBox The bounding box from which regions can be calculated

@param sample The computed samples @cite AAM Fig. 1 variable Sk
```

<a id="sym-717377"></a>

## cv::TrackerSamplerAlgorithm::getClassName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 237 · prototype

```
String cv::TrackerSamplerAlgorithm::getClassName() const
```

Комментарий исходника

```
@brief Get the name of the specific TrackerSamplerAlgorithm
```

<a id="sym-717378"></a>

## cv::TrackerSamplerAlgorithm::samplingImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 242 · prototype

```
bool cv::TrackerSamplerAlgorithm::samplingImpl(const Mat & image,Rect boundingBox,std::vector<Mat> & sample)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717379"></a>

## cv::TrackerSampler::TrackerSampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 265 · prototype

```
cv::TrackerSampler::TrackerSampler()
```

Комментарий исходника

```
\brief Constructor
```

<a id="sym-717380"></a>

## cv::TrackerSampler::~TrackerSampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 270 · prototype

```
cv::TrackerSampler::~TrackerSampler()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-717381"></a>

## cv::TrackerSampler::sampling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 276 · prototype

```
void cv::TrackerSampler::sampling(const Mat & image,Rect boundingBox)
```

Комментарий исходника

```
@brief Computes the regions starting from a position in an image
@param image The current frame
@param boundingBox The bounding box from which regions can be calculated
```

<a id="sym-717382"></a>

## cv::TrackerSampler::getSamplers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 280 · prototype

```
const std::vector<std::pair<String,Ptr<TrackerSamplerAlgorithm>>> & cv::TrackerSampler::getSamplers() const
```

Комментарий исходника

```
@brief Return the collection of the TrackerSamplerAlgorithm
```

<a id="sym-717383"></a>

## cv::TrackerSampler::getSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 284 · prototype

```
const std::vector<Mat> & cv::TrackerSampler::getSamples() const
```

Комментарий исходника

```
@brief Return the samples from all TrackerSamplerAlgorithm, @cite AAM Fig. 1 variable Sk
```

<a id="sym-717384"></a>

## cv::TrackerSampler::addTrackerSamplerAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 307 · prototype

```
bool cv::TrackerSampler::addTrackerSamplerAlgorithm(String trackerSamplerAlgorithmType)
```

Комментарий исходника

```
@brief Add TrackerSamplerAlgorithm in the collection. Return true if sampler is added, false otherwise
@param trackerSamplerAlgorithmType The TrackerSamplerAlgorithm name

The modes available now:
-   "CSC" -- Current State Center
-   "CS" -- Current State
-   "PF" -- Particle Filtering

Example TrackerSamplerAlgorithm::addTrackerSamplerAlgorithm : :
@code
TrackerSamplerCSC::Params CSCparameters;
Ptr<TrackerSamplerAlgorithm> CSCSampler = new TrackerSamplerCSC( CSCparameters );

if( !sampler->addTrackerSamplerAlgorithm( CSCSampler ) )
return false;

//or add CSC sampler with default parameters
//sampler->addTrackerSamplerAlgorithm( "CSC" );
@endcode
@note If you use the second method, you must initialize the TrackerSamplerAlgorithm
```

<a id="sym-717385"></a>

## cv::TrackerSampler::addTrackerSamplerAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 312 · prototype

```
bool cv::TrackerSampler::addTrackerSamplerAlgorithm(Ptr<TrackerSamplerAlgorithm> & sampler)
```

Комментарий исходника

```
@overload
@param sampler The TrackerSamplerAlgorithm
```

<a id="sym-717386"></a>

## cv::TrackerSampler::clearSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 319 · prototype

```
void cv::TrackerSampler::clearSamples()
```

Реализация для этой записи пока не установлена.

<a id="sym-717387"></a>

## cv::TrackerTargetState::~TrackerTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 334 · function

```
cv::TrackerTargetState::~TrackerTargetState()
```

AST · строки 334–336

```
335 Пустое тело функции.
```

<a id="sym-717388"></a>

## cv::TrackerTargetState::getTargetPosition

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 342 · prototype

```
Point2f cv::TrackerTargetState::getTargetPosition() const
```

Комментарий исходника

```
\brief Get the position
\return The position
```

<a id="sym-717389"></a>

## cv::TrackerTargetState::setTargetPosition

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 348 · prototype

```
void cv::TrackerTargetState::setTargetPosition(const Point2f & position)
```

Комментарий исходника

```
\brief Set the position
\param position The position
```

<a id="sym-717390"></a>

## cv::TrackerTargetState::getTargetWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 353 · prototype

```
int cv::TrackerTargetState::getTargetWidth() const
```

Комментарий исходника

```
\brief Get the width of the target
\return The width of the target
```

<a id="sym-717391"></a>

## cv::TrackerTargetState::setTargetWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 359 · prototype

```
void cv::TrackerTargetState::setTargetWidth(int width)
```

Комментарий исходника

```
\brief Set the width of the target
\param width The width of the target
```

<a id="sym-717392"></a>

## cv::TrackerTargetState::getTargetHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 364 · prototype

```
int cv::TrackerTargetState::getTargetHeight() const
```

Комментарий исходника

```
\brief Get the height of the target
\return The height of the target
```

<a id="sym-717393"></a>

## cv::TrackerTargetState::setTargetHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 370 · prototype

```
void cv::TrackerTargetState::setTargetHeight(int height)
```

Комментарий исходника

```
\brief Set the height of the target
\param height The height of the target
```

<a id="sym-717394"></a>

## cv::TrackerStateEstimator::~TrackerStateEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 403 · prototype

```
cv::TrackerStateEstimator::~TrackerStateEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-717395"></a>

## cv::TrackerStateEstimator::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 408 · prototype

```
Ptr<TrackerTargetState> cv::TrackerStateEstimator::estimate(const std::vector<ConfidenceMap> & confidenceMaps)
```

Комментарий исходника

```
@brief Estimate the most likely target state, return the estimated state
@param confidenceMaps The overall appearance model as a list of :cConfidenceMap
```

<a id="sym-717396"></a>

## cv::TrackerStateEstimator::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 413 · prototype

```
void cv::TrackerStateEstimator::update(std::vector<ConfidenceMap> & confidenceMaps)
```

Комментарий исходника

```
@brief Update the ConfidenceMap with the scores
@param confidenceMaps The overall appearance model as a list of :cConfidenceMap
```

<a id="sym-717397"></a>

## cv::TrackerStateEstimator::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 426 · prototype

```
Ptr<TrackerStateEstimator> cv::TrackerStateEstimator::create(const String & trackeStateEstimatorType)
```

Комментарий исходника

```
@brief Create TrackerStateEstimator by tracker state estimator type
@param trackeStateEstimatorType The TrackerStateEstimator name

The modes available now:

-   "BOOSTING" -- Boosting-based discriminative appearance models. See @cite AMVOT section 4.4

The modes available soon:

-   "SVM" -- SVM-based discriminative appearance models. See @cite AMVOT section 4.5
```

<a id="sym-717398"></a>

## cv::TrackerStateEstimator::getClassName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 430 · prototype

```
String cv::TrackerStateEstimator::getClassName() const
```

Комментарий исходника

```
@brief Get the name of the specific TrackerStateEstimator
```

<a id="sym-717399"></a>

## cv::TrackerStateEstimator::estimateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 434 · prototype

```
Ptr<TrackerTargetState> cv::TrackerStateEstimator::estimateImpl(const std::vector<ConfidenceMap> & confidenceMaps)
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717400"></a>

## cv::TrackerStateEstimator::updateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 435 · prototype

```
void cv::TrackerStateEstimator::updateImpl(std::vector<ConfidenceMap> & confidenceMaps)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717401"></a>

## cv::TrackerModel::TrackerModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 453 · prototype

```
cv::TrackerModel::TrackerModel()
```

Комментарий исходника

```
\brief Constructor
```

<a id="sym-717402"></a>

## cv::TrackerModel::~TrackerModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 458 · prototype

```
cv::TrackerModel::~TrackerModel()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-717403"></a>

## cv::TrackerModel::setTrackerStateEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 464 · prototype

```
bool cv::TrackerModel::setTrackerStateEstimator(Ptr<TrackerStateEstimator> trackerStateEstimator)
```

Комментарий исходника

```
@brief Set TrackerEstimator, return true if the tracker state estimator is added, false otherwise
@param trackerStateEstimator The TrackerStateEstimator
@note You can add only one TrackerStateEstimator
```

<a id="sym-717404"></a>

## cv::TrackerModel::modelEstimation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 471 · prototype

```
void cv::TrackerModel::modelEstimation(const std::vector<Mat> & responses)
```

Комментарий исходника

```
@brief Estimate the most likely target location

@cite AAM ME, Model Estimation table I
@param responses Features extracted from TrackerFeatureSet
```

<a id="sym-717405"></a>

## cv::TrackerModel::modelUpdate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 477 · prototype

```
void cv::TrackerModel::modelUpdate()
```

Комментарий исходника

```
@brief Update the model

@cite AAM MU, Model Update table I
```

<a id="sym-717406"></a>

## cv::TrackerModel::runStateEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 481 · prototype

```
bool cv::TrackerModel::runStateEstimator()
```

Комментарий исходника

```
@brief Run the TrackerStateEstimator, return true if is possible to estimate a new state, false otherwise
```

<a id="sym-717407"></a>

## cv::TrackerModel::setLastTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 486 · prototype

```
void cv::TrackerModel::setLastTargetState(const Ptr<TrackerTargetState> & lastTargetState)
```

Комментарий исходника

```
@brief Set the current TrackerTargetState in the Trajectory
@param lastTargetState The current TrackerTargetState
```

<a id="sym-717408"></a>

## cv::TrackerModel::getLastTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 490 · prototype

```
Ptr<TrackerTargetState> cv::TrackerModel::getLastTargetState() const
```

Комментарий исходника

```
@brief Get the last TrackerTargetState from Trajectory
```

<a id="sym-717409"></a>

## cv::TrackerModel::getConfidenceMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 494 · prototype

```
const std::vector<ConfidenceMap> & cv::TrackerModel::getConfidenceMaps() const
```

Комментарий исходника

```
@brief Get the list of the ConfidenceMap
```

<a id="sym-717410"></a>

## cv::TrackerModel::getLastConfidenceMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 498 · prototype

```
const ConfidenceMap & cv::TrackerModel::getLastConfidenceMap() const
```

Комментарий исходника

```
@brief Get the last ConfidenceMap for the current frame
```

<a id="sym-717411"></a>

## cv::TrackerModel::getTrackerStateEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 502 · prototype

```
Ptr<TrackerStateEstimator> cv::TrackerModel::getTrackerStateEstimator() const
```

Комментарий исходника

```
@brief Get the TrackerStateEstimator
```

<a id="sym-717412"></a>

## cv::TrackerModel::clearCurrentConfidenceMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 506 · prototype

```
void cv::TrackerModel::clearCurrentConfidenceMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-717413"></a>

## cv::TrackerModel::modelEstimationImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 515 · prototype

```
void cv::TrackerModel::modelEstimationImpl(const std::vector<Mat> & responses)
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717414"></a>

## cv::TrackerModel::modelUpdateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 516 · prototype

```
void cv::TrackerModel::modelUpdateImpl()
```

Явное объявление · строки 516–516

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717415"></a>

## cv::Tracker::~Tracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 528 · prototype

```
cv::Tracker::~Tracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-717416"></a>

## cv::Tracker::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 536 · prototype

```
CV_WRAP bool cv::Tracker::init(InputArray image,const Rect2d & boundingBox)
```

Комментарий исходника

```
@brief Initialize the tracker with a know bounding box that surrounding the target
@param image The initial frame
@param boundingBox The initial boundig box

@return True if initialization went succesfully, false otherwise
```

<a id="sym-717417"></a>

## cv::Tracker::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 547 · prototype

```
CV_WRAP bool cv::Tracker::update(InputArray image,CV_OUT Rect2d & boundingBox)
```

Комментарий исходника

```
@brief Update the tracker, find the new most likely bounding box for the target
@param image The current frame
@param boundingBox The boundig box that represent the new target location, if true was returned, not
modified otherwise

@return True means that target was located and false means that tracker cannot locate target in
current frame. Note, that latter *does not* imply that tracker has failed, maybe target is indeed
missing from the frame (say, out of sight)
```

<a id="sym-717418"></a>

## cv::Tracker::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 549 · prototype

```
void cv::Tracker::read(const FileNode & fn)
```

Явное объявление · строки 549–549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717419"></a>

## cv::Tracker::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 550 · prototype

```
void cv::Tracker::write(FileStorage & fs) const
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717420"></a>

## cv::Tracker::initImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 554 · prototype

```
bool cv::Tracker::initImpl(const Mat & image,const Rect2d & boundingBox)
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717421"></a>

## cv::Tracker::updateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 555 · prototype

```
bool cv::Tracker::updateImpl(const Mat & image,Rect2d & boundingBox)
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717422"></a>

## cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::TrackerMILTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 588 · prototype

```
cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::TrackerMILTargetState(const Point2f & position,int width,int height,bool foreground,const Mat & features)
```

Комментарий исходника

```
\brief Constructor
\param position Top left corner of the bounding box
\param width Width of the bounding box
\param height Height of the bounding box
\param foreground label for target or background
\param features features extracted
```

<a id="sym-717423"></a>

## cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::~TrackerMILTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 593 · function

```
cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::~TrackerMILTargetState()
```

AST · строки 593–595

```
594 Пустое тело функции.
```

<a id="sym-717424"></a>

## cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::setTargetFg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 601 · prototype

```
void cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::setTargetFg(bool foreground)
```

Комментарий исходника

```
@brief Set label: true for target foreground, false for background
@param foreground Label for background/foreground
```

<a id="sym-717425"></a>

## cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::setFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 605 · prototype

```
void cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::setFeatures(const Mat & features)
```

Комментарий исходника

```
@brief Set the features extracted from TrackerFeatureSet
@param features The features extracted
```

<a id="sym-717426"></a>

## cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::isTargetFg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 608 · prototype

```
bool cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::isTargetFg() const
```

Комментарий исходника

```
@brief Get the label. Return true for target foreground, false for background
```

<a id="sym-717427"></a>

## cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::getFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 611 · prototype

```
Mat cv::TrackerStateEstimatorMILBoosting::TrackerMILTargetState::getFeatures() const
```

Комментарий исходника

```
@brief Get the features extracted
```

<a id="sym-717428"></a>

## cv::TrackerStateEstimatorMILBoosting::TrackerStateEstimatorMILBoosting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 621 · prototype

```
cv::TrackerStateEstimatorMILBoosting::TrackerStateEstimatorMILBoosting(int nFeatures=250)
```

Комментарий исходника

```
@brief Constructor
@param nFeatures Number of features for each sample
```

<a id="sym-717429"></a>

## cv::TrackerStateEstimatorMILBoosting::~TrackerStateEstimatorMILBoosting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 622 · prototype

```
cv::TrackerStateEstimatorMILBoosting::~TrackerStateEstimatorMILBoosting()
```

Реализация для этой записи пока не установлена.

<a id="sym-717430"></a>

## cv::TrackerStateEstimatorMILBoosting::setCurrentConfidenceMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 627 · prototype

```
void cv::TrackerStateEstimatorMILBoosting::setCurrentConfidenceMap(ConfidenceMap & confidenceMap)
```

Комментарий исходника

```
@brief Set the current confidenceMap
@param confidenceMap The current :cConfidenceMap
```

<a id="sym-717431"></a>

## cv::TrackerStateEstimatorMILBoosting::estimateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 630 · prototype

```
Ptr<TrackerTargetState> cv::TrackerStateEstimatorMILBoosting::estimateImpl(const std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717432"></a>

## cv::TrackerStateEstimatorMILBoosting::updateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 631 · prototype

```
void cv::TrackerStateEstimatorMILBoosting::updateImpl(std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717433"></a>

## cv::TrackerStateEstimatorMILBoosting::max_idx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 634 · prototype

```
uint cv::TrackerStateEstimatorMILBoosting::max_idx(const std::vector<float> & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-717434"></a>

## cv::TrackerStateEstimatorMILBoosting::prepareData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 635 · prototype

```
void cv::TrackerStateEstimatorMILBoosting::prepareData(const ConfidenceMap & confidenceMap,Mat & positive,Mat & negative)
```

Реализация для этой записи пока не установлена.

<a id="sym-717435"></a>

## cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::TrackerAdaBoostingTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 663 · prototype

```
cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::TrackerAdaBoostingTargetState(const Point2f & position,int width,int height,bool foreground,const Mat & responses)
```

Комментарий исходника

```
\brief Constructor
\param position Top left corner of the bounding box
\param width Width of the bounding box
\param height Height of the bounding box
\param foreground label for target or background
\param responses list of features
```

<a id="sym-717436"></a>

## cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::~TrackerAdaBoostingTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 668 · function

```
cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::~TrackerAdaBoostingTargetState()
```

AST · строки 668–670

```
669 Пустое тело функции.
```

<a id="sym-717437"></a>

## cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::setTargetResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 676 · prototype

```
void cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::setTargetResponses(const Mat & responses)
```

Комментарий исходника

```
@brief Set the features extracted from TrackerFeatureSet
@param responses The features extracted
```

<a id="sym-717438"></a>

## cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::setTargetFg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 680 · prototype

```
void cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::setTargetFg(bool foreground)
```

Комментарий исходника

```
@brief Set label: true for target foreground, false for background
@param foreground Label for background/foreground
```

<a id="sym-717439"></a>

## cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::getTargetResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 683 · prototype

```
Mat cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::getTargetResponses() const
```

Комментарий исходника

```
@brief Get the features extracted
```

<a id="sym-717440"></a>

## cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::isTargetFg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 686 · prototype

```
bool cv::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::isTargetFg() const
```

Комментарий исходника

```
@brief Get the label. Return true for target foreground, false for background
```

<a id="sym-717441"></a>

## cv::TrackerStateEstimatorAdaBoosting::TrackerStateEstimatorAdaBoosting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 701 · prototype

```
cv::TrackerStateEstimatorAdaBoosting::TrackerStateEstimatorAdaBoosting(int numClassifer,int initIterations,int nFeatures,Size patchSize,const Rect & ROI)
```

Комментарий исходника

```
@brief Constructor
@param numClassifer Number of base classifiers
@param initIterations Number of iterations in the initialization
@param nFeatures Number of features/weak classifiers
@param patchSize tracking rect
@param ROI initial ROI
```

<a id="sym-717442"></a>

## cv::TrackerStateEstimatorAdaBoosting::~TrackerStateEstimatorAdaBoosting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 706 · prototype

```
cv::TrackerStateEstimatorAdaBoosting::~TrackerStateEstimatorAdaBoosting()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-717443"></a>

## cv::TrackerStateEstimatorAdaBoosting::getSampleROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 710 · prototype

```
Rect cv::TrackerStateEstimatorAdaBoosting::getSampleROI() const
```

Комментарий исходника

```
@brief Get the sampling ROI
```

<a id="sym-717444"></a>

## cv::TrackerStateEstimatorAdaBoosting::setSampleROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 715 · prototype

```
void cv::TrackerStateEstimatorAdaBoosting::setSampleROI(const Rect & ROI)
```

Комментарий исходника

```
@brief Set the sampling ROI
@param ROI the sampling ROI
```

<a id="sym-717445"></a>

## cv::TrackerStateEstimatorAdaBoosting::setCurrentConfidenceMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 720 · prototype

```
void cv::TrackerStateEstimatorAdaBoosting::setCurrentConfidenceMap(ConfidenceMap & confidenceMap)
```

Комментарий исходника

```
@brief Set the current confidenceMap
@param confidenceMap The current :cConfidenceMap
```

<a id="sym-717446"></a>

## cv::TrackerStateEstimatorAdaBoosting::computeSelectedWeakClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 724 · prototype

```
std::vector<int> cv::TrackerStateEstimatorAdaBoosting::computeSelectedWeakClassifier()
```

Комментарий исходника

```
@brief Get the list of the selected weak classifiers for the classification step
```

<a id="sym-717447"></a>

## cv::TrackerStateEstimatorAdaBoosting::computeReplacedClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 728 · prototype

```
std::vector<int> cv::TrackerStateEstimatorAdaBoosting::computeReplacedClassifier()
```

Комментарий исходника

```
@brief Get the list of the weak classifiers that should be replaced
```

<a id="sym-717448"></a>

## cv::TrackerStateEstimatorAdaBoosting::computeSwappedClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 732 · prototype

```
std::vector<int> cv::TrackerStateEstimatorAdaBoosting::computeSwappedClassifier()
```

Комментарий исходника

```
@brief Get the list of the weak classifiers that replace those to be replaced
```

<a id="sym-717449"></a>

## cv::TrackerStateEstimatorAdaBoosting::estimateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 735 · prototype

```
Ptr<TrackerTargetState> cv::TrackerStateEstimatorAdaBoosting::estimateImpl(const std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717450"></a>

## cv::TrackerStateEstimatorAdaBoosting::updateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 736 · prototype

```
void cv::TrackerStateEstimatorAdaBoosting::updateImpl(std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717451"></a>

## cv::TrackerStateEstimatorSVM::TrackerStateEstimatorSVM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 759 · prototype

```
cv::TrackerStateEstimatorSVM::TrackerStateEstimatorSVM()
```

Вхождение вызова · строки 759–759

```
759 В теле другой функции вызывается TrackerStateEstimatorSVM(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717452"></a>

## cv::TrackerStateEstimatorSVM::~TrackerStateEstimatorSVM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 760 · prototype

```
cv::TrackerStateEstimatorSVM::~TrackerStateEstimatorSVM()
```

Реализация для этой записи пока не установлена.

<a id="sym-717453"></a>

## cv::TrackerStateEstimatorSVM::estimateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 763 · prototype

```
Ptr<TrackerTargetState> cv::TrackerStateEstimatorSVM::estimateImpl(const std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717454"></a>

## cv::TrackerStateEstimatorSVM::updateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 764 · prototype

```
void cv::TrackerStateEstimatorSVM::updateImpl(std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717455"></a>

## cv::TrackerSamplerCSC::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 785 · prototype

```
cv::TrackerSamplerCSC::Params::Params()
```

Вхождение вызова · строки 785–785

```
785 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717456"></a>

## cv::TrackerSamplerCSC::TrackerSamplerCSC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 797 · prototype

```
cv::TrackerSamplerCSC::TrackerSamplerCSC(const TrackerSamplerCSC::Params & parameters=TrackerSamplerCSC::Params ())
```

Комментарий исходника

```
@brief Constructor
@param parameters TrackerSamplerCSC parameters TrackerSamplerCSC::Params
```

<a id="sym-717457"></a>

## cv::TrackerSamplerCSC::setMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 810 · prototype

```
void cv::TrackerSamplerCSC::setMode(int samplingMode)
```

Комментарий исходника

```
@brief Set the sampling mode of TrackerSamplerCSC
@param samplingMode The sampling mode

The modes are:

-   "MODE_INIT_POS = 1" -- for the positive sampling in initialization step
-   "MODE_INIT_NEG = 2" -- for the negative sampling in initialization step
-   "MODE_TRACK_POS = 3" -- for the positive sampling in update step
-   "MODE_TRACK_NEG = 4" -- for the negative sampling in update step
-   "MODE_DETECT = 5" -- for the sampling in detection step
```

<a id="sym-717458"></a>

## cv::TrackerSamplerCSC::~TrackerSamplerCSC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 812 · prototype

```
cv::TrackerSamplerCSC::~TrackerSamplerCSC()
```

Реализация для этой записи пока не установлена.

<a id="sym-717459"></a>

## cv::TrackerSamplerCSC::samplingImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 816 · prototype

```
bool cv::TrackerSamplerCSC::samplingImpl(const Mat & image,Rect boundingBox,std::vector<Mat> & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-717460"></a>

## cv::TrackerSamplerCSC::sampleImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 824 · prototype

```
std::vector<Mat> cv::TrackerSamplerCSC::sampleImage(const Mat & img,int x,int y,int w,int h,float inrad,float outrad=0,int maxnum=1000000)
```

Реализация для этой записи пока не установлена.

<a id="sym-717461"></a>

## cv::TrackerSamplerCS::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 841 · prototype

```
cv::TrackerSamplerCS::Params::Params()
```

Вхождение вызова · строки 841–841

```
841 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717462"></a>

## cv::TrackerSamplerCS::TrackerSamplerCS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 848 · prototype

```
cv::TrackerSamplerCS::TrackerSamplerCS(const TrackerSamplerCS::Params & parameters=TrackerSamplerCS::Params ())
```

Комментарий исходника

```
@brief Constructor
@param parameters TrackerSamplerCS parameters TrackerSamplerCS::Params
```

<a id="sym-717463"></a>

## cv::TrackerSamplerCS::setMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 859 · prototype

```
void cv::TrackerSamplerCS::setMode(int samplingMode)
```

Комментарий исходника

```
@brief Set the sampling mode of TrackerSamplerCS
@param samplingMode The sampling mode

The modes are:

-   "MODE_POSITIVE = 1" -- for the positive sampling
-   "MODE_NEGATIVE = 2" -- for the negative sampling
-   "MODE_CLASSIFY = 3" -- for the sampling in classification step
```

<a id="sym-717464"></a>

## cv::TrackerSamplerCS::~TrackerSamplerCS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 861 · prototype

```
cv::TrackerSamplerCS::~TrackerSamplerCS()
```

Реализация для этой записи пока не установлена.

<a id="sym-717465"></a>

## cv::TrackerSamplerCS::samplingImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 863 · prototype

```
bool cv::TrackerSamplerCS::samplingImpl(const Mat & image,Rect boundingBox,std::vector<Mat> & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-717466"></a>

## cv::TrackerSamplerCS::getROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 864 · prototype

```
Rect cv::TrackerSamplerCS::getROI() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717467"></a>

## cv::TrackerSamplerCS::getTrackingROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 866 · prototype

```
Rect cv::TrackerSamplerCS::getTrackingROI(float searchFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-717468"></a>

## cv::TrackerSamplerCS::RectMultiply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 867 · prototype

```
Rect cv::TrackerSamplerCS::RectMultiply(const Rect & rect,float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-717469"></a>

## cv::TrackerSamplerCS::patchesRegularScan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 868 · prototype

```
std::vector<Mat> cv::TrackerSamplerCS::patchesRegularScan(const Mat & image,Rect trackingROI,Size patchSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-717470"></a>

## cv::TrackerSamplerCS::setCheckedROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 869 · prototype

```
void cv::TrackerSamplerCS::setCheckedROI(Rect imageROI)
```

Реализация для этой записи пока не установлена.

<a id="sym-717471"></a>

## cv::TrackerSamplerPF::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 905 · prototype

```
cv::TrackerSamplerPF::Params::Params()
```

Вхождение вызова · строки 905–905

```
905 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717472"></a>

## cv::TrackerSamplerPF::TrackerSamplerPF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 917 · prototype

```
cv::TrackerSamplerPF::TrackerSamplerPF(const Mat & chosenRect,const TrackerSamplerPF::Params & parameters=TrackerSamplerPF::Params ())
```

Комментарий исходника

```
@brief Constructor
@param chosenRect Initial rectangle, that is supposed to contain target we'd like to track.
@param parameters
```

<a id="sym-717473"></a>

## cv::TrackerSamplerPF::samplingImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 919 · prototype

```
bool cv::TrackerSamplerPF::samplingImpl(const Mat & image,Rect boundingBox,std::vector<Mat> & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-717474"></a>

## cv::TrackerFeatureFeature2d::TrackerFeatureFeature2d

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 940 · prototype

```
cv::TrackerFeatureFeature2d::TrackerFeatureFeature2d(String detectorType,String descriptorType)
```

Комментарий исходника

```
\brief Constructor
\param detectorType string of FeatureDetector
\param descriptorType string of DescriptorExtractor
```

<a id="sym-717475"></a>

## cv::TrackerFeatureFeature2d::~TrackerFeatureFeature2d

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 942 · prototype

```
cv::TrackerFeatureFeature2d::~TrackerFeatureFeature2d()
```

Реализация для этой записи пока не установлена.

<a id="sym-717476"></a>

## cv::TrackerFeatureFeature2d::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 944 · prototype

```
void cv::TrackerFeatureFeature2d::selection(Mat & response,int npoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-717477"></a>

## cv::TrackerFeatureFeature2d::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 948 · prototype

```
bool cv::TrackerFeatureFeature2d::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-717478"></a>

## cv::TrackerFeatureHOG::TrackerFeatureHOG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 962 · prototype

```
cv::TrackerFeatureHOG::TrackerFeatureHOG()
```

Вхождение вызова · строки 962–962

```
962 В теле другой функции вызывается TrackerFeatureHOG(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717479"></a>

## cv::TrackerFeatureHOG::~TrackerFeatureHOG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 964 · prototype

```
cv::TrackerFeatureHOG::~TrackerFeatureHOG()
```

Реализация для этой записи пока не установлена.

<a id="sym-717480"></a>

## cv::TrackerFeatureHOG::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 966 · prototype

```
void cv::TrackerFeatureHOG::selection(Mat & response,int npoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-717481"></a>

## cv::TrackerFeatureHOG::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 970 · prototype

```
bool cv::TrackerFeatureHOG::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-717482"></a>

## cv::TrackerFeatureHAAR::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 982 · prototype

```
cv::TrackerFeatureHAAR::Params::Params()
```

Вхождение вызова · строки 982–982

```
982 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717483"></a>

## cv::TrackerFeatureHAAR::TrackerFeatureHAAR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 991 · prototype

```
cv::TrackerFeatureHAAR::TrackerFeatureHAAR(const TrackerFeatureHAAR::Params & parameters=TrackerFeatureHAAR::Params ())
```

Комментарий исходника

```
@brief Constructor
@param parameters TrackerFeatureHAAR parameters TrackerFeatureHAAR::Params
```

<a id="sym-717484"></a>

## cv::TrackerFeatureHAAR::~TrackerFeatureHAAR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 993 · prototype

```
cv::TrackerFeatureHAAR::~TrackerFeatureHAAR()
```

Реализация для этой записи пока не установлена.

<a id="sym-717485"></a>

## cv::TrackerFeatureHAAR::extractSelected

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1000 · prototype

```
bool cv::TrackerFeatureHAAR::extractSelected(const std::vector<int> selFeatures,const std::vector<Mat> & images,Mat & response)
```

Комментарий исходника

```
@brief Compute the features only for the selected indices in the images collection
@param selFeatures indices of selected features
@param images The images
@param response Collection of response for the specific TrackerFeature
```

<a id="sym-717486"></a>

## cv::TrackerFeatureHAAR::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1008 · prototype

```
void cv::TrackerFeatureHAAR::selection(Mat & response,int npoints)
```

Комментарий исходника

```
@brief Identify most effective features
@param response Collection of response for the specific TrackerFeature
@param npoints Max number of features

@note This method modifies the response parameter
```

<a id="sym-717487"></a>

## cv::TrackerFeatureHAAR::swapFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1014 · prototype

```
bool cv::TrackerFeatureHAAR::swapFeature(int source,int target)
```

Комментарий исходника

```
@brief Swap the feature in position source with the feature in position target
@param source The source position
@param target The target position
```

<a id="sym-717488"></a>

## cv::TrackerFeatureHAAR::swapFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1020 · prototype

```
bool cv::TrackerFeatureHAAR::swapFeature(int id,CvHaarEvaluator::FeatureHaar & feature)
```

Комментарий исходника

```
@brief   Swap the feature in position id with the feature input
@param id The position
@param feature The feature
```

<a id="sym-717489"></a>

## cv::TrackerFeatureHAAR::getFeatureAt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1025 · prototype

```
CvHaarEvaluator::FeatureHaar & cv::TrackerFeatureHAAR::getFeatureAt(int id)
```

Комментарий исходника

```
@brief Get the feature in position id
@param id The position
```

<a id="sym-717490"></a>

## cv::TrackerFeatureHAAR::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1028 · prototype

```
bool cv::TrackerFeatureHAAR::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-717491"></a>

## cv::TrackerFeatureLBP::TrackerFeatureLBP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1043 · prototype

```
cv::TrackerFeatureLBP::TrackerFeatureLBP()
```

Вхождение вызова · строки 1043–1043

```
1043 В теле другой функции вызывается TrackerFeatureLBP(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717492"></a>

## cv::TrackerFeatureLBP::~TrackerFeatureLBP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1045 · prototype

```
cv::TrackerFeatureLBP::~TrackerFeatureLBP()
```

Реализация для этой записи пока не установлена.

<a id="sym-717493"></a>

## cv::TrackerFeatureLBP::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1047 · prototype

```
void cv::TrackerFeatureLBP::selection(Mat & response,int npoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-717494"></a>

## cv::TrackerFeatureLBP::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1051 · prototype

```
bool cv::TrackerFeatureLBP::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-717495"></a>

## cv::TrackerMIL::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1070 · prototype

```
cv::TrackerMIL::Params::Params()
```

Вхождение вызова · строки 1070–1070

```
1070 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717496"></a>

## cv::TrackerMIL::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1080 · prototype

```
void cv::TrackerMIL::Params::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-717497"></a>

## cv::TrackerMIL::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1081 · prototype

```
void cv::TrackerMIL::Params::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717498"></a>

## cv::TrackerMIL::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1087 · prototype

```
Ptr<TrackerMIL> cv::TrackerMIL::create(const TrackerMIL::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters MIL parameters TrackerMIL::Params
```

<a id="sym-717499"></a>

## cv::TrackerMIL::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1089 · prototype

```
CV_WRAP Ptr<TrackerMIL> cv::TrackerMIL::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717500"></a>

## cv::TrackerMIL::~TrackerMIL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1091 · function

```
cv::TrackerMIL::~TrackerMIL()
```

AST · строки 1091–1091

```
1091 Пустое тело функции.
```

<a id="sym-717501"></a>

## cv::TrackerBoosting::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1104 · prototype

```
cv::TrackerBoosting::Params::Params()
```

Вхождение вызова · строки 1104–1104

```
1104 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717502"></a>

## cv::TrackerBoosting::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1113 · prototype

```
void cv::TrackerBoosting::Params::read(const FileNode & fn)
```

Комментарий исходника

```
\brief Read parameters from file
```

<a id="sym-717503"></a>

## cv::TrackerBoosting::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1118 · prototype

```
void cv::TrackerBoosting::Params::write(FileStorage & fs) const
```

Комментарий исходника

```
\brief Write parameters in a file
```

<a id="sym-717504"></a>

## cv::TrackerBoosting::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1124 · prototype

```
Ptr<TrackerBoosting> cv::TrackerBoosting::create(const TrackerBoosting::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters BOOSTING parameters TrackerBoosting::Params
```

<a id="sym-717505"></a>

## cv::TrackerBoosting::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1126 · prototype

```
CV_WRAP Ptr<TrackerBoosting> cv::TrackerBoosting::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717506"></a>

## cv::TrackerBoosting::~TrackerBoosting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1128 · function

```
cv::TrackerBoosting::~TrackerBoosting()
```

AST · строки 1128–1128

```
1128 Пустое тело функции.
```

<a id="sym-717507"></a>

## cv::TrackerMedianFlow::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1146 · prototype

```
cv::TrackerMedianFlow::Params::Params()
```

Вхождение вызова · строки 1146–1146

```
1146 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717508"></a>

## cv::TrackerMedianFlow::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1156 · prototype

```
void cv::TrackerMedianFlow::Params::read(const FileNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-717509"></a>

## cv::TrackerMedianFlow::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1157 · prototype

```
void cv::TrackerMedianFlow::Params::write(FileStorage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717510"></a>

## cv::TrackerMedianFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1163 · prototype

```
Ptr<TrackerMedianFlow> cv::TrackerMedianFlow::create(const TrackerMedianFlow::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters Median Flow parameters TrackerMedianFlow::Params
```

<a id="sym-717511"></a>

## cv::TrackerMedianFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1165 · prototype

```
CV_WRAP Ptr<TrackerMedianFlow> cv::TrackerMedianFlow::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717512"></a>

## cv::TrackerMedianFlow::~TrackerMedianFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1167 · function

```
cv::TrackerMedianFlow::~TrackerMedianFlow()
```

AST · строки 1167–1167

```
1167 Пустое тело функции.
```

<a id="sym-717513"></a>

## cv::TrackerTLD::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1186 · prototype

```
cv::TrackerTLD::Params::Params()
```

Вхождение вызова · строки 1186–1186

```
1186 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717514"></a>

## cv::TrackerTLD::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1187 · prototype

```
void cv::TrackerTLD::Params::read(const FileNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-717515"></a>

## cv::TrackerTLD::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1188 · prototype

```
void cv::TrackerTLD::Params::write(FileStorage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717516"></a>

## cv::TrackerTLD::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1194 · prototype

```
Ptr<TrackerTLD> cv::TrackerTLD::create(const TrackerTLD::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters TLD parameters TrackerTLD::Params
```

<a id="sym-717517"></a>

## cv::TrackerTLD::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1196 · prototype

```
CV_WRAP Ptr<TrackerTLD> cv::TrackerTLD::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717518"></a>

## cv::TrackerTLD::~TrackerTLD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1198 · function

```
cv::TrackerTLD::~TrackerTLD()
```

AST · строки 1198–1198

```
1198 Пустое тело функции.
```

<a id="sym-717519"></a>

## cv::TrackerKCF::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1227 · prototype

```
cv::TrackerKCF::Params::Params()
```

Комментарий исходника

```
\brief Constructor
```

<a id="sym-717520"></a>

## cv::TrackerKCF::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1232 · prototype

```
void cv::TrackerKCF::Params::read(const FileNode &)
```

Комментарий исходника

```
\brief Read parameters from file, currently unused
```

<a id="sym-717521"></a>

## cv::TrackerKCF::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1237 · prototype

```
void cv::TrackerKCF::Params::write(FileStorage &) const
```

Комментарий исходника

```
\brief Read parameters from file, currently unused
```

<a id="sym-717522"></a>

## cv::TrackerKCF::setFeatureExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1255 · prototype

```
void cv::TrackerKCF::setFeatureExtractor(void (*)(const Mat,const Rect,Mat &),bool pca_func=false)
```

Явное объявление · строки 1255–1255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717523"></a>

## cv::TrackerKCF::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1260 · prototype

```
Ptr<TrackerKCF> cv::TrackerKCF::create(const TrackerKCF::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters KCF parameters TrackerKCF::Params
```

<a id="sym-717524"></a>

## cv::TrackerKCF::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1262 · prototype

```
CV_WRAP Ptr<TrackerKCF> cv::TrackerKCF::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717525"></a>

## cv::TrackerKCF::~TrackerKCF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1264 · function

```
cv::TrackerKCF::~TrackerKCF()
```

AST · строки 1264–1264

```
1264 Пустое тело функции.
```

<a id="sym-717526"></a>

## cv::TrackerGOTURN::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1285 · prototype

```
cv::TrackerGOTURN::Params::Params()
```

Вхождение вызова · строки 1285–1285

```
1285 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717527"></a>

## cv::TrackerGOTURN::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1286 · prototype

```
void cv::TrackerGOTURN::Params::read(const FileNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-717528"></a>

## cv::TrackerGOTURN::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1287 · prototype

```
void cv::TrackerGOTURN::Params::write(FileStorage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717529"></a>

## cv::TrackerGOTURN::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1293 · prototype

```
Ptr<TrackerGOTURN> cv::TrackerGOTURN::create(const TrackerGOTURN::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters GOTURN parameters TrackerGOTURN::Params
```

<a id="sym-717530"></a>

## cv::TrackerGOTURN::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1295 · prototype

```
CV_WRAP Ptr<TrackerGOTURN> cv::TrackerGOTURN::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717531"></a>

## cv::TrackerGOTURN::~TrackerGOTURN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1297 · function

```
cv::TrackerGOTURN::~TrackerGOTURN()
```

AST · строки 1297–1297

```
1297 Пустое тело функции.
```

<a id="sym-717532"></a>

## cv::MultiTracker::MultiTracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1312 · prototype

```
CV_WRAP cv::MultiTracker::MultiTracker()
```

Комментарий исходника

```
\brief Constructor.
```

<a id="sym-717533"></a>

## cv::MultiTracker::~MultiTracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1317 · prototype

```
cv::MultiTracker::~MultiTracker()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-717534"></a>

## cv::MultiTracker::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1326 · prototype

```
CV_WRAP bool cv::MultiTracker::add(Ptr<Tracker> newTracker,InputArray image,const Rect2d & boundingBox)
```

Комментарий исходника

```
\brief Add a new object to be tracked.

@param newTracker tracking algorithm to be used
@param image input image
@param boundingBox a rectangle represents ROI of the tracked object
```

<a id="sym-717535"></a>

## cv::MultiTracker::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1334 · prototype

```
bool cv::MultiTracker::add(std::vector<Ptr<Tracker>> newTrackers,InputArray image,std::vector<Rect2d> boundingBox)
```

Комментарий исходника

```
\brief Add a set of objects to be tracked.
@param newTrackers list of tracking algorithms to be used
@param image input image
@param boundingBox list of the tracked objects
```

<a id="sym-717536"></a>

## cv::MultiTracker::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1341 · prototype

```
bool cv::MultiTracker::update(InputArray image)
```

Комментарий исходника

```
\brief Update the current tracking status.
The result will be saved in the internal storage.
@param image input image
```

<a id="sym-717537"></a>

## cv::MultiTracker::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1348 · prototype

```
CV_WRAP bool cv::MultiTracker::update(InputArray image,CV_OUT std::vector<Rect2d> & boundingBox)
```

Комментарий исходника

```
\brief Update the current tracking status.
@param image input image
@param boundingBox the tracking result, represent a list of ROIs of the tracked objects.
```

<a id="sym-717538"></a>

## cv::MultiTracker::getObjects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1353 · prototype

```
CV_WRAP const std::vector<Rect2d> & cv::MultiTracker::getObjects() const
```

Комментарий исходника

```
\brief Returns a reference to a storage for the tracked objects, each object corresponds to one tracker algorithm
```

<a id="sym-717539"></a>

## cv::MultiTracker::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1358 · prototype

```
CV_WRAP Ptr<MultiTracker> cv::MultiTracker::create()
```

Комментарий исходника

```
\brief Returns a pointer to a new instance of MultiTracker
```

<a id="sym-717540"></a>

## cv::MultiTracker_Alt::MultiTracker_Alt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1379 · function

```
cv::MultiTracker_Alt::MultiTracker_Alt()
```

Выполняет присваивание targetNum из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1379–1382

```
1381 Записывает в targetNum значение 0
```

<a id="sym-717541"></a>

## cv::MultiTracker_Alt::addTarget

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1391 · prototype

```
bool cv::MultiTracker_Alt::addTarget(InputArray image,const Rect2d & boundingBox,Ptr<Tracker> tracker_algorithm)
```

Комментарий исходника

```
@brief Add a new target to a tracking-list and initialize the tracker with a know bounding box that surrounding the target
@param image The initial frame
@param boundingBox The initial boundig box of target
@param tracker_algorithm Multi-tracker algorithm

@return True if new target initialization went succesfully, false otherwise
```

<a id="sym-717542"></a>

## cv::MultiTracker_Alt::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1400 · prototype

```
bool cv::MultiTracker_Alt::update(InputArray image)
```

Комментарий исходника

```
@brief Update all trackers from the tracking-list, find a new most likely bounding boxes for the targets
@param image The current frame

@return True means that all targets were located and false means that tracker couldn't locate one of the targets in
current frame. Note, that latter *does not* imply that tracker has failed, maybe target is indeed
missing from the frame (say, out of sight)
```

<a id="sym-717543"></a>

## cv::MultiTrackerTLD::update_opt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracker.hpp, строка 1444 · prototype

```
bool cv::MultiTrackerTLD::update_opt(InputArray image)
```

Комментарий исходника

```
@brief Update all trackers from the tracking-list, find a new most likely bounding boxes for the targets by
optimized update method using some techniques to speedup calculations specifically for MO TLD. The only limitation
is that all target bounding boxes should have approximately same aspect ratios. Speed boost is around 20%

@param image The current frame.

@return True means that all targets were located and false means that tracker couldn't locate one of the targets in
current frame. Note, that latter *does not* imply that tracker has failed, maybe target is indeed
missing from the frame (say, out of sight)
```

<a id="sym-717544"></a>

## cv::detail::tracking::tbm::TrackedObject::TrackedObject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 43 · function

```
cv::detail::tracking::tbm::TrackedObject::TrackedObject()
```

AST · строки 43–47

```
44 Инициализирует — : confidence(-1), frame_idx(-1), object_id(-1), timestamp(0)
47 Пустое тело функции.
```

<a id="sym-717545"></a>

## cv::detail::tracking::tbm::TrackedObject::TrackedObject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 56 · function

```
cv::detail::tracking::tbm::TrackedObject::TrackedObject(const cv::Rect & rect,float confidence,int frame_idx,int object_id)
```

AST · строки 56–62

```
58 Инициализирует — : rect(rect), confidence(confidence), frame_idx(frame_idx), object_id(object_id), timestamp(0)
62 Пустое тело функции.
```

<a id="sym-717546"></a>

## cv::detail::tracking::tbm::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 67 · prototype

```
bool cv::detail::tracking::tbm::operator ==(const TrackedObject & first,const TrackedObject & second)
```

Реализация для этой записи пока не установлена.

<a id="sym-717547"></a>

## cv::detail::tracking::tbm::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 68 · prototype

```
bool cv::detail::tracking::tbm::operator !=(const TrackedObject & first,const TrackedObject & second)
```

Реализация для этой записи пока не установлена.

<a id="sym-717548"></a>

## cv::detail::tracking::tbm::IImageDescriptor::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 82 · prototype

```
cv::Size cv::detail::tracking::tbm::IImageDescriptor::size() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717549"></a>

## cv::detail::tracking::tbm::IImageDescriptor::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 89 · prototype

```
void cv::detail::tracking::tbm::IImageDescriptor::compute(const cv::Mat & mat,CV_OUT cv::Mat & descr)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717550"></a>

## cv::detail::tracking::tbm::IImageDescriptor::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 96 · prototype

```
void cv::detail::tracking::tbm::IImageDescriptor::compute(const std::vector<cv::Mat> & mats,CV_OUT std::vector<cv::Mat> & descrs)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717551"></a>

## cv::detail::tracking::tbm::IImageDescriptor::~IImageDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 99 · function

```
cv::detail::tracking::tbm::IImageDescriptor::~IImageDescriptor()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-717552"></a>

## cv::detail::tracking::tbm::ResizedImageDescriptor::ResizedImageDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 113 · function

```
cv::detail::tracking::tbm::ResizedImageDescriptor::ResizedImageDescriptor(const cv::Size & descr_size,const cv::InterpolationFlags interpolation)
```

AST · строки 113–118

```
115 Инициализирует — : descr_size_(descr_size), interpolation_(interpolation)
116 Вызывает CV_Assert(descr_size.width > 0)
117 Вызывает CV_Assert(descr_size.height > 0)
```

<a id="sym-717553"></a>

## cv::detail::tracking::tbm::ResizedImageDescriptor::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 124 · function

```
cv::Size cv::detail::tracking::tbm::ResizedImageDescriptor::size() const
```

AST · строки 124–124

```
124 Возвращает descr_size_
```

<a id="sym-717554"></a>

## cv::detail::tracking::tbm::ResizedImageDescriptor::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 131 · function

```
void cv::detail::tracking::tbm::ResizedImageDescriptor::compute(const cv::Mat & mat,CV_OUT cv::Mat & descr)
```

AST · строки 131–134

```
132 Вызывает CV_Assert(!mat.empty())
133 Вызывает cv::resize(mat, descr, descr_size_, 0, 0, interpolation_)
```

<a id="sym-717555"></a>

## cv::detail::tracking::tbm::ResizedImageDescriptor::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 141 · function

```
void cv::detail::tracking::tbm::ResizedImageDescriptor::compute(const std::vector<cv::Mat> & mats,CV_OUT std::vector<cv::Mat> & descrs)
```

AST · строки 141–147

```
143 Вызывает descrs.resize(mats.size())
144 Цикл — for (size_t i = 0; i < mats.size(); i++)
145   Вызывает compute(mats[i], descrs[i])
```

<a id="sym-717556"></a>

## cv::detail::tracking::tbm::IDescriptorDistance::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 168 · prototype

```
float cv::detail::tracking::tbm::IDescriptorDistance::compute(const cv::Mat & descr1,const cv::Mat & descr2)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717557"></a>

## cv::detail::tracking::tbm::IDescriptorDistance::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 176 · prototype

```
std::vector<float> cv::detail::tracking::tbm::IDescriptorDistance::compute(const std::vector<cv::Mat> & descrs1,const std::vector<cv::Mat> & descrs2)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717558"></a>

## cv::detail::tracking::tbm::IDescriptorDistance::~IDescriptorDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 179 · function

```
cv::detail::tracking::tbm::IDescriptorDistance::~IDescriptorDistance()
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-717559"></a>

## cv::detail::tracking::tbm::CosDistance::CosDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 192 · prototype

```
cv::detail::tracking::tbm::CosDistance::CosDistance(const cv::Size & descriptor_size)
```

Комментарий исходника

```

\brief CosDistance constructor.
\param[in] descriptor_size Descriptor size.
```

<a id="sym-717560"></a>

## cv::detail::tracking::tbm::CosDistance::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 200 · prototype

```
float cv::detail::tracking::tbm::CosDistance::compute(const cv::Mat & descr1,const cv::Mat & descr2)
```

Комментарий исходника

```

\brief Computes distance between two descriptors.
\param descr1 First descriptor.
\param descr2 Second descriptor.
\return Distance between two descriptors.
```

<a id="sym-717561"></a>

## cv::detail::tracking::tbm::CosDistance::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 208 · prototype

```
std::vector<float> cv::detail::tracking::tbm::CosDistance::compute(const std::vector<cv::Mat> & descrs1,const std::vector<cv::Mat> & descrs2)
```

Комментарий исходника

```

\brief Computes distances between two descriptors in batches.
\param[in] descrs1 Batch of first descriptors.
\param[in] descrs2 Batch of second descriptors.
\return Distances between descriptors.
```

<a id="sym-717562"></a>

## cv::detail::tracking::tbm::MatchTemplateDistance::MatchTemplateDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 235 · function

```
cv::detail::tracking::tbm::MatchTemplateDistance::MatchTemplateDistance(int type=cv::TemplateMatchModes::TM_CCORR_NORMED,float scale=-1,float offset=1)
```

AST · строки 235–237

```
237 Инициализирует — : type_(type), scale_(scale), offset_(offset)
237 Пустое тело функции.
```

<a id="sym-717563"></a>

## cv::detail::tracking::tbm::MatchTemplateDistance::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 244 · prototype

```
float cv::detail::tracking::tbm::MatchTemplateDistance::compute(const cv::Mat & descr1,const cv::Mat & descr2)
```

Комментарий исходника

```

\brief Computes distance between image descriptors.
\param[in] descr1 First image descriptor.
\param[in] descr2 Second image descriptor.
\return Distance between image descriptors.
```

<a id="sym-717564"></a>

## cv::detail::tracking::tbm::MatchTemplateDistance::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 251 · prototype

```
std::vector<float> cv::detail::tracking::tbm::MatchTemplateDistance::compute(const std::vector<cv::Mat> & descrs1,const std::vector<cv::Mat> & descrs2)
```

Комментарий исходника

```

\brief Computes distances between two descriptors in batches.
\param[in] descrs1 Batch of first descriptors.
\param[in] descrs2 Batch of second descriptors.
\return Distances between descriptors.
```

<a id="sym-717565"></a>

## cv::detail::tracking::tbm::MatchTemplateDistance::~MatchTemplateDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 253 · function

```
cv::detail::tracking::tbm::MatchTemplateDistance::~MatchTemplateDistance()
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-717566"></a>

## cv::detail::tracking::tbm::TrackerParams::TrackerParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 312 · prototype

```
cv::detail::tracking::tbm::TrackerParams::TrackerParams()
```

Комментарий исходника

```

Default constructor.
```

<a id="sym-717567"></a>

## cv::detail::tracking::tbm::Track::Track

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 327 · function

```
cv::detail::tracking::tbm::Track::Track(const TrackedObjects & objs,const cv::Mat & last_image,const cv::Mat & descriptor_fast,const cv::Mat & descriptor_strong)
```

AST · строки 327–338

```
329 Инициализирует — : objects(objs), predicted_rect(!objs.empty() ? objs.back().rect : cv::Rect()), last_image(last_image), descriptor_fast(descriptor_fast), descriptor_strong(descriptor_strong), lost(0), length(1)
336 Вызывает CV_Assert(!objs.empty())
337 Записывает в first_object значение objs[0]
```

<a id="sym-717568"></a>

## cv::detail::tracking::tbm::Track::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 344 · function

```
bool cv::detail::tracking::tbm::Track::empty() const
```

Возвращает результат objects.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает objects.empty()
```

<a id="sym-717569"></a>

## cv::detail::tracking::tbm::Track::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 350 · function

```
size_t cv::detail::tracking::tbm::Track::size() const
```

Возвращает результат objects.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–350

```
350 Возвращает objects.size()
```

<a id="sym-717570"></a>

## cv::detail::tracking::tbm::Track::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 358 · function

```
const TrackedObject & cv::detail::tracking::tbm::Track::operator [](size_t i) const
```

Возвращает результат индексирования objects значением i. Проверка допустимости индекса внутри оператора [] зависит от типа objects.

Границы Ctags · строки 358–358

```
358 Возвращает objects[i]
```

<a id="sym-717571"></a>

## cv::detail::tracking::tbm::Track::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 366 · function

```
TrackedObject & cv::detail::tracking::tbm::Track::operator [](size_t i)
```

Возвращает результат индексирования objects значением i. Проверка допустимости индекса внутри оператора [] зависит от типа objects.

Границы Ctags · строки 366–366

```
366 Возвращает objects[i]
```

<a id="sym-717572"></a>

## cv::detail::tracking::tbm::Track::back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 372 · function

```
const TrackedObject & cv::detail::tracking::tbm::Track::back() const
```

Границы Ctags · строки 372–375

```
373 Вызывает CV_Assert(!empty())
374 Возвращает objects.back()
```

<a id="sym-717573"></a>

## cv::detail::tracking::tbm::Track::back

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 381 · function

```
TrackedObject & cv::detail::tracking::tbm::Track::back()
```

Границы Ctags · строки 381–384

```
382 Вызывает CV_Assert(!empty())
383 Возвращает objects.back()
```

<a id="sym-717574"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::~ITrackerByMatching

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 424 · function

```
cv::detail::tracking::tbm::ITrackerByMatching::~ITrackerByMatching()
```

AST · строки 424–424

```
424 Пустое тело функции.
```

<a id="sym-717575"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 433 · prototype

```
void cv::detail::tracking::tbm::ITrackerByMatching::process(const cv::Mat & frame,const TrackedObjects & detections,uint64_t timestamp)
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717576"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 440 · prototype

```
const TrackerParams & cv::detail::tracking::tbm::ITrackerByMatching::params() const
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717577"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::setParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 446 · prototype

```
void cv::detail::tracking::tbm::ITrackerByMatching::setParams(const TrackerParams & params)
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717578"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::descriptorFast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 452 · prototype

```
const Descriptor & cv::detail::tracking::tbm::ITrackerByMatching::descriptorFast() const
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717579"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::setDescriptorFast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 458 · prototype

```
void cv::detail::tracking::tbm::ITrackerByMatching::setDescriptorFast(const Descriptor & val)
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717580"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::descriptorStrong

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 464 · prototype

```
const Descriptor & cv::detail::tracking::tbm::ITrackerByMatching::descriptorStrong() const
```

Явное объявление · строки 464–464

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717581"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::setDescriptorStrong

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 470 · prototype

```
void cv::detail::tracking::tbm::ITrackerByMatching::setDescriptorStrong(const Descriptor & val)
```

Явное объявление · строки 470–470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717582"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::distanceFast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 476 · prototype

```
const Distance & cv::detail::tracking::tbm::ITrackerByMatching::distanceFast() const
```

Явное объявление · строки 476–476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717583"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::setDistanceFast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 482 · prototype

```
void cv::detail::tracking::tbm::ITrackerByMatching::setDistanceFast(const Distance & val)
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717584"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::distanceStrong

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 488 · prototype

```
const Distance & cv::detail::tracking::tbm::ITrackerByMatching::distanceStrong() const
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717585"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::setDistanceStrong

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 494 · prototype

```
void cv::detail::tracking::tbm::ITrackerByMatching::setDistanceStrong(const Distance & val)
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717586"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::count

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 500 · prototype

```
size_t cv::detail::tracking::tbm::ITrackerByMatching::count() const
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717587"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::getActiveTracks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 506 · prototype

```
std::unordered_map<size_t,std::vector<cv::Point>> cv::detail::tracking::tbm::ITrackerByMatching::getActiveTracks() const
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717588"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::trackedDetections

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 512 · prototype

```
TrackedObjects cv::detail::tracking::tbm::ITrackerByMatching::trackedDetections() const
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717589"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::drawActiveTracks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 519 · prototype

```
cv::Mat cv::detail::tracking::tbm::ITrackerByMatching::drawActiveTracks(const cv::Mat & frame)
```

Явное объявление · строки 519–519

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717590"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::isTrackForgotten

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 526 · prototype

```
bool cv::detail::tracking::tbm::ITrackerByMatching::isTrackForgotten(size_t id) const
```

Явное объявление · строки 526–526

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717591"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::tracks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 533 · prototype

```
const std::unordered_map<size_t,Track> & cv::detail::tracking::tbm::ITrackerByMatching::tracks() const
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717592"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::isTrackValid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 540 · prototype

```
bool cv::detail::tracking::tbm::ITrackerByMatching::isTrackValid(size_t track_id) const
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717593"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::dropForgottenTracks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 546 · prototype

```
void cv::detail::tracking::tbm::ITrackerByMatching::dropForgottenTracks()
```

Явное объявление · строки 546–546

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717594"></a>

## cv::detail::tracking::tbm::ITrackerByMatching::dropForgottenTrack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 553 · prototype

```
void cv::detail::tracking::tbm::ITrackerByMatching::dropForgottenTrack(size_t track_id)
```

Явное объявление · строки 553–553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717595"></a>

## cv::detail::tracking::tbm::createTrackerByMatching

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_by_matching.hpp, строка 559 · prototype

```
CV_EXPORTS cv::Ptr<ITrackerByMatching> cv::detail::tracking::tbm::createTrackerByMatching(const TrackerParams & params=TrackerParams ())
```

Комментарий исходника

```

\brief The factory to create Tracker-by-Matching algorithm implementation.
```

<a id="sym-717596"></a>

## cv::detail::tracking::TrackerContribFeature::~TrackerContribFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 270 · prototype

```
cv::detail::tracking::TrackerContribFeature::~TrackerContribFeature()
```

Реализация для этой записи пока не установлена.

<a id="sym-717597"></a>

## cv::detail::tracking::TrackerContribFeature::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 285 · prototype

```
Ptr<TrackerContribFeature> cv::detail::tracking::TrackerContribFeature::create(const String & trackerFeatureType)
```

Комментарий исходника

```
@brief Create TrackerContribFeature by tracker feature type
@param trackerFeatureType The TrackerContribFeature name

The modes available now:

-   "HAAR" -- Haar Feature-based

The modes that will be available soon:

-   "HOG" -- Histogram of Oriented Gradients features
-   "LBP" -- Local Binary Pattern features
-   "FEATURE2D" -- All types of Feature2D
```

<a id="sym-717598"></a>

## cv::detail::tracking::TrackerContribFeature::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 293 · prototype

```
void cv::detail::tracking::TrackerContribFeature::selection(Mat & response,int npoints)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717599"></a>

## cv::detail::tracking::TrackerContribFeature::getClassName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 297 · prototype

```
String cv::detail::tracking::TrackerContribFeature::getClassName() const
```

Комментарий исходника

```
@brief Get the name of the specific TrackerContribFeature
```

<a id="sym-717600"></a>

## cv::detail::tracking::TrackerContribFeatureSet::TrackerContribFeatureSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 319 · prototype

```
cv::detail::tracking::TrackerContribFeatureSet::TrackerContribFeatureSet()
```

Вхождение вызова · строки 319–319

```
319 В теле другой функции вызывается TrackerContribFeatureSet(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717601"></a>

## cv::detail::tracking::TrackerContribFeatureSet::~TrackerContribFeatureSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 321 · prototype

```
cv::detail::tracking::TrackerContribFeatureSet::~TrackerContribFeatureSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-717602"></a>

## cv::detail::tracking::TrackerContribFeatureSet::extraction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 326 · prototype

```
void cv::detail::tracking::TrackerContribFeatureSet::extraction(const std::vector<Mat> & images)
```

Комментарий исходника

```
@brief Extract features from the images collection
@param images The input images
```

<a id="sym-717603"></a>

## cv::detail::tracking::TrackerContribFeatureSet::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 330 · prototype

```
void cv::detail::tracking::TrackerContribFeatureSet::selection()
```

Комментарий исходника

```
@brief Identify most effective features for all feature types (optional)
```

<a id="sym-717604"></a>

## cv::detail::tracking::TrackerContribFeatureSet::removeOutliers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 334 · prototype

```
void cv::detail::tracking::TrackerContribFeatureSet::removeOutliers()
```

Комментарий исходника

```
@brief Remove outliers for all feature types (optional)
```

<a id="sym-717605"></a>

## cv::detail::tracking::TrackerContribFeatureSet::addTrackerFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 361 · prototype

```
bool cv::detail::tracking::TrackerContribFeatureSet::addTrackerFeature(String trackerFeatureType)
```

Комментарий исходника

```
@brief Add TrackerContribFeature in the collection. Return true if TrackerContribFeature is added, false otherwise
@param trackerFeatureType The TrackerContribFeature name

The modes available now:

-   "HAAR" -- Haar Feature-based

The modes that will be available soon:

-   "HOG" -- Histogram of Oriented Gradients features
-   "LBP" -- Local Binary Pattern features
-   "FEATURE2D" -- All types of Feature2D

Example TrackerContribFeatureSet::addTrackerFeature : :
@code
//sample usage:

Ptr<TrackerContribFeature> trackerFeature = ...;
featureSet->addTrackerFeature( trackerFeature );

//or add CSC sampler with default parameters
//featureSet->addTrackerFeature( "HAAR" );
@endcode
@note If you use the second method, you must initialize the TrackerContribFeature
```

<a id="sym-717606"></a>

## cv::detail::tracking::TrackerContribFeatureSet::addTrackerFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 366 · prototype

```
bool cv::detail::tracking::TrackerContribFeatureSet::addTrackerFeature(Ptr<TrackerContribFeature> & feature)
```

Комментарий исходника

```
@overload
@param feature The TrackerContribFeature class
```

<a id="sym-717607"></a>

## cv::detail::tracking::TrackerContribFeatureSet::getTrackerFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 370 · prototype

```
const std::vector<std::pair<String,Ptr<TrackerContribFeature>>> & cv::detail::tracking::TrackerContribFeatureSet::getTrackerFeature() const
```

Комментарий исходника

```
@brief Get the TrackerContribFeature collection (TrackerContribFeature name, TrackerContribFeature pointer)
```

<a id="sym-717608"></a>

## cv::detail::tracking::TrackerContribFeatureSet::getResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 376 · prototype

```
const std::vector<Mat> & cv::detail::tracking::TrackerContribFeatureSet::getResponses() const
```

Комментарий исходника

```
@brief Get the responses

@note Be sure to call extraction before getResponses Example TrackerContribFeatureSet::getResponses : :
```

<a id="sym-717609"></a>

## cv::detail::tracking::TrackerContribFeatureSet::clearResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 380 · prototype

```
void cv::detail::tracking::TrackerContribFeatureSet::clearResponses()
```

Реализация для этой записи пока не установлена.

<a id="sym-717610"></a>

## cv::detail::tracking::TrackerContribSamplerAlgorithm::~TrackerContribSamplerAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 400 · prototype

```
cv::detail::tracking::TrackerContribSamplerAlgorithm::~TrackerContribSamplerAlgorithm()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-717611"></a>

## cv::detail::tracking::TrackerContribSamplerAlgorithm::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 410 · prototype

```
Ptr<TrackerContribSamplerAlgorithm> cv::detail::tracking::TrackerContribSamplerAlgorithm::create(const String & trackerSamplerType)
```

Комментарий исходника

```
@brief Create TrackerContribSamplerAlgorithm by tracker sampler type.
@param trackerSamplerType The trackerSamplerType name

The modes available now:

-   "CSC" -- Current State Center
-   "CS" -- Current State
```

<a id="sym-717612"></a>

## cv::detail::tracking::TrackerContribSamplerAlgorithm::sampling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 421 · prototype

```
bool cv::detail::tracking::TrackerContribSamplerAlgorithm::sampling(const Mat & image,const Rect & boundingBox,std::vector<Mat> & sample)
```

Комментарий исходника

```
@brief Computes the regions starting from a position in an image.

Return true if samples are computed, false otherwise

@param image The current frame
@param boundingBox The bounding box from which regions can be calculated

@param sample The computed samples @cite AAM Fig. 1 variable Sk
```

<a id="sym-717613"></a>

## cv::detail::tracking::TrackerContribSamplerAlgorithm::getClassName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 425 · prototype

```
String cv::detail::tracking::TrackerContribSamplerAlgorithm::getClassName() const
```

Комментарий исходника

```
@brief Get the name of the specific TrackerContribSamplerAlgorithm
```

<a id="sym-717614"></a>

## cv::detail::tracking::TrackerContribSamplerAlgorithm::samplingImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 430 · prototype

```
bool cv::detail::tracking::TrackerContribSamplerAlgorithm::samplingImpl(const Mat & image,Rect boundingBox,std::vector<Mat> & sample)
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717615"></a>

## cv::detail::tracking::TrackerContribSampler::TrackerContribSampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 453 · prototype

```
cv::detail::tracking::TrackerContribSampler::TrackerContribSampler()
```

Комментарий исходника

```
\brief Constructor
```

<a id="sym-717616"></a>

## cv::detail::tracking::TrackerContribSampler::~TrackerContribSampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 458 · prototype

```
cv::detail::tracking::TrackerContribSampler::~TrackerContribSampler()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-717617"></a>

## cv::detail::tracking::TrackerContribSampler::sampling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 464 · prototype

```
void cv::detail::tracking::TrackerContribSampler::sampling(const Mat & image,Rect boundingBox)
```

Комментарий исходника

```
@brief Computes the regions starting from a position in an image
@param image The current frame
@param boundingBox The bounding box from which regions can be calculated
```

<a id="sym-717618"></a>

## cv::detail::tracking::TrackerContribSampler::getSamplers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 468 · prototype

```
const std::vector<std::pair<String,Ptr<TrackerContribSamplerAlgorithm>>> & cv::detail::tracking::TrackerContribSampler::getSamplers() const
```

Комментарий исходника

```
@brief Return the collection of the TrackerContribSamplerAlgorithm
```

<a id="sym-717619"></a>

## cv::detail::tracking::TrackerContribSampler::getSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 472 · prototype

```
const std::vector<Mat> & cv::detail::tracking::TrackerContribSampler::getSamples() const
```

Комментарий исходника

```
@brief Return the samples from all TrackerContribSamplerAlgorithm, @cite AAM Fig. 1 variable Sk
```

<a id="sym-717620"></a>

## cv::detail::tracking::TrackerContribSampler::addTrackerSamplerAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 495 · prototype

```
bool cv::detail::tracking::TrackerContribSampler::addTrackerSamplerAlgorithm(String trackerSamplerAlgorithmType)
```

Комментарий исходника

```
@brief Add TrackerContribSamplerAlgorithm in the collection. Return true if sampler is added, false otherwise
@param trackerSamplerAlgorithmType The TrackerContribSamplerAlgorithm name

The modes available now:
-   "CSC" -- Current State Center
-   "CS" -- Current State
-   "PF" -- Particle Filtering

Example TrackerContribSamplerAlgorithm::addTrackerContribSamplerAlgorithm : :
@code
TrackerContribSamplerCSC::Params CSCparameters;
Ptr<TrackerContribSamplerAlgorithm> CSCSampler = new TrackerContribSamplerCSC( CSCparameters );

if( !sampler->addTrackerSamplerAlgorithm( CSCSampler ) )
return false;

//or add CSC sampler with default parameters
//sampler->addTrackerSamplerAlgorithm( "CSC" );
@endcode
@note If you use the second method, you must initialize the TrackerContribSamplerAlgorithm
```

<a id="sym-717621"></a>

## cv::detail::tracking::TrackerContribSampler::addTrackerSamplerAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 500 · prototype

```
bool cv::detail::tracking::TrackerContribSampler::addTrackerSamplerAlgorithm(Ptr<TrackerContribSamplerAlgorithm> & sampler)
```

Комментарий исходника

```
@overload
@param sampler The TrackerContribSamplerAlgorithm
```

<a id="sym-717622"></a>

## cv::detail::tracking::TrackerContribSampler::clearSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 507 · prototype

```
void cv::detail::tracking::TrackerContribSampler::clearSamples()
```

Реализация для этой записи пока не установлена.

<a id="sym-717623"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::TrackerAdaBoostingTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 530 · prototype

```
cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::TrackerAdaBoostingTargetState(const Point2f & position,int width,int height,bool foreground,const Mat & responses)
```

Комментарий исходника

```
\brief Constructor
\param position Top left corner of the bounding box
\param width Width of the bounding box
\param height Height of the bounding box
\param foreground label for target or background
\param responses list of features
```

<a id="sym-717624"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::~TrackerAdaBoostingTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 535 · function

```
cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::~TrackerAdaBoostingTargetState()
```

AST · строки 535–537

```
536 Пустое тело функции.
```

<a id="sym-717625"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::setTargetResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 543 · prototype

```
void cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::setTargetResponses(const Mat & responses)
```

Комментарий исходника

```
@brief Set the features extracted from TrackerContribFeatureSet
@param responses The features extracted
```

<a id="sym-717626"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::setTargetFg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 547 · prototype

```
void cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::setTargetFg(bool foreground)
```

Комментарий исходника

```
@brief Set label: true for target foreground, false for background
@param foreground Label for background/foreground
```

<a id="sym-717627"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::getTargetResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 550 · prototype

```
Mat cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::getTargetResponses() const
```

Комментарий исходника

```
@brief Get the features extracted
```

<a id="sym-717628"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::isTargetFg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 553 · prototype

```
bool cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerAdaBoostingTargetState::isTargetFg() const
```

Комментарий исходника

```
@brief Get the label. Return true for target foreground, false for background
```

<a id="sym-717629"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerStateEstimatorAdaBoosting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 568 · prototype

```
cv::detail::tracking::TrackerStateEstimatorAdaBoosting::TrackerStateEstimatorAdaBoosting(int numClassifer,int initIterations,int nFeatures,Size patchSize,const Rect & ROI)
```

Комментарий исходника

```
@brief Constructor
@param numClassifer Number of base classifiers
@param initIterations Number of iterations in the initialization
@param nFeatures Number of features/weak classifiers
@param patchSize tracking rect
@param ROI initial ROI
```

<a id="sym-717630"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::~TrackerStateEstimatorAdaBoosting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 573 · prototype

```
cv::detail::tracking::TrackerStateEstimatorAdaBoosting::~TrackerStateEstimatorAdaBoosting()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-717631"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::getSampleROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 577 · prototype

```
Rect cv::detail::tracking::TrackerStateEstimatorAdaBoosting::getSampleROI() const
```

Комментарий исходника

```
@brief Get the sampling ROI
```

<a id="sym-717632"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::setSampleROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 582 · prototype

```
void cv::detail::tracking::TrackerStateEstimatorAdaBoosting::setSampleROI(const Rect & ROI)
```

Комментарий исходника

```
@brief Set the sampling ROI
@param ROI the sampling ROI
```

<a id="sym-717633"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::setCurrentConfidenceMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 587 · prototype

```
void cv::detail::tracking::TrackerStateEstimatorAdaBoosting::setCurrentConfidenceMap(ConfidenceMap & confidenceMap)
```

Комментарий исходника

```
@brief Set the current confidenceMap
@param confidenceMap The current :cConfidenceMap
```

<a id="sym-717634"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::computeSelectedWeakClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 591 · prototype

```
std::vector<int> cv::detail::tracking::TrackerStateEstimatorAdaBoosting::computeSelectedWeakClassifier()
```

Комментарий исходника

```
@brief Get the list of the selected weak classifiers for the classification step
```

<a id="sym-717635"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::computeReplacedClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 595 · prototype

```
std::vector<int> cv::detail::tracking::TrackerStateEstimatorAdaBoosting::computeReplacedClassifier()
```

Комментарий исходника

```
@brief Get the list of the weak classifiers that should be replaced
```

<a id="sym-717636"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::computeSwappedClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 599 · prototype

```
std::vector<int> cv::detail::tracking::TrackerStateEstimatorAdaBoosting::computeSwappedClassifier()
```

Комментарий исходника

```
@brief Get the list of the weak classifiers that replace those to be replaced
```

<a id="sym-717637"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::estimateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 602 · prototype

```
Ptr<TrackerTargetState> cv::detail::tracking::TrackerStateEstimatorAdaBoosting::estimateImpl(const std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717638"></a>

## cv::detail::tracking::TrackerStateEstimatorAdaBoosting::updateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 603 · prototype

```
void cv::detail::tracking::TrackerStateEstimatorAdaBoosting::updateImpl(std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717639"></a>

## cv::detail::tracking::TrackerStateEstimatorSVM::TrackerStateEstimatorSVM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 627 · prototype

```
cv::detail::tracking::TrackerStateEstimatorSVM::TrackerStateEstimatorSVM()
```

Вхождение вызова · строки 627–627

```
627 В теле другой функции вызывается TrackerStateEstimatorSVM(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717640"></a>

## cv::detail::tracking::TrackerStateEstimatorSVM::~TrackerStateEstimatorSVM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 628 · prototype

```
cv::detail::tracking::TrackerStateEstimatorSVM::~TrackerStateEstimatorSVM()
```

Реализация для этой записи пока не установлена.

<a id="sym-717641"></a>

## cv::detail::tracking::TrackerStateEstimatorSVM::estimateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 631 · prototype

```
Ptr<TrackerTargetState> cv::detail::tracking::TrackerStateEstimatorSVM::estimateImpl(const std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717642"></a>

## cv::detail::tracking::TrackerStateEstimatorSVM::updateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 632 · prototype

```
void cv::detail::tracking::TrackerStateEstimatorSVM::updateImpl(std::vector<ConfidenceMap> & confidenceMaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-717643"></a>

## cv::detail::tracking::TrackerContribSamplerCSC::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 655 · prototype

```
cv::detail::tracking::TrackerContribSamplerCSC::Params::Params()
```

Вхождение вызова · строки 655–655

```
655 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717644"></a>

## cv::detail::tracking::TrackerContribSamplerCSC::TrackerContribSamplerCSC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 667 · prototype

```
cv::detail::tracking::TrackerContribSamplerCSC::TrackerContribSamplerCSC(const TrackerContribSamplerCSC::Params & parameters=TrackerContribSamplerCSC::Params ())
```

Комментарий исходника

```
@brief Constructor
@param parameters TrackerContribSamplerCSC parameters TrackerContribSamplerCSC::Params
```

<a id="sym-717645"></a>

## cv::detail::tracking::TrackerContribSamplerCSC::setMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 680 · prototype

```
void cv::detail::tracking::TrackerContribSamplerCSC::setMode(int samplingMode)
```

Комментарий исходника

```
@brief Set the sampling mode of TrackerContribSamplerCSC
@param samplingMode The sampling mode

The modes are:

-   "MODE_INIT_POS = 1" -- for the positive sampling in initialization step
-   "MODE_INIT_NEG = 2" -- for the negative sampling in initialization step
-   "MODE_TRACK_POS = 3" -- for the positive sampling in update step
-   "MODE_TRACK_NEG = 4" -- for the negative sampling in update step
-   "MODE_DETECT = 5" -- for the sampling in detection step
```

<a id="sym-717646"></a>

## cv::detail::tracking::TrackerContribSamplerCSC::~TrackerContribSamplerCSC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 682 · prototype

```
cv::detail::tracking::TrackerContribSamplerCSC::~TrackerContribSamplerCSC()
```

Реализация для этой записи пока не установлена.

<a id="sym-717647"></a>

## cv::detail::tracking::TrackerContribSamplerCSC::samplingImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 686 · prototype

```
bool cv::detail::tracking::TrackerContribSamplerCSC::samplingImpl(const Mat & image,Rect boundingBox,std::vector<Mat> & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-717648"></a>

## cv::detail::tracking::TrackerContribSamplerCSC::sampleImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 694 · prototype

```
std::vector<Mat> cv::detail::tracking::TrackerContribSamplerCSC::sampleImage(const Mat & img,int x,int y,int w,int h,float inrad,float outrad=0,int maxnum=1000000)
```

Реализация для этой записи пока не установлена.

<a id="sym-717649"></a>

## cv::detail::tracking::TrackerSamplerCS::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 712 · prototype

```
cv::detail::tracking::TrackerSamplerCS::Params::Params()
```

Вхождение вызова · строки 712–712

```
712 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717650"></a>

## cv::detail::tracking::TrackerSamplerCS::TrackerSamplerCS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 719 · prototype

```
cv::detail::tracking::TrackerSamplerCS::TrackerSamplerCS(const TrackerSamplerCS::Params & parameters=TrackerSamplerCS::Params ())
```

Комментарий исходника

```
@brief Constructor
@param parameters TrackerSamplerCS parameters TrackerSamplerCS::Params
```

<a id="sym-717651"></a>

## cv::detail::tracking::TrackerSamplerCS::setMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 730 · prototype

```
void cv::detail::tracking::TrackerSamplerCS::setMode(int samplingMode)
```

Комментарий исходника

```
@brief Set the sampling mode of TrackerSamplerCS
@param samplingMode The sampling mode

The modes are:

-   "MODE_POSITIVE = 1" -- for the positive sampling
-   "MODE_NEGATIVE = 2" -- for the negative sampling
-   "MODE_CLASSIFY = 3" -- for the sampling in classification step
```

<a id="sym-717652"></a>

## cv::detail::tracking::TrackerSamplerCS::~TrackerSamplerCS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 732 · prototype

```
cv::detail::tracking::TrackerSamplerCS::~TrackerSamplerCS()
```

Реализация для этой записи пока не установлена.

<a id="sym-717653"></a>

## cv::detail::tracking::TrackerSamplerCS::samplingImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 734 · prototype

```
bool cv::detail::tracking::TrackerSamplerCS::samplingImpl(const Mat & image,Rect boundingBox,std::vector<Mat> & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-717654"></a>

## cv::detail::tracking::TrackerSamplerCS::getROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 735 · prototype

```
Rect cv::detail::tracking::TrackerSamplerCS::getROI() const
```

Реализация для этой записи пока не установлена.

<a id="sym-717655"></a>

## cv::detail::tracking::TrackerSamplerCS::getTrackingROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 737 · prototype

```
Rect cv::detail::tracking::TrackerSamplerCS::getTrackingROI(float searchFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-717656"></a>

## cv::detail::tracking::TrackerSamplerCS::RectMultiply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 738 · prototype

```
Rect cv::detail::tracking::TrackerSamplerCS::RectMultiply(const Rect & rect,float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-717657"></a>

## cv::detail::tracking::TrackerSamplerCS::patchesRegularScan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 739 · prototype

```
std::vector<Mat> cv::detail::tracking::TrackerSamplerCS::patchesRegularScan(const Mat & image,Rect trackingROI,Size patchSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-717658"></a>

## cv::detail::tracking::TrackerSamplerCS::setCheckedROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 740 · prototype

```
void cv::detail::tracking::TrackerSamplerCS::setCheckedROI(Rect imageROI)
```

Реализация для этой записи пока не установлена.

<a id="sym-717659"></a>

## cv::detail::tracking::TrackerSamplerPF::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 776 · prototype

```
cv::detail::tracking::TrackerSamplerPF::Params::Params()
```

Вхождение вызова · строки 776–776

```
776 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717660"></a>

## cv::detail::tracking::TrackerSamplerPF::TrackerSamplerPF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 788 · prototype

```
cv::detail::tracking::TrackerSamplerPF::TrackerSamplerPF(const Mat & chosenRect,const TrackerSamplerPF::Params & parameters=TrackerSamplerPF::Params ())
```

Комментарий исходника

```
@brief Constructor
@param chosenRect Initial rectangle, that is supposed to contain target we'd like to track.
@param parameters
```

<a id="sym-717661"></a>

## cv::detail::tracking::TrackerSamplerPF::samplingImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 790 · prototype

```
bool cv::detail::tracking::TrackerSamplerPF::samplingImpl(const Mat & image,Rect boundingBox,std::vector<Mat> & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-717662"></a>

## cv::detail::tracking::TrackerFeatureFeature2d::TrackerFeatureFeature2d

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 813 · prototype

```
cv::detail::tracking::TrackerFeatureFeature2d::TrackerFeatureFeature2d(String detectorType,String descriptorType)
```

Комментарий исходника

```
\brief Constructor
\param detectorType string of FeatureDetector
\param descriptorType string of DescriptorExtractor
```

<a id="sym-717663"></a>

## cv::detail::tracking::TrackerFeatureFeature2d::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 817 · prototype

```
void cv::detail::tracking::TrackerFeatureFeature2d::selection(Mat & response,int npoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-717664"></a>

## cv::detail::tracking::TrackerFeatureFeature2d::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 821 · prototype

```
bool cv::detail::tracking::TrackerFeatureFeature2d::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-717665"></a>

## cv::detail::tracking::TrackerFeatureHOG::TrackerFeatureHOG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 835 · prototype

```
cv::detail::tracking::TrackerFeatureHOG::TrackerFeatureHOG()
```

Вхождение вызова · строки 835–835

```
835 В теле другой функции вызывается TrackerFeatureHOG(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717666"></a>

## cv::detail::tracking::TrackerFeatureHOG::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 839 · prototype

```
void cv::detail::tracking::TrackerFeatureHOG::selection(Mat & response,int npoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-717667"></a>

## cv::detail::tracking::TrackerFeatureHOG::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 843 · prototype

```
bool cv::detail::tracking::TrackerFeatureHOG::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-717668"></a>

## cv::detail::tracking::TrackerContribFeatureHAAR::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 855 · prototype

```
cv::detail::tracking::TrackerContribFeatureHAAR::Params::Params()
```

Вхождение вызова · строки 855–855

```
855 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717669"></a>

## cv::detail::tracking::TrackerContribFeatureHAAR::TrackerContribFeatureHAAR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 864 · prototype

```
cv::detail::tracking::TrackerContribFeatureHAAR::TrackerContribFeatureHAAR(const TrackerContribFeatureHAAR::Params & parameters=TrackerContribFeatureHAAR::Params ())
```

Комментарий исходника

```
@brief Constructor
@param parameters TrackerContribFeatureHAAR parameters TrackerContribFeatureHAAR::Params
```

<a id="sym-717670"></a>

## cv::detail::tracking::TrackerContribFeatureHAAR::extractSelected

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 873 · prototype

```
bool cv::detail::tracking::TrackerContribFeatureHAAR::extractSelected(const std::vector<int> selFeatures,const std::vector<Mat> & images,Mat & response)
```

Комментарий исходника

```
@brief Compute the features only for the selected indices in the images collection
@param selFeatures indices of selected features
@param images The images
@param response Collection of response for the specific TrackerContribFeature
```

<a id="sym-717671"></a>

## cv::detail::tracking::TrackerContribFeatureHAAR::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 881 · prototype

```
void cv::detail::tracking::TrackerContribFeatureHAAR::selection(Mat & response,int npoints)
```

Комментарий исходника

```
@brief Identify most effective features
@param response Collection of response for the specific TrackerContribFeature
@param npoints Max number of features

@note This method modifies the response parameter
```

<a id="sym-717672"></a>

## cv::detail::tracking::TrackerContribFeatureHAAR::swapFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 887 · prototype

```
bool cv::detail::tracking::TrackerContribFeatureHAAR::swapFeature(int source,int target)
```

Комментарий исходника

```
@brief Swap the feature in position source with the feature in position target
@param source The source position
@param target The target position
```

<a id="sym-717673"></a>

## cv::detail::tracking::TrackerContribFeatureHAAR::swapFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 893 · prototype

```
bool cv::detail::tracking::TrackerContribFeatureHAAR::swapFeature(int id,CvHaarEvaluator::FeatureHaar & feature)
```

Комментарий исходника

```
@brief   Swap the feature in position id with the feature input
@param id The position
@param feature The feature
```

<a id="sym-717674"></a>

## cv::detail::tracking::TrackerContribFeatureHAAR::getFeatureAt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 898 · prototype

```
CvHaarEvaluator::FeatureHaar & cv::detail::tracking::TrackerContribFeatureHAAR::getFeatureAt(int id)
```

Комментарий исходника

```
@brief Get the feature in position id
@param id The position
```

<a id="sym-717675"></a>

## cv::detail::tracking::TrackerContribFeatureHAAR::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 901 · prototype

```
bool cv::detail::tracking::TrackerContribFeatureHAAR::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-717676"></a>

## cv::detail::tracking::TrackerFeatureLBP::TrackerFeatureLBP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 916 · prototype

```
cv::detail::tracking::TrackerFeatureLBP::TrackerFeatureLBP()
```

Вхождение вызова · строки 916–916

```
916 В теле другой функции вызывается TrackerFeatureLBP(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717677"></a>

## cv::detail::tracking::TrackerFeatureLBP::~TrackerFeatureLBP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 918 · prototype

```
cv::detail::tracking::TrackerFeatureLBP::~TrackerFeatureLBP()
```

Реализация для этой записи пока не установлена.

<a id="sym-717678"></a>

## cv::detail::tracking::TrackerFeatureLBP::selection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 920 · prototype

```
void cv::detail::tracking::TrackerFeatureLBP::selection(Mat & response,int npoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-717679"></a>

## cv::detail::tracking::TrackerFeatureLBP::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_internals.hpp, строка 924 · prototype

```
bool cv::detail::tracking::TrackerFeatureLBP::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-717680"></a>

## cv::legacy::tracking::Tracker::Tracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 75 · prototype

```
cv::legacy::tracking::Tracker::Tracker()
```

Вхождение вызова · строки 75–75

```
75 В теле другой функции вызывается Tracker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717681"></a>

## cv::legacy::tracking::Tracker::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 84 · prototype

```
CV_WRAP bool cv::legacy::tracking::Tracker::init(InputArray image,const Rect2d & boundingBox)
```

Комментарий исходника

```
@brief Initialize the tracker with a known bounding box that surrounded the target
@param image The initial frame
@param boundingBox The initial bounding box

@return True if initialization went succesfully, false otherwise
```

<a id="sym-717682"></a>

## cv::legacy::tracking::Tracker::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 95 · prototype

```
CV_WRAP bool cv::legacy::tracking::Tracker::update(InputArray image,CV_OUT Rect2d & boundingBox)
```

Комментарий исходника

```
@brief Update the tracker, find the new most likely bounding box for the target
@param image The current frame
@param boundingBox The bounding box that represent the new target location, if true was returned, not
modified otherwise

@return True means that target was located and false means that tracker cannot locate target in
current frame. Note, that latter *does not* imply that tracker has failed, maybe target is indeed
missing from the frame (say, out of sight)
```

<a id="sym-717683"></a>

## cv::legacy::tracking::Tracker::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 97 · prototype

```
void cv::legacy::tracking::Tracker::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-717684"></a>

## cv::legacy::tracking::Tracker::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 98 · prototype

```
void cv::legacy::tracking::Tracker::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717685"></a>

## cv::legacy::tracking::Tracker::initImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 102 · prototype

```
bool cv::legacy::tracking::Tracker::initImpl(const Mat & image,const Rect2d & boundingBox)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717686"></a>

## cv::legacy::tracking::Tracker::updateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 103 · prototype

```
bool cv::legacy::tracking::Tracker::updateImpl(const Mat & image,Rect2d & boundingBox)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717687"></a>

## cv::legacy::tracking::TrackerMIL::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 128 · prototype

```
void cv::legacy::tracking::TrackerMIL::Params::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-717688"></a>

## cv::legacy::tracking::TrackerMIL::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 129 · prototype

```
void cv::legacy::tracking::TrackerMIL::Params::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717689"></a>

## cv::legacy::tracking::TrackerMIL::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 135 · prototype

```
Ptr<legacy::TrackerMIL> cv::legacy::tracking::TrackerMIL::create(const TrackerMIL::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters MIL parameters TrackerMIL::Params
```

<a id="sym-717690"></a>

## cv::legacy::tracking::TrackerMIL::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 137 · prototype

```
CV_WRAP Ptr<legacy::TrackerMIL> cv::legacy::tracking::TrackerMIL::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717691"></a>

## cv::legacy::tracking::TrackerMIL::~TrackerMIL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 139 · function

```
cv::legacy::tracking::TrackerMIL::~TrackerMIL()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-717692"></a>

## cv::legacy::tracking::TrackerBoosting::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 153 · prototype

```
cv::legacy::tracking::TrackerBoosting::Params::Params()
```

Вхождение вызова · строки 153–153

```
153 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717693"></a>

## cv::legacy::tracking::TrackerBoosting::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 162 · prototype

```
void cv::legacy::tracking::TrackerBoosting::Params::read(const FileNode & fn)
```

Комментарий исходника

```
\brief Read parameters from a file
```

<a id="sym-717694"></a>

## cv::legacy::tracking::TrackerBoosting::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 167 · prototype

```
void cv::legacy::tracking::TrackerBoosting::Params::write(FileStorage & fs) const
```

Комментарий исходника

```
\brief Write parameters to a file
```

<a id="sym-717695"></a>

## cv::legacy::tracking::TrackerBoosting::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 173 · prototype

```
Ptr<legacy::TrackerBoosting> cv::legacy::tracking::TrackerBoosting::create(const TrackerBoosting::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters BOOSTING parameters TrackerBoosting::Params
```

<a id="sym-717696"></a>

## cv::legacy::tracking::TrackerBoosting::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 175 · prototype

```
CV_WRAP Ptr<legacy::TrackerBoosting> cv::legacy::tracking::TrackerBoosting::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717697"></a>

## cv::legacy::tracking::TrackerBoosting::~TrackerBoosting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 177 · function

```
cv::legacy::tracking::TrackerBoosting::~TrackerBoosting()
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-717698"></a>

## cv::legacy::tracking::TrackerMedianFlow::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 195 · prototype

```
cv::legacy::tracking::TrackerMedianFlow::Params::Params()
```

Вхождение вызова · строки 195–195

```
195 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717699"></a>

## cv::legacy::tracking::TrackerMedianFlow::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 205 · prototype

```
void cv::legacy::tracking::TrackerMedianFlow::Params::read(const FileNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-717700"></a>

## cv::legacy::tracking::TrackerMedianFlow::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 206 · prototype

```
void cv::legacy::tracking::TrackerMedianFlow::Params::write(FileStorage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717701"></a>

## cv::legacy::tracking::TrackerMedianFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 212 · prototype

```
Ptr<legacy::TrackerMedianFlow> cv::legacy::tracking::TrackerMedianFlow::create(const TrackerMedianFlow::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters Median Flow parameters TrackerMedianFlow::Params
```

<a id="sym-717702"></a>

## cv::legacy::tracking::TrackerMedianFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 214 · prototype

```
CV_WRAP Ptr<legacy::TrackerMedianFlow> cv::legacy::tracking::TrackerMedianFlow::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717703"></a>

## cv::legacy::tracking::TrackerMedianFlow::~TrackerMedianFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 216 · function

```
cv::legacy::tracking::TrackerMedianFlow::~TrackerMedianFlow()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-717704"></a>

## cv::legacy::tracking::TrackerTLD::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 237 · prototype

```
cv::legacy::tracking::TrackerTLD::Params::Params()
```

Вхождение вызова · строки 237–237

```
237 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717705"></a>

## cv::legacy::tracking::TrackerTLD::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 238 · prototype

```
void cv::legacy::tracking::TrackerTLD::Params::read(const FileNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-717706"></a>

## cv::legacy::tracking::TrackerTLD::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 239 · prototype

```
void cv::legacy::tracking::TrackerTLD::Params::write(FileStorage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717707"></a>

## cv::legacy::tracking::TrackerTLD::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 245 · prototype

```
Ptr<legacy::TrackerTLD> cv::legacy::tracking::TrackerTLD::create(const TrackerTLD::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters TLD parameters TrackerTLD::Params
```

<a id="sym-717708"></a>

## cv::legacy::tracking::TrackerTLD::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 247 · prototype

```
CV_WRAP Ptr<legacy::TrackerTLD> cv::legacy::tracking::TrackerTLD::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717709"></a>

## cv::legacy::tracking::TrackerTLD::~TrackerTLD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 249 · function

```
cv::legacy::tracking::TrackerTLD::~TrackerTLD()
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-717710"></a>

## cv::legacy::tracking::TrackerKCF::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 273 · prototype

```
void cv::legacy::tracking::TrackerKCF::Params::read(const FileNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-717711"></a>

## cv::legacy::tracking::TrackerKCF::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 274 · prototype

```
void cv::legacy::tracking::TrackerKCF::Params::write(FileStorage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-717712"></a>

## cv::legacy::tracking::TrackerKCF::setFeatureExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 277 · prototype

```
void cv::legacy::tracking::TrackerKCF::setFeatureExtractor(void (*)(const Mat,const Rect,Mat &),bool pca_func=false)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717713"></a>

## cv::legacy::tracking::TrackerKCF::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 282 · prototype

```
Ptr<legacy::TrackerKCF> cv::legacy::tracking::TrackerKCF::create(const TrackerKCF::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters KCF parameters TrackerKCF::Params
```

<a id="sym-717714"></a>

## cv::legacy::tracking::TrackerKCF::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 284 · prototype

```
CV_WRAP Ptr<legacy::TrackerKCF> cv::legacy::tracking::TrackerKCF::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717715"></a>

## cv::legacy::tracking::TrackerKCF::~TrackerKCF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 286 · function

```
cv::legacy::tracking::TrackerKCF::~TrackerKCF()
```

AST · строки 286–286

```
286 Пустое тело функции.
```

<a id="sym-717716"></a>

## cv::legacy::tracking::TrackerMOSSE::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 339 · prototype

```
CV_WRAP Ptr<legacy::TrackerMOSSE> cv::legacy::tracking::TrackerMOSSE::create()
```

Комментарий исходника

```
@brief Constructor
```

<a id="sym-717717"></a>

## cv::legacy::tracking::TrackerMOSSE::~TrackerMOSSE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 341 · function

```
cv::legacy::tracking::TrackerMOSSE::~TrackerMOSSE()
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-717718"></a>

## cv::legacy::tracking::MultiTracker::MultiTracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 358 · prototype

```
CV_WRAP cv::legacy::tracking::MultiTracker::MultiTracker()
```

Комментарий исходника

```
\brief Constructor.
```

<a id="sym-717719"></a>

## cv::legacy::tracking::MultiTracker::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 372 · prototype

```
CV_WRAP bool cv::legacy::tracking::MultiTracker::add(Ptr<cv::legacy::Tracker> newTracker,InputArray image,const Rect2d & boundingBox)
```

Комментарий исходника

```
\brief Add a new object to be tracked.

@param newTracker tracking algorithm to be used
@param image input image
@param boundingBox a rectangle represents ROI of the tracked object
```

<a id="sym-717720"></a>

## cv::legacy::tracking::MultiTracker::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 380 · prototype

```
bool cv::legacy::tracking::MultiTracker::add(std::vector<Ptr<legacy::Tracker>> newTrackers,InputArray image,std::vector<Rect2d> boundingBox)
```

Комментарий исходника

```
\brief Add a set of objects to be tracked.
@param newTrackers list of tracking algorithms to be used
@param image input image
@param boundingBox list of the tracked objects
```

<a id="sym-717721"></a>

## cv::legacy::tracking::MultiTracker::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 387 · prototype

```
bool cv::legacy::tracking::MultiTracker::update(InputArray image)
```

Комментарий исходника

```
\brief Update the current tracking status.
The result will be saved in the internal storage.
@param image input image
```

<a id="sym-717722"></a>

## cv::legacy::tracking::MultiTracker::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 394 · prototype

```
CV_WRAP bool cv::legacy::tracking::MultiTracker::update(InputArray image,CV_OUT std::vector<Rect2d> & boundingBox)
```

Комментарий исходника

```
\brief Update the current tracking status.
@param image input image
@param boundingBox the tracking result, represent a list of ROIs of the tracked objects.
```

<a id="sym-717723"></a>

## cv::legacy::tracking::MultiTracker::getObjects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 399 · prototype

```
CV_WRAP const std::vector<Rect2d> & cv::legacy::tracking::MultiTracker::getObjects() const
```

Комментарий исходника

```
\brief Returns a reference to a storage for the tracked objects, each object corresponds to one tracker algorithm
```

<a id="sym-717724"></a>

## cv::legacy::tracking::MultiTracker::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 404 · prototype

```
CV_WRAP Ptr<MultiTracker> cv::legacy::tracking::MultiTracker::create()
```

Комментарий исходника

```
\brief Returns a pointer to a new instance of MultiTracker
```

<a id="sym-717725"></a>

## cv::legacy::tracking::MultiTracker_Alt::MultiTracker_Alt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 425 · function

```
cv::legacy::tracking::MultiTracker_Alt::MultiTracker_Alt()
```

Выполняет присваивание targetNum из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–428

```
427 Записывает в targetNum значение 0
```

<a id="sym-717726"></a>

## cv::legacy::tracking::MultiTracker_Alt::addTarget

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 437 · prototype

```
bool cv::legacy::tracking::MultiTracker_Alt::addTarget(InputArray image,const Rect2d & boundingBox,Ptr<legacy::Tracker> tracker_algorithm)
```

Комментарий исходника

```
@brief Add a new target to a tracking-list and initialize the tracker with a known bounding box that surrounded the target
@param image The initial frame
@param boundingBox The initial bounding box of target
@param tracker_algorithm Multi-tracker algorithm

@return True if new target initialization went succesfully, false otherwise
```

<a id="sym-717727"></a>

## cv::legacy::tracking::MultiTracker_Alt::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 446 · prototype

```
bool cv::legacy::tracking::MultiTracker_Alt::update(InputArray image)
```

Комментарий исходника

```
@brief Update all trackers from the tracking-list, find a new most likely bounding boxes for the targets
@param image The current frame

@return True means that all targets were located and false means that tracker couldn't locate one of the targets in
current frame. Note, that latter *does not* imply that tracker has failed, maybe target is indeed
missing from the frame (say, out of sight)
```

<a id="sym-717728"></a>

## cv::legacy::tracking::MultiTrackerTLD::update_opt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 492 · prototype

```
bool cv::legacy::tracking::MultiTrackerTLD::update_opt(InputArray image)
```

Комментарий исходника

```
@brief Update all trackers from the tracking-list, find a new most likely bounding boxes for the targets by
optimized update method using some techniques to speedup calculations specifically for MO TLD. The only limitation
is that all target bounding boxes should have approximately same aspect ratios. Speed boost is around 20%

@param image The current frame.

@return True means that all targets were located and false means that tracker couldn't locate one of the targets in
current frame. Note, that latter *does not* imply that tracker has failed, maybe target is indeed
missing from the frame (say, out of sight)
```

<a id="sym-717729"></a>

## cv::legacy::tracking::TrackerCSRT::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 508 · prototype

```
void cv::legacy::tracking::TrackerCSRT::Params::read(const FileNode &)
```

Комментарий исходника

```
\brief Read parameters from a file
```

<a id="sym-717730"></a>

## cv::legacy::tracking::TrackerCSRT::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 513 · prototype

```
void cv::legacy::tracking::TrackerCSRT::Params::write(cv::FileStorage & fs) const
```

Комментарий исходника

```
\brief Write parameters to a file
```

<a id="sym-717731"></a>

## cv::legacy::tracking::TrackerCSRT::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 519 · prototype

```
Ptr<legacy::TrackerCSRT> cv::legacy::tracking::TrackerCSRT::create(const TrackerCSRT::Params & parameters)
```

Комментарий исходника

```
@brief Constructor
@param parameters CSRT parameters TrackerCSRT::Params
```

<a id="sym-717732"></a>

## cv::legacy::tracking::TrackerCSRT::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 521 · prototype

```
CV_WRAP Ptr<legacy::TrackerCSRT> cv::legacy::tracking::TrackerCSRT::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-717733"></a>

## cv::legacy::tracking::TrackerCSRT::setInitialMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 523 · prototype

```
CV_WRAP void cv::legacy::tracking::TrackerCSRT::setInitialMask(InputArray mask)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717734"></a>

## cv::legacy::tracking::TrackerCSRT::~TrackerCSRT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 525 · function

```
cv::legacy::tracking::TrackerCSRT::~TrackerCSRT()
```

AST · строки 525–525

```
525 Пустое тело функции.
```

<a id="sym-717735"></a>

## cv::legacy::tracking::upgradeTrackingAPI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/tracking/tracking_legacy.hpp, строка 529 · prototype

```
CV_EXPORTS_W Ptr<cv::Tracker> cv::legacy::tracking::upgradeTrackingAPI(const Ptr<legacy::Tracker> & legacy_tracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-717736"></a>

## cv::unreal::SetMallocAndFree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/unreal.hpp, строка 18 · prototype

```
CV_EXPORTS_W void cv::unreal::SetMallocAndFree(TUnrealMalloc,TUnrealFree)
```

Комментарий исходника

```
Replaces the malloc and free functions used in the operator new/delete overrides
```

<a id="sym-717737"></a>

## cv::BackgroundSubtractor::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 72 · prototype

```
CV_WRAP void cv::BackgroundSubtractor::apply(InputArray image,OutputArray fgmask,double learningRate=-1)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717738"></a>

## cv::BackgroundSubtractor::getBackgroundImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 81 · prototype

```
CV_WRAP void cv::BackgroundSubtractor::getBackgroundImage(OutputArray backgroundImage) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717739"></a>

## cv::BackgroundSubtractorMOG2::getHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 95 · prototype

```
CV_WRAP int cv::BackgroundSubtractorMOG2::getHistory() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717740"></a>

## cv::BackgroundSubtractorMOG2::setHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 98 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setHistory(int history)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717741"></a>

## cv::BackgroundSubtractorMOG2::getNMixtures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 102 · prototype

```
CV_WRAP int cv::BackgroundSubtractorMOG2::getNMixtures() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717742"></a>

## cv::BackgroundSubtractorMOG2::setNMixtures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 107 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setNMixtures(int nmixtures)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717743"></a>

## cv::BackgroundSubtractorMOG2::getBackgroundRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 115 · prototype

```
CV_WRAP double cv::BackgroundSubtractorMOG2::getBackgroundRatio() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717744"></a>

## cv::BackgroundSubtractorMOG2::setBackgroundRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 118 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setBackgroundRatio(double ratio)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717745"></a>

## cv::BackgroundSubtractorMOG2::getVarThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 125 · prototype

```
CV_WRAP double cv::BackgroundSubtractorMOG2::getVarThreshold() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717746"></a>

## cv::BackgroundSubtractorMOG2::setVarThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 128 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setVarThreshold(double varThreshold)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717747"></a>

## cv::BackgroundSubtractorMOG2::getVarThresholdGen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 138 · prototype

```
CV_WRAP double cv::BackgroundSubtractorMOG2::getVarThresholdGen() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717748"></a>

## cv::BackgroundSubtractorMOG2::setVarThresholdGen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 141 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setVarThresholdGen(double varThresholdGen)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717749"></a>

## cv::BackgroundSubtractorMOG2::getVarInit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 145 · prototype

```
CV_WRAP double cv::BackgroundSubtractorMOG2::getVarInit() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717750"></a>

## cv::BackgroundSubtractorMOG2::setVarInit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 148 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setVarInit(double varInit)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717751"></a>

## cv::BackgroundSubtractorMOG2::getVarMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 150 · prototype

```
CV_WRAP double cv::BackgroundSubtractorMOG2::getVarMin() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717752"></a>

## cv::BackgroundSubtractorMOG2::setVarMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 151 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setVarMin(double varMin)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717753"></a>

## cv::BackgroundSubtractorMOG2::getVarMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 153 · prototype

```
CV_WRAP double cv::BackgroundSubtractorMOG2::getVarMax() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717754"></a>

## cv::BackgroundSubtractorMOG2::setVarMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 154 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setVarMax(double varMax)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717755"></a>

## cv::BackgroundSubtractorMOG2::getComplexityReductionThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 162 · prototype

```
CV_WRAP double cv::BackgroundSubtractorMOG2::getComplexityReductionThreshold() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717756"></a>

## cv::BackgroundSubtractorMOG2::setComplexityReductionThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 165 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setComplexityReductionThreshold(double ct)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717757"></a>

## cv::BackgroundSubtractorMOG2::getDetectShadows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 172 · prototype

```
CV_WRAP bool cv::BackgroundSubtractorMOG2::getDetectShadows() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717758"></a>

## cv::BackgroundSubtractorMOG2::setDetectShadows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 175 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setDetectShadows(bool detectShadows)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717759"></a>

## cv::BackgroundSubtractorMOG2::getShadowValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 182 · prototype

```
CV_WRAP int cv::BackgroundSubtractorMOG2::getShadowValue() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717760"></a>

## cv::BackgroundSubtractorMOG2::setShadowValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 185 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setShadowValue(int value)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717761"></a>

## cv::BackgroundSubtractorMOG2::getShadowThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 194 · prototype

```
CV_WRAP double cv::BackgroundSubtractorMOG2::getShadowThreshold() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717762"></a>

## cv::BackgroundSubtractorMOG2::setShadowThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 197 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::setShadowThreshold(double threshold)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717763"></a>

## cv::BackgroundSubtractorMOG2::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 208 · prototype

```
CV_WRAP void cv::BackgroundSubtractorMOG2::apply(InputArray image,OutputArray fgmask,double learningRate=-1)
```

Комментарий исходника

```
@brief Computes a foreground mask.

@param image Next video frame. Floating point frame will be used without scaling and should be in range \f$[0,255]\f$.
@param fgmask The output foreground mask as an 8-bit binary image.
@param learningRate The value between 0 and 1 that indicates how fast the background model is
learnt. Negative parameter value makes the algorithm to use some automatically chosen learning
rate. 0 means that the background model is not updated at all, 1 means that the background model
is completely reinitialized from the last frame.
```

<a id="sym-717764"></a>

## cv::createBackgroundSubtractorMOG2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 221 · prototype

```
CV_EXPORTS_W Ptr<BackgroundSubtractorMOG2> cv::createBackgroundSubtractorMOG2(int history=500,double varThreshold=16,bool detectShadows=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-717765"></a>

## cv::BackgroundSubtractorKNN::getHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 234 · prototype

```
CV_WRAP int cv::BackgroundSubtractorKNN::getHistory() const
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717766"></a>

## cv::BackgroundSubtractorKNN::setHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 237 · prototype

```
CV_WRAP void cv::BackgroundSubtractorKNN::setHistory(int history)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717767"></a>

## cv::BackgroundSubtractorKNN::getNSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 241 · prototype

```
CV_WRAP int cv::BackgroundSubtractorKNN::getNSamples() const
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717768"></a>

## cv::BackgroundSubtractorKNN::setNSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 246 · prototype

```
CV_WRAP void cv::BackgroundSubtractorKNN::setNSamples(int _nN)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717769"></a>

## cv::BackgroundSubtractorKNN::getDist2Threshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 253 · prototype

```
CV_WRAP double cv::BackgroundSubtractorKNN::getDist2Threshold() const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717770"></a>

## cv::BackgroundSubtractorKNN::setDist2Threshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 256 · prototype

```
CV_WRAP void cv::BackgroundSubtractorKNN::setDist2Threshold(double _dist2Threshold)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717771"></a>

## cv::BackgroundSubtractorKNN::getkNNSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 263 · prototype

```
CV_WRAP int cv::BackgroundSubtractorKNN::getkNNSamples() const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717772"></a>

## cv::BackgroundSubtractorKNN::setkNNSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 266 · prototype

```
CV_WRAP void cv::BackgroundSubtractorKNN::setkNNSamples(int _nkNN)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717773"></a>

## cv::BackgroundSubtractorKNN::getDetectShadows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 273 · prototype

```
CV_WRAP bool cv::BackgroundSubtractorKNN::getDetectShadows() const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717774"></a>

## cv::BackgroundSubtractorKNN::setDetectShadows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 276 · prototype

```
CV_WRAP void cv::BackgroundSubtractorKNN::setDetectShadows(bool detectShadows)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717775"></a>

## cv::BackgroundSubtractorKNN::getShadowValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 283 · prototype

```
CV_WRAP int cv::BackgroundSubtractorKNN::getShadowValue() const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717776"></a>

## cv::BackgroundSubtractorKNN::setShadowValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 286 · prototype

```
CV_WRAP void cv::BackgroundSubtractorKNN::setShadowValue(int value)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717777"></a>

## cv::BackgroundSubtractorKNN::getShadowThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 295 · prototype

```
CV_WRAP double cv::BackgroundSubtractorKNN::getShadowThreshold() const
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717778"></a>

## cv::BackgroundSubtractorKNN::setShadowThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 298 · prototype

```
CV_WRAP void cv::BackgroundSubtractorKNN::setShadowThreshold(double threshold)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717779"></a>

## cv::createBackgroundSubtractorKNN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/background_segm.hpp, строка 310 · prototype

```
CV_EXPORTS_W Ptr<BackgroundSubtractorKNN> cv::createBackgroundSubtractorKNN(int history=500,double dist2Threshold=400.0,bool detectShadows=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-717780"></a>

## cv::detail::tracking::TrackerFeature::~TrackerFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 35 · prototype

```
cv::detail::tracking::TrackerFeature::~TrackerFeature()
```

Реализация для этой записи пока не установлена.

<a id="sym-717781"></a>

## cv::detail::tracking::TrackerFeature::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 41 · prototype

```
void cv::detail::tracking::TrackerFeature::compute(const std::vector<Mat> & images,Mat & response)
```

Комментарий исходника

```
@brief Compute the features in the images collection
@param images The images
@param response The output response
```

<a id="sym-717782"></a>

## cv::detail::tracking::TrackerFeature::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 44 · prototype

```
bool cv::detail::tracking::TrackerFeature::computeImpl(const std::vector<Mat> & images,Mat & response)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717783"></a>

## cv::detail::tracking::TrackerFeatureSet::TrackerFeatureSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 62 · prototype

```
cv::detail::tracking::TrackerFeatureSet::TrackerFeatureSet()
```

Вхождение вызова · строки 62–62

```
62 В теле другой функции вызывается TrackerFeatureSet(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717784"></a>

## cv::detail::tracking::TrackerFeatureSet::~TrackerFeatureSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 64 · prototype

```
cv::detail::tracking::TrackerFeatureSet::~TrackerFeatureSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-717785"></a>

## cv::detail::tracking::TrackerFeatureSet::extraction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 69 · prototype

```
void cv::detail::tracking::TrackerFeatureSet::extraction(const std::vector<Mat> & images)
```

Комментарий исходника

```
@brief Extract features from the images collection
@param images The input images
```

<a id="sym-717786"></a>

## cv::detail::tracking::TrackerFeatureSet::addTrackerFeature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 74 · prototype

```
bool cv::detail::tracking::TrackerFeatureSet::addTrackerFeature(const Ptr<TrackerFeature> & feature)
```

Комментарий исходника

```
@brief Add TrackerFeature in the collection. Return true if TrackerFeature is added, false otherwise
@param feature The TrackerFeature class
```

<a id="sym-717787"></a>

## cv::detail::tracking::TrackerFeatureSet::getTrackerFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 78 · prototype

```
const std::vector<Ptr<TrackerFeature>> & cv::detail::tracking::TrackerFeatureSet::getTrackerFeatures() const
```

Комментарий исходника

```
@brief Get the TrackerFeature collection (TrackerFeature name, TrackerFeature pointer)
```

<a id="sym-717788"></a>

## cv::detail::tracking::TrackerFeatureSet::getResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 83 · prototype

```
const std::vector<Mat> & cv::detail::tracking::TrackerFeatureSet::getResponses() const
```

Комментарий исходника

```
@brief Get the responses
@note Be sure to call extraction before getResponses Example TrackerFeatureSet::getResponses
```

<a id="sym-717789"></a>

## cv::detail::tracking::TrackerFeatureSet::clearResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 86 · prototype

```
void cv::detail::tracking::TrackerFeatureSet::clearResponses()
```

Реализация для этой записи пока не установлена.

<a id="sym-717790"></a>

## cv::detail::tracking::TrackerSamplerAlgorithm::~TrackerSamplerAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 101 · prototype

```
cv::detail::tracking::TrackerSamplerAlgorithm::~TrackerSamplerAlgorithm()
```

Реализация для этой записи пока не установлена.

<a id="sym-717791"></a>

## cv::detail::tracking::TrackerSamplerAlgorithm::sampling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 112 · prototype

```
bool cv::detail::tracking::TrackerSamplerAlgorithm::sampling(const Mat & image,const Rect & boundingBox,std::vector<Mat> & sample)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717792"></a>

## cv::detail::tracking::TrackerSampler::TrackerSampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 131 · prototype

```
cv::detail::tracking::TrackerSampler::TrackerSampler()
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается TrackerSampler(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717793"></a>

## cv::detail::tracking::TrackerSampler::~TrackerSampler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 133 · prototype

```
cv::detail::tracking::TrackerSampler::~TrackerSampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-717794"></a>

## cv::detail::tracking::TrackerSampler::sampling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 139 · prototype

```
void cv::detail::tracking::TrackerSampler::sampling(const Mat & image,Rect boundingBox)
```

Комментарий исходника

```
@brief Computes the regions starting from a position in an image
@param image The current frame
@param boundingBox The bounding box from which regions can be calculated
```

<a id="sym-717795"></a>

## cv::detail::tracking::TrackerSampler::getSamplers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 143 · prototype

```
const std::vector<Ptr<TrackerSamplerAlgorithm>> & cv::detail::tracking::TrackerSampler::getSamplers() const
```

Комментарий исходника

```
@brief Return the collection of the TrackerSamplerAlgorithm
```

<a id="sym-717796"></a>

## cv::detail::tracking::TrackerSampler::getSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 147 · prototype

```
const std::vector<Mat> & cv::detail::tracking::TrackerSampler::getSamples() const
```

Комментарий исходника

```
@brief Return the samples from all TrackerSamplerAlgorithm, @cite AAM Fig. 1 variable Sk
```

<a id="sym-717797"></a>

## cv::detail::tracking::TrackerSampler::addTrackerSamplerAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 152 · prototype

```
bool cv::detail::tracking::TrackerSampler::addTrackerSamplerAlgorithm(const Ptr<TrackerSamplerAlgorithm> & sampler)
```

Комментарий исходника

```
@brief Add TrackerSamplerAlgorithm in the collection. Return true if sampler is added, false otherwise
@param sampler The TrackerSamplerAlgorithm
```

<a id="sym-717798"></a>

## cv::detail::tracking::TrackerSampler::clearSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 159 · prototype

```
void cv::detail::tracking::TrackerSampler::clearSamples()
```

Реализация для этой записи пока не установлена.

<a id="sym-717799"></a>

## cv::detail::tracking::TrackerTargetState::~TrackerTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 174 · function

```
cv::detail::tracking::TrackerTargetState::~TrackerTargetState()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-717800"></a>

## cv::detail::tracking::TrackerTargetState::getTargetPosition

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 178 · prototype

```
Point2f cv::detail::tracking::TrackerTargetState::getTargetPosition() const
```

Комментарий исходника

```
@brief Get the position
@return The position
```

<a id="sym-717801"></a>

## cv::detail::tracking::TrackerTargetState::setTargetPosition

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 183 · prototype

```
void cv::detail::tracking::TrackerTargetState::setTargetPosition(const Point2f & position)
```

Комментарий исходника

```
@brief Set the position
@param position The position
```

<a id="sym-717802"></a>

## cv::detail::tracking::TrackerTargetState::getTargetWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 187 · prototype

```
int cv::detail::tracking::TrackerTargetState::getTargetWidth() const
```

Комментарий исходника

```
@brief Get the width of the target
@return The width of the target
```

<a id="sym-717803"></a>

## cv::detail::tracking::TrackerTargetState::setTargetWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 192 · prototype

```
void cv::detail::tracking::TrackerTargetState::setTargetWidth(int width)
```

Комментарий исходника

```
@brief Set the width of the target
@param width The width of the target
```

<a id="sym-717804"></a>

## cv::detail::tracking::TrackerTargetState::getTargetHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 196 · prototype

```
int cv::detail::tracking::TrackerTargetState::getTargetHeight() const
```

Комментарий исходника

```
@brief Get the height of the target
@return The height of the target
```

<a id="sym-717805"></a>

## cv::detail::tracking::TrackerTargetState::setTargetHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 201 · prototype

```
void cv::detail::tracking::TrackerTargetState::setTargetHeight(int height)
```

Комментарий исходника

```
@brief Set the height of the target
@param height The height of the target
```

<a id="sym-717806"></a>

## cv::detail::tracking::TrackerStateEstimator::~TrackerStateEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 233 · prototype

```
cv::detail::tracking::TrackerStateEstimator::~TrackerStateEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-717807"></a>

## cv::detail::tracking::TrackerStateEstimator::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 238 · prototype

```
Ptr<TrackerTargetState> cv::detail::tracking::TrackerStateEstimator::estimate(const std::vector<ConfidenceMap> & confidenceMaps)
```

Комментарий исходника

```
@brief Estimate the most likely target state, return the estimated state
@param confidenceMaps The overall appearance model as a list of :cConfidenceMap
```

<a id="sym-717808"></a>

## cv::detail::tracking::TrackerStateEstimator::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 243 · prototype

```
void cv::detail::tracking::TrackerStateEstimator::update(std::vector<ConfidenceMap> & confidenceMaps)
```

Комментарий исходника

```
@brief Update the ConfidenceMap with the scores
@param confidenceMaps The overall appearance model as a list of :cConfidenceMap
```

<a id="sym-717809"></a>

## cv::detail::tracking::TrackerStateEstimator::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 256 · prototype

```
Ptr<TrackerStateEstimator> cv::detail::tracking::TrackerStateEstimator::create(const String & trackeStateEstimatorType)
```

Комментарий исходника

```
@brief Create TrackerStateEstimator by tracker state estimator type
@param trackeStateEstimatorType The TrackerStateEstimator name

The modes available now:

-   "BOOSTING" -- Boosting-based discriminative appearance models. See @cite AMVOT section 4.4

The modes available soon:

-   "SVM" -- SVM-based discriminative appearance models. See @cite AMVOT section 4.5
```

<a id="sym-717810"></a>

## cv::detail::tracking::TrackerStateEstimator::getClassName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 260 · prototype

```
String cv::detail::tracking::TrackerStateEstimator::getClassName() const
```

Комментарий исходника

```
@brief Get the name of the specific TrackerStateEstimator
```

<a id="sym-717811"></a>

## cv::detail::tracking::TrackerStateEstimator::estimateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 263 · prototype

```
Ptr<TrackerTargetState> cv::detail::tracking::TrackerStateEstimator::estimateImpl(const std::vector<ConfidenceMap> & confidenceMaps)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717812"></a>

## cv::detail::tracking::TrackerStateEstimator::updateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 264 · prototype

```
void cv::detail::tracking::TrackerStateEstimator::updateImpl(std::vector<ConfidenceMap> & confidenceMaps)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717813"></a>

## cv::detail::tracking::TrackerModel::TrackerModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 279 · prototype

```
cv::detail::tracking::TrackerModel::TrackerModel()
```

Вхождение вызова · строки 279–279

```
279 В теле другой функции вызывается TrackerModel(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717814"></a>

## cv::detail::tracking::TrackerModel::~TrackerModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 281 · prototype

```
cv::detail::tracking::TrackerModel::~TrackerModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-717815"></a>

## cv::detail::tracking::TrackerModel::setTrackerStateEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 287 · prototype

```
bool cv::detail::tracking::TrackerModel::setTrackerStateEstimator(Ptr<TrackerStateEstimator> trackerStateEstimator)
```

Комментарий исходника

```
@brief Set TrackerEstimator, return true if the tracker state estimator is added, false otherwise
@param trackerStateEstimator The TrackerStateEstimator
@note You can add only one TrackerStateEstimator
```

<a id="sym-717816"></a>

## cv::detail::tracking::TrackerModel::modelEstimation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 294 · prototype

```
void cv::detail::tracking::TrackerModel::modelEstimation(const std::vector<Mat> & responses)
```

Комментарий исходника

```
@brief Estimate the most likely target location

@cite AAM ME, Model Estimation table I
@param responses Features extracted from TrackerFeatureSet
```

<a id="sym-717817"></a>

## cv::detail::tracking::TrackerModel::modelUpdate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 300 · prototype

```
void cv::detail::tracking::TrackerModel::modelUpdate()
```

Комментарий исходника

```
@brief Update the model

@cite AAM MU, Model Update table I
```

<a id="sym-717818"></a>

## cv::detail::tracking::TrackerModel::runStateEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 304 · prototype

```
bool cv::detail::tracking::TrackerModel::runStateEstimator()
```

Комментарий исходника

```
@brief Run the TrackerStateEstimator, return true if is possible to estimate a new state, false otherwise
```

<a id="sym-717819"></a>

## cv::detail::tracking::TrackerModel::setLastTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 309 · prototype

```
void cv::detail::tracking::TrackerModel::setLastTargetState(const Ptr<TrackerTargetState> & lastTargetState)
```

Комментарий исходника

```
@brief Set the current TrackerTargetState in the Trajectory
@param lastTargetState The current TrackerTargetState
```

<a id="sym-717820"></a>

## cv::detail::tracking::TrackerModel::getLastTargetState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 313 · prototype

```
Ptr<TrackerTargetState> cv::detail::tracking::TrackerModel::getLastTargetState() const
```

Комментарий исходника

```
@brief Get the last TrackerTargetState from Trajectory
```

<a id="sym-717821"></a>

## cv::detail::tracking::TrackerModel::getConfidenceMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 317 · prototype

```
const std::vector<ConfidenceMap> & cv::detail::tracking::TrackerModel::getConfidenceMaps() const
```

Комментарий исходника

```
@brief Get the list of the ConfidenceMap
```

<a id="sym-717822"></a>

## cv::detail::tracking::TrackerModel::getLastConfidenceMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 321 · prototype

```
const ConfidenceMap & cv::detail::tracking::TrackerModel::getLastConfidenceMap() const
```

Комментарий исходника

```
@brief Get the last ConfidenceMap for the current frame
```

<a id="sym-717823"></a>

## cv::detail::tracking::TrackerModel::getTrackerStateEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 325 · prototype

```
Ptr<TrackerStateEstimator> cv::detail::tracking::TrackerModel::getTrackerStateEstimator() const
```

Комментарий исходника

```
@brief Get the TrackerStateEstimator
```

<a id="sym-717824"></a>

## cv::detail::tracking::TrackerModel::clearCurrentConfidenceMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 328 · prototype

```
void cv::detail::tracking::TrackerModel::clearCurrentConfidenceMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-717825"></a>

## cv::detail::tracking::TrackerModel::modelEstimationImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 337 · prototype

```
void cv::detail::tracking::TrackerModel::modelEstimationImpl(const std::vector<Mat> & responses)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717826"></a>

## cv::detail::tracking::TrackerModel::modelUpdateImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 338 · prototype

```
void cv::detail::tracking::TrackerModel::modelUpdateImpl()
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717827"></a>

## cv::detail::tracking::TrackerSamplerCSC::~TrackerSamplerCSC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 352 · prototype

```
cv::detail::tracking::TrackerSamplerCSC::~TrackerSamplerCSC()
```

Реализация для этой записи пока не установлена.

<a id="sym-717828"></a>

## cv::detail::tracking::TrackerSamplerCSC::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 365 · prototype

```
cv::detail::tracking::TrackerSamplerCSC::Params::Params()
```

Вхождение вызова · строки 365–365

```
365 В теле другой функции вызывается Params(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717829"></a>

## cv::detail::tracking::TrackerSamplerCSC::TrackerSamplerCSC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 377 · prototype

```
cv::detail::tracking::TrackerSamplerCSC::TrackerSamplerCSC(const TrackerSamplerCSC::Params & parameters=TrackerSamplerCSC::Params ())
```

Комментарий исходника

```
@brief Constructor
@param parameters TrackerSamplerCSC parameters TrackerSamplerCSC::Params
```

<a id="sym-717830"></a>

## cv::detail::tracking::TrackerSamplerCSC::setMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 390 · prototype

```
void cv::detail::tracking::TrackerSamplerCSC::setMode(int samplingMode)
```

Комментарий исходника

```
@brief Set the sampling mode of TrackerSamplerCSC
@param samplingMode The sampling mode

The modes are:

-   "MODE_INIT_POS = 1" -- for the positive sampling in initialization step
-   "MODE_INIT_NEG = 2" -- for the negative sampling in initialization step
-   "MODE_TRACK_POS = 3" -- for the positive sampling in update step
-   "MODE_TRACK_NEG = 4" -- for the negative sampling in update step
-   "MODE_DETECT = 5" -- for the sampling in detection step
```

<a id="sym-717831"></a>

## cv::detail::tracking::TrackerSamplerCSC::sampling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 392 · prototype

```
bool cv::detail::tracking::TrackerSamplerCSC::sampling(const Mat & image,const Rect & boundingBox,std::vector<Mat> & sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-717832"></a>

## cv::detail::tracking::TrackerSamplerCSC::sampleImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/detail/tracking.detail.hpp, строка 399 · prototype

```
std::vector<Mat> cv::detail::tracking::TrackerSamplerCSC::sampleImage(const Mat & img,int x,int y,int w,int h,float inrad,float outrad=0,int maxnum=1000000)
```

Реализация для этой записи пока не установлена.

<a id="sym-717833"></a>

## cv::CamShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 79 · prototype

```
CV_EXPORTS_W RotatedRect cv::CamShift(InputArray probImage,CV_IN_OUT Rect & window,TermCriteria criteria)
```

Комментарий исходника

```
@brief Finds an object center, size, and orientation.

@param probImage Back projection of the object histogram. See calcBackProject.
@param window Initial search window.
@param criteria Stop criteria for the underlying meanShift.
returns
(in old interfaces) Number of iterations CAMSHIFT took to converge
The function implements the CAMSHIFT object tracking algorithm @cite Bradski98 . First, it finds an
object center using meanShift and then adjusts the window size and finds the optimal rotation. The
function returns the rotated rectangle structure that includes the object position, size, and
orientation. The next position of the search window can be obtained with RotatedRect::boundingRect()

See the OpenCV sample camshiftdemo.c that tracks colored objects.

@note
-   (Python) A sample explaining the camshift tracking algorithm can be found at
opencv_source_code/samples/python/camshift.py
```

<a id="sym-717834"></a>

## cv::meanShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 104 · prototype

```
CV_EXPORTS_W int cv::meanShift(InputArray probImage,CV_IN_OUT Rect & window,TermCriteria criteria)
```

Комментарий исходника

```
@brief Finds an object on a back projection image.

@param probImage Back projection of the object histogram. See calcBackProject for details.
@param window Initial search window.
@param criteria Stop criteria for the iterative search algorithm.
returns
:   Number of iterations CAMSHIFT took to converge.
The function implements the iterative object search algorithm. It takes the input back projection of
an object and the initial position. The mass center in window of the back projection image is
computed and the search window center shifts to the mass center. The procedure is repeated until the
specified number of iterations criteria.maxCount is done or until the window center shifts by less
than criteria.epsilon. The algorithm is used inside CamShift and, unlike CamShift , the search
window size or orientation do not change during the search. You can simply pass the output of
calcBackProject to this function. But better results can be obtained if you pre-filter the back
projection and remove the noise. For example, you can do this by retrieving connected components
with findContours , throwing away contours with small area ( contourArea ), and rendering the
remaining contours with drawContours.
```

<a id="sym-717835"></a>

## cv::buildOpticalFlowPyramid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 121 · prototype

```
CV_EXPORTS_W int cv::buildOpticalFlowPyramid(InputArray img,OutputArrayOfArrays pyramid,Size winSize,int maxLevel,bool withDerivatives=true,int pyrBorder=BORDER_REFLECT_101,int derivBorder=BORDER_CONSTANT,bool tryReuseInputImage=true)
```

Комментарий исходника

```
@brief Constructs the image pyramid which can be passed to calcOpticalFlowPyrLK.

@param img 8-bit input image.
@param pyramid output pyramid.
@param winSize window size of optical flow algorithm. Must be not less than winSize argument of
calcOpticalFlowPyrLK. It is needed to calculate required padding for pyramid levels.
@param maxLevel 0-based maximal pyramid level number.
@param withDerivatives set to precompute gradients for the every pyramid level. If pyramid is
constructed without the gradients then calcOpticalFlowPyrLK will calculate them internally.
@param pyrBorder the border mode for pyramid layers.
@param derivBorder the border mode for gradients.
@param tryReuseInputImage put ROI of input image into the pyramid if possible. You can pass false
to force data copying.
@return number of levels in constructed pyramid. Can be less than maxLevel.
```

<a id="sym-717836"></a>

## cv::calcOpticalFlowPyrLK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 178 · prototype

```
CV_EXPORTS_W void cv::calcOpticalFlowPyrLK(InputArray prevImg,InputArray nextImg,InputArray prevPts,InputOutputArray nextPts,OutputArray status,OutputArray err,Size winSize=Size (21,21),int maxLevel=3,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,30,0.01),int flags=0,double minEigThreshold=1e-4)
```

Комментарий исходника

```
@brief Calculates an optical flow for a sparse feature set using the iterative Lucas-Kanade method with
pyramids.

@param prevImg first 8-bit input image or pyramid constructed by buildOpticalFlowPyramid.
@param nextImg second input image or pyramid of the same size and the same type as prevImg.
@param prevPts vector of 2D points for which the flow needs to be found; point coordinates must be
single-precision floating-point numbers.
@param nextPts output vector of 2D points (with single-precision floating-point coordinates)
containing the calculated new positions of input features in the second image; when
OPTFLOW_USE_INITIAL_FLOW flag is passed, the vector must have the same size as in the input.
@param status output status vector (of unsigned chars); each element of the vector is set to 1 if
the flow for the corresponding features has been found, otherwise, it is set to 0.
@param err output vector of errors; each element of the vector is set to an error for the
corresponding feature, type of the error measure can be set in flags parameter; if the flow wasn't
found then the error is not defined (use the status parameter to find such cases).
@param winSize size of the search window at each pyramid level.
@param maxLevel 0-based maximal pyramid level number; if set to 0, pyramids are not used (single
level), if set to 1, two levels are used, and so on; if pyramids are passed to input then
algorithm will use as many levels as pyramids have but no more than maxLevel.
@param criteria parameter, specifying the termination criteria of the iterative search algorithm
(after the specified maximum number of iterations criteria.maxCount or when the search window
moves by less than criteria.epsilon.
@param flags operation flags:
-   **OPTFLOW_USE_INITIAL_FLOW** uses initial estimations, stored in nextPts; if the flag is
not set, then prevPts is copied to nextPts and is considered the initial estimate.
-   **OPTFLOW_LK_GET_MIN_EIGENVALS** use minimum eigen values as an error measure (see
minEigThreshold description); if the flag is not set, then L1 distance between patches
around the original and a moved point, divided by number of pixels in a window, is used as a
error measure.
@param minEigThreshold the algorithm calculates the minimum eigen value of a 2x2 normal matrix of
optical flow equations (this matrix is called a spatial gradient matrix in @cite Bouguet00), divided
by number of pixels in a window; if this value is less than minEigThreshold, then a corresponding
feature is filtered out and its flow is not processed, so it allows to remove bad points and get a
performance boost.

The function implements a sparse iterative version of the Lucas-Kanade optical flow in pyramids. See
@cite Bouguet00 . The function is parallelized with the TBB library.

@note

-   An example using the Lucas-Kanade optical flow algorithm can be found at
opencv_source_code/samples/cpp/lkdemo.cpp
-   (Python) An example using the Lucas-Kanade optical flow algorithm can be found at
opencv_source_code/samples/python/lk_track.py
-   (Python) An example using the Lucas-Kanade tracker for homography matching can be found at
opencv_source_code/samples/python/lk_homography.py
```

<a id="sym-717837"></a>

## cv::calcOpticalFlowFarneback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 223 · prototype

```
CV_EXPORTS_W void cv::calcOpticalFlowFarneback(InputArray prev,InputArray next,InputOutputArray flow,double pyr_scale,int levels,int winsize,int iterations,int poly_n,double poly_sigma,int flags)
```

Комментарий исходника

```
@brief Computes a dense optical flow using the Gunnar Farneback's algorithm.

@param prev first 8-bit single-channel input image.
@param next second input image of the same size and the same type as prev.
@param flow computed flow image that has the same size as prev and type CV_32FC2.
@param pyr_scale parameter, specifying the image scale (\<1) to build pyramids for each image;
pyr_scale=0.5 means a classical pyramid, where each next layer is twice smaller than the previous
one.
@param levels number of pyramid layers including the initial image; levels=1 means that no extra
layers are created and only the original images are used.
@param winsize averaging window size; larger values increase the algorithm robustness to image
noise and give more chances for fast motion detection, but yield more blurred motion field.
@param iterations number of iterations the algorithm does at each pyramid level.
@param poly_n size of the pixel neighborhood used to find polynomial expansion in each pixel;
larger values mean that the image will be approximated with smoother surfaces, yielding more
robust algorithm and more blurred motion field, typically poly_n =5 or 7.
@param poly_sigma standard deviation of the Gaussian that is used to smooth derivatives used as a
basis for the polynomial expansion; for poly_n=5, you can set poly_sigma=1.1, for poly_n=7, a
good value would be poly_sigma=1.5.
@param flags operation flags that can be a combination of the following:
-   **OPTFLOW_USE_INITIAL_FLOW** uses the input flow as an initial flow approximation.
-   **OPTFLOW_FARNEBACK_GAUSSIAN** uses the Gaussian \f$\texttt{winsize}\times\texttt{winsize}\f$
filter instead of a box filter of the same size for optical flow estimation; usually, this
option gives z more accurate flow than with a box filter, at the cost of lower speed;
normally, winsize for a Gaussian window should be set to a larger value to achieve the same
level of robustness.

The function finds an optical flow for each prev pixel using the @cite Farneback2003 algorithm so that

\f[\texttt{prev} (y,x)  \sim \texttt{next} ( y + \texttt{flow} (y,x)[1],  x + \texttt{flow} (y,x)[0])\f]

@note

-   An example using the optical flow algorithm described by Gunnar Farneback can be found at
opencv_source_code/samples/cpp/fback.cpp
-   (Python) An example using the optical flow algorithm described by Gunnar Farneback can be
found at opencv_source_code/samples/python/opt_flow.py
```

<a id="sym-717838"></a>

## cv::estimateRigidTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 258 · prototype

```
CV_DEPRECATED CV_EXPORTS Mat cv::estimateRigidTransform(InputArray src,InputArray dst,bool fullAffine)
```

Комментарий исходника

```
@brief Computes an optimal affine transformation between two 2D point sets.

@param src First input 2D point set stored in std::vector or Mat, or an image stored in Mat.
@param dst Second input 2D point set of the same size and the same type as A, or another image.
@param fullAffine If true, the function finds an optimal affine transformation with no additional
restrictions (6 degrees of freedom). Otherwise, the class of transformations to choose from is
limited to combinations of translation, rotation, and uniform scaling (4 degrees of freedom).

The function finds an optimal affine transform *[A|b]* (a 2 x 3 floating-point matrix) that
approximates best the affine transformation between:

  Two point sets
  Two raster images. In this case, the function first finds some features in the src image and
finds the corresponding features in dst image. After that, the problem is reduced to the first
case.
In case of point sets, the problem is formulated as follows: you need to find a 2x2 matrix *A* and
2x1 vector *b* so that:

\f[[A^*|b^*] = arg  \min _{[A|b]}  \sum _i  \| \texttt{dst}[i] - A { \texttt{src}[i]}^T - b  \| ^2\f]
where src[i] and dst[i] are the i-th points in src and dst, respectively
\f$[A|b]\f$ can be either arbitrary (when fullAffine=true ) or have a form of
\f[\begin{bmatrix} a_{11} & a_{12} & b_1  \\ -a_{12} & a_{11} & b_2  \end{bmatrix}\f]
when fullAffine=false.

@deprecated Use cv::estimateAffine2D, cv::estimateAffinePartial2D instead. If you are using this function
with images, extract points using cv::calcOpticalFlowPyrLK and then use the estimation functions.

@sa
estimateAffine2D, estimateAffinePartial2D, getAffineTransform, getPerspectiveTransform, findHomography
```

<a id="sym-717839"></a>

## cv::computeECC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 279 · prototype

```
CV_EXPORTS_W double cv::computeECC(InputArray templateImage,InputArray inputImage,InputArray inputMask=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-717840"></a>

## cv::findTransformECC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 336 · prototype

```
CV_EXPORTS_W double cv::findTransformECC(InputArray templateImage,InputArray inputImage,InputOutputArray warpMatrix,int motionType,TermCriteria criteria,InputArray inputMask,int gaussFiltSize)
```

Комментарий исходника

```
@brief Finds the geometric transform (warp) between two images in terms of the ECC criterion @cite EP08 .

@param templateImage single-channel template image; CV_8U or CV_32F array.
@param inputImage single-channel input image which should be warped with the final warpMatrix in
order to provide an image similar to templateImage, same type as templateImage.
@param warpMatrix floating-point \f$2\times 3\f$ or \f$3\times 3\f$ mapping matrix (warp).
@param motionType parameter, specifying the type of motion:
-   **MOTION_TRANSLATION** sets a translational motion model; warpMatrix is \f$2\times 3\f$ with
the first \f$2\times 2\f$ part being the unity matrix and the rest two parameters being
estimated.
-   **MOTION_EUCLIDEAN** sets a Euclidean (rigid) transformation as motion model; three
parameters are estimated; warpMatrix is \f$2\times 3\f$.
-   **MOTION_AFFINE** sets an affine motion model (DEFAULT); six parameters are estimated;
warpMatrix is \f$2\times 3\f$.
-   **MOTION_HOMOGRAPHY** sets a homography as a motion model; eight parameters are
estimated;\`warpMatrix\` is \f$3\times 3\f$.
@param criteria parameter, specifying the termination criteria of the ECC algorithm;
criteria.epsilon defines the threshold of the increment in the correlation coefficient between two
iterations (a negative criteria.epsilon makes criteria.maxcount the only termination criterion).
Default values are shown in the declaration above.
@param inputMask An optional mask to indicate valid values of inputImage.
@param gaussFiltSize An optional value indicating size of gaussian blur filter; (DEFAULT: 5)

The function estimates the optimum transformation (warpMatrix) with respect to ECC criterion
(@cite EP08), that is

\f[\texttt{warpMatrix} = \arg\max_{W} \texttt{ECC}(\texttt{templateImage}(x,y),\texttt{inputImage}(x',y'))\f]

where

\f[\begin{bmatrix} x' \\ y' \end{bmatrix} = W \cdot \begin{bmatrix} x \\ y \\ 1 \end{bmatrix}\f]

(the equation holds with homogeneous coordinates for homography). It returns the final enhanced
correlation coefficient, that is the correlation coefficient between the template image and the
final warped input image. When a \f$3\times 3\f$ matrix is given with motionType =0, 1 or 2, the third
row is ignored.

Unlike findHomography and estimateRigidTransform, the function findTransformECC implements an
area-based alignment that builds on intensity similarities. In essence, the function updates the
initial transformation that roughly aligns the images. If this information is missing, the identity
warp (unity matrix) is used as an initialization. Note that if images undergo strong
displacements/rotations, an initial transformation that roughly aligns the images is necessary
(e.g., a simple euclidean/similarity transform that allows for the images showing the same image
content approximately). Use inverse warping in the second image to take an image close to the first
one, i.e. use the flag WARP_INVERSE_MAP with warpAffine or warpPerspective. See also the OpenCV
sample image_alignment.cpp that demonstrates the use of the function. Note that the function throws
an exception if algorithm does not converges.

@sa
computeECC, estimateAffine2D, estimateAffinePartial2D, findHomography
```

<a id="sym-717841"></a>

## cv::findTransformECC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 343 · prototype

```
CV_EXPORTS_W double cv::findTransformECC(InputArray templateImage,InputArray inputImage,InputOutputArray warpMatrix,int motionType=MOTION_AFFINE,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,50,0.001),InputArray inputMask=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-717842"></a>

## cv::KalmanFilter::KalmanFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 363 · prototype

```
CV_WRAP cv::KalmanFilter::KalmanFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-717843"></a>

## cv::KalmanFilter::KalmanFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 370 · prototype

```
CV_WRAP cv::KalmanFilter::KalmanFilter(int dynamParams,int measureParams,int controlParams=0,int type=CV_32F)
```

Комментарий исходника

```
@overload
@param dynamParams Dimensionality of the state.
@param measureParams Dimensionality of the measurement.
@param controlParams Dimensionality of the control vector.
@param type Type of the created matrices that should be CV_32F or CV_64F.
```

<a id="sym-717844"></a>

## cv::KalmanFilter::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 379 · prototype

```
void cv::KalmanFilter::init(int dynamParams,int measureParams,int controlParams=0,int type=CV_32F)
```

Комментарий исходника

```
@brief Re-initializes Kalman filter. The previous content is destroyed.

@param dynamParams Dimensionality of the state.
@param measureParams Dimensionality of the measurement.
@param controlParams Dimensionality of the control vector.
@param type Type of the created matrices that should be CV_32F or CV_64F.
```

<a id="sym-717845"></a>

## cv::KalmanFilter::predict

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 385 · prototype

```
CV_WRAP const Mat & cv::KalmanFilter::predict(const Mat & control=Mat ())
```

Комментарий исходника

```
@brief Computes a predicted state.

@param control The optional input control
```

<a id="sym-717846"></a>

## cv::KalmanFilter::correct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 391 · prototype

```
CV_WRAP const Mat & cv::KalmanFilter::correct(const Mat & measurement)
```

Комментарий исходника

```
@brief Updates the predicted state from the measurement.

@param measurement The measured system parameters
```

<a id="sym-717847"></a>

## cv::readOpticalFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 421 · prototype

```
CV_EXPORTS_W Mat cv::readOpticalFlow(const String & path)
```

Комментарий исходника

```
@brief Read a .flo file

@param path Path to the file to be loaded

The function readOpticalFlow loads a flow field from a file and returns it as a single matrix.
Resulting Mat has a type CV_32FC2 - floating-point, 2-channel. First channel corresponds to the
flow in the horizontal direction (u), second - vertical (v).
```

<a id="sym-717848"></a>

## cv::writeOpticalFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 431 · prototype

```
CV_EXPORTS_W bool cv::writeOpticalFlow(const String & path,InputArray flow)
```

Комментарий исходника

```
@brief Write a .flo to disk

@param path Path to the file to be written
@param flow Flow field to be stored

The function stores a flow field in a file, returns true on success, false otherwise.
The flow field must be a 2-channel, floating-point matrix (CV_32FC2). First channel corresponds
to the flow in the horizontal direction (u), second - vertical (v).
```

<a id="sym-717849"></a>

## cv::DenseOpticalFlow::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 445 · prototype

```
CV_WRAP void cv::DenseOpticalFlow::calc(InputArray I0,InputArray I1,InputOutputArray flow)
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717850"></a>

## cv::DenseOpticalFlow::collectGarbage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 448 · prototype

```
CV_WRAP void cv::DenseOpticalFlow::collectGarbage()
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717851"></a>

## cv::SparseOpticalFlow::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 466 · prototype

```
CV_WRAP void cv::SparseOpticalFlow::calc(InputArray prevImg,InputArray nextImg,InputArray prevPts,InputOutputArray nextPts,OutputArray status,OutputArray err=cv::noArray ())
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717852"></a>

## cv::FarnebackOpticalFlow::getNumLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 478 · prototype

```
CV_WRAP int cv::FarnebackOpticalFlow::getNumLevels() const
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717853"></a>

## cv::FarnebackOpticalFlow::setNumLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 479 · prototype

```
CV_WRAP void cv::FarnebackOpticalFlow::setNumLevels(int numLevels)
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717854"></a>

## cv::FarnebackOpticalFlow::getPyrScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 481 · prototype

```
CV_WRAP double cv::FarnebackOpticalFlow::getPyrScale() const
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717855"></a>

## cv::FarnebackOpticalFlow::setPyrScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 482 · prototype

```
CV_WRAP void cv::FarnebackOpticalFlow::setPyrScale(double pyrScale)
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717856"></a>

## cv::FarnebackOpticalFlow::getFastPyramids

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 484 · prototype

```
CV_WRAP bool cv::FarnebackOpticalFlow::getFastPyramids() const
```

Явное объявление · строки 484–484

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717857"></a>

## cv::FarnebackOpticalFlow::setFastPyramids

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 485 · prototype

```
CV_WRAP void cv::FarnebackOpticalFlow::setFastPyramids(bool fastPyramids)
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717858"></a>

## cv::FarnebackOpticalFlow::getWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 487 · prototype

```
CV_WRAP int cv::FarnebackOpticalFlow::getWinSize() const
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717859"></a>

## cv::FarnebackOpticalFlow::setWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 488 · prototype

```
CV_WRAP void cv::FarnebackOpticalFlow::setWinSize(int winSize)
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717860"></a>

## cv::FarnebackOpticalFlow::getNumIters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 490 · prototype

```
CV_WRAP int cv::FarnebackOpticalFlow::getNumIters() const
```

Явное объявление · строки 490–490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717861"></a>

## cv::FarnebackOpticalFlow::setNumIters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 491 · prototype

```
CV_WRAP void cv::FarnebackOpticalFlow::setNumIters(int numIters)
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717862"></a>

## cv::FarnebackOpticalFlow::getPolyN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 493 · prototype

```
CV_WRAP int cv::FarnebackOpticalFlow::getPolyN() const
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717863"></a>

## cv::FarnebackOpticalFlow::setPolyN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 494 · prototype

```
CV_WRAP void cv::FarnebackOpticalFlow::setPolyN(int polyN)
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717864"></a>

## cv::FarnebackOpticalFlow::getPolySigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 496 · prototype

```
CV_WRAP double cv::FarnebackOpticalFlow::getPolySigma() const
```

Явное объявление · строки 496–496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717865"></a>

## cv::FarnebackOpticalFlow::setPolySigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 497 · prototype

```
CV_WRAP void cv::FarnebackOpticalFlow::setPolySigma(double polySigma)
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717866"></a>

## cv::FarnebackOpticalFlow::getFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 499 · prototype

```
CV_WRAP int cv::FarnebackOpticalFlow::getFlags() const
```

Явное объявление · строки 499–499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717867"></a>

## cv::FarnebackOpticalFlow::setFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 500 · prototype

```
CV_WRAP void cv::FarnebackOpticalFlow::setFlags(int flags)
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717868"></a>

## cv::FarnebackOpticalFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 502 · prototype

```
CV_WRAP Ptr<FarnebackOpticalFlow> cv::FarnebackOpticalFlow::create(int numLevels=5,double pyrScale=0.5,bool fastPyramids=false,int winSize=13,int numIters=10,int polyN=5,double polySigma=1.1,int flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717869"></a>

## cv::VariationalRefinement::calcUV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 528 · prototype

```
CV_WRAP void cv::VariationalRefinement::calcUV(InputArray I0,InputArray I1,InputOutputArray flow_u,InputOutputArray flow_v)
```

Явное объявление · строки 528–528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717870"></a>

## cv::VariationalRefinement::getFixedPointIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 532 · prototype

```
CV_WRAP int cv::VariationalRefinement::getFixedPointIterations() const
```

Явное объявление · строки 532–532

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717871"></a>

## cv::VariationalRefinement::setFixedPointIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 534 · prototype

```
CV_WRAP void cv::VariationalRefinement::setFixedPointIterations(int val)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717872"></a>

## cv::VariationalRefinement::getSorIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 539 · prototype

```
CV_WRAP int cv::VariationalRefinement::getSorIterations() const
```

Явное объявление · строки 539–539

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717873"></a>

## cv::VariationalRefinement::setSorIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 541 · prototype

```
CV_WRAP void cv::VariationalRefinement::setSorIterations(int val)
```

Явное объявление · строки 541–541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717874"></a>

## cv::VariationalRefinement::getOmega

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 545 · prototype

```
CV_WRAP float cv::VariationalRefinement::getOmega() const
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717875"></a>

## cv::VariationalRefinement::setOmega

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 547 · prototype

```
CV_WRAP void cv::VariationalRefinement::setOmega(float val)
```

Явное объявление · строки 547–547

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717876"></a>

## cv::VariationalRefinement::getAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 551 · prototype

```
CV_WRAP float cv::VariationalRefinement::getAlpha() const
```

Явное объявление · строки 551–551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717877"></a>

## cv::VariationalRefinement::setAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 553 · prototype

```
CV_WRAP void cv::VariationalRefinement::setAlpha(float val)
```

Явное объявление · строки 553–553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717878"></a>

## cv::VariationalRefinement::getDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 557 · prototype

```
CV_WRAP float cv::VariationalRefinement::getDelta() const
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717879"></a>

## cv::VariationalRefinement::setDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 559 · prototype

```
CV_WRAP void cv::VariationalRefinement::setDelta(float val)
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717880"></a>

## cv::VariationalRefinement::getGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 563 · prototype

```
CV_WRAP float cv::VariationalRefinement::getGamma() const
```

Явное объявление · строки 563–563

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717881"></a>

## cv::VariationalRefinement::setGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 565 · prototype

```
CV_WRAP void cv::VariationalRefinement::setGamma(float val)
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717882"></a>

## cv::VariationalRefinement::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 569 · prototype

```
CV_WRAP Ptr<VariationalRefinement> cv::VariationalRefinement::create()
```

Комментарий исходника

```
@brief Creates an instance of VariationalRefinement
```

<a id="sym-717883"></a>

## cv::DISOpticalFlow::getFinestScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 597 · prototype

```
CV_WRAP int cv::DISOpticalFlow::getFinestScale() const
```

Явное объявление · строки 597–597

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717884"></a>

## cv::DISOpticalFlow::setFinestScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 599 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setFinestScale(int val)
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717885"></a>

## cv::DISOpticalFlow::getPatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 604 · prototype

```
CV_WRAP int cv::DISOpticalFlow::getPatchSize() const
```

Явное объявление · строки 604–604

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717886"></a>

## cv::DISOpticalFlow::setPatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 606 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setPatchSize(int val)
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717887"></a>

## cv::DISOpticalFlow::getPatchStride

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 611 · prototype

```
CV_WRAP int cv::DISOpticalFlow::getPatchStride() const
```

Явное объявление · строки 611–611

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717888"></a>

## cv::DISOpticalFlow::setPatchStride

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 613 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setPatchStride(int val)
```

Явное объявление · строки 613–613

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717889"></a>

## cv::DISOpticalFlow::getGradientDescentIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 618 · prototype

```
CV_WRAP int cv::DISOpticalFlow::getGradientDescentIterations() const
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717890"></a>

## cv::DISOpticalFlow::setGradientDescentIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 620 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setGradientDescentIterations(int val)
```

Явное объявление · строки 620–620

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717891"></a>

## cv::DISOpticalFlow::getVariationalRefinementIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 626 · prototype

```
CV_WRAP int cv::DISOpticalFlow::getVariationalRefinementIterations() const
```

Явное объявление · строки 626–626

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717892"></a>

## cv::DISOpticalFlow::setVariationalRefinementIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 628 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setVariationalRefinementIterations(int val)
```

Явное объявление · строки 628–628

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717893"></a>

## cv::DISOpticalFlow::getVariationalRefinementAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 632 · prototype

```
CV_WRAP float cv::DISOpticalFlow::getVariationalRefinementAlpha() const
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717894"></a>

## cv::DISOpticalFlow::setVariationalRefinementAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 634 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setVariationalRefinementAlpha(float val)
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717895"></a>

## cv::DISOpticalFlow::getVariationalRefinementDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 638 · prototype

```
CV_WRAP float cv::DISOpticalFlow::getVariationalRefinementDelta() const
```

Явное объявление · строки 638–638

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717896"></a>

## cv::DISOpticalFlow::setVariationalRefinementDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 640 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setVariationalRefinementDelta(float val)
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717897"></a>

## cv::DISOpticalFlow::getVariationalRefinementGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 644 · prototype

```
CV_WRAP float cv::DISOpticalFlow::getVariationalRefinementGamma() const
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717898"></a>

## cv::DISOpticalFlow::setVariationalRefinementGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 646 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setVariationalRefinementGamma(float val)
```

Явное объявление · строки 646–646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717899"></a>

## cv::DISOpticalFlow::getUseMeanNormalization

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 654 · prototype

```
CV_WRAP bool cv::DISOpticalFlow::getUseMeanNormalization() const
```

Явное объявление · строки 654–654

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717900"></a>

## cv::DISOpticalFlow::setUseMeanNormalization

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 656 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setUseMeanNormalization(bool val)
```

Явное объявление · строки 656–656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717901"></a>

## cv::DISOpticalFlow::getUseSpatialPropagation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 663 · prototype

```
CV_WRAP bool cv::DISOpticalFlow::getUseSpatialPropagation() const
```

Явное объявление · строки 663–663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717902"></a>

## cv::DISOpticalFlow::setUseSpatialPropagation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 665 · prototype

```
CV_WRAP void cv::DISOpticalFlow::setUseSpatialPropagation(bool val)
```

Явное объявление · строки 665–665

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717903"></a>

## cv::DISOpticalFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 671 · prototype

```
CV_WRAP Ptr<DISOpticalFlow> cv::DISOpticalFlow::create(int preset=DISOpticalFlow::PRESET_FAST)
```

Комментарий исходника

```
@brief Creates an instance of DISOpticalFlow

@param preset one of PRESET_ULTRAFAST, PRESET_FAST and PRESET_MEDIUM
```

<a id="sym-717904"></a>

## cv::SparsePyrLKOpticalFlow::getWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 685 · prototype

```
CV_WRAP Size cv::SparsePyrLKOpticalFlow::getWinSize() const
```

Явное объявление · строки 685–685

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717905"></a>

## cv::SparsePyrLKOpticalFlow::setWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 686 · prototype

```
CV_WRAP void cv::SparsePyrLKOpticalFlow::setWinSize(Size winSize)
```

Явное объявление · строки 686–686

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717906"></a>

## cv::SparsePyrLKOpticalFlow::getMaxLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 688 · prototype

```
CV_WRAP int cv::SparsePyrLKOpticalFlow::getMaxLevel() const
```

Явное объявление · строки 688–688

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717907"></a>

## cv::SparsePyrLKOpticalFlow::setMaxLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 689 · prototype

```
CV_WRAP void cv::SparsePyrLKOpticalFlow::setMaxLevel(int maxLevel)
```

Явное объявление · строки 689–689

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717908"></a>

## cv::SparsePyrLKOpticalFlow::getTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 691 · prototype

```
CV_WRAP TermCriteria cv::SparsePyrLKOpticalFlow::getTermCriteria() const
```

Явное объявление · строки 691–691

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717909"></a>

## cv::SparsePyrLKOpticalFlow::setTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 692 · prototype

```
CV_WRAP void cv::SparsePyrLKOpticalFlow::setTermCriteria(TermCriteria & crit)
```

Явное объявление · строки 692–692

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717910"></a>

## cv::SparsePyrLKOpticalFlow::getFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 694 · prototype

```
CV_WRAP int cv::SparsePyrLKOpticalFlow::getFlags() const
```

Явное объявление · строки 694–694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717911"></a>

## cv::SparsePyrLKOpticalFlow::setFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 695 · prototype

```
CV_WRAP void cv::SparsePyrLKOpticalFlow::setFlags(int flags)
```

Явное объявление · строки 695–695

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717912"></a>

## cv::SparsePyrLKOpticalFlow::getMinEigThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 697 · prototype

```
CV_WRAP double cv::SparsePyrLKOpticalFlow::getMinEigThreshold() const
```

Явное объявление · строки 697–697

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717913"></a>

## cv::SparsePyrLKOpticalFlow::setMinEigThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 698 · prototype

```
CV_WRAP void cv::SparsePyrLKOpticalFlow::setMinEigThreshold(double minEigThreshold)
```

Явное объявление · строки 698–698

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717914"></a>

## cv::SparsePyrLKOpticalFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 700 · prototype

```
CV_WRAP Ptr<SparsePyrLKOpticalFlow> cv::SparsePyrLKOpticalFlow::create(Size winSize=Size (21,21),int maxLevel=3,TermCriteria crit=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,30,0.01),int flags=0,double minEigThreshold=1e-4)
```

Реализация для этой записи пока не установлена.

<a id="sym-717915"></a>

## cv::Tracker::Tracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 716 · prototype

```
cv::Tracker::Tracker()
```

Вхождение вызова · строки 716–716

```
716 В теле другой функции вызывается Tracker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717916"></a>

## cv::Tracker::~Tracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 718 · prototype

```
cv::Tracker::~Tracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-717917"></a>

## cv::Tracker::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 725 · prototype

```
CV_WRAP void cv::Tracker::init(InputArray image,const Rect & boundingBox)
```

Явное объявление · строки 725–725

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717918"></a>

## cv::Tracker::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 737 · prototype

```
CV_WRAP bool cv::Tracker::update(InputArray image,CV_OUT Rect & boundingBox)
```

Явное объявление · строки 737–737

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717919"></a>

## cv::TrackerMIL::TrackerMIL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 753 · prototype

```
cv::TrackerMIL::TrackerMIL()
```

Вхождение вызова · строки 753–753

```
753 В теле другой функции вызывается TrackerMIL(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717920"></a>

## cv::TrackerMIL::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 759 · prototype

```
CV_WRAP cv::TrackerMIL::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-717921"></a>

## cv::TrackerMIL::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 774 · prototype

```
CV_WRAP Ptr<TrackerMIL> cv::TrackerMIL::create(const TrackerMIL::Params & parameters=TrackerMIL::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-717922"></a>

## cv::TrackerGOTURN::TrackerGOTURN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 800 · prototype

```
cv::TrackerGOTURN::TrackerGOTURN()
```

Вхождение вызова · строки 800–800

```
800 В теле другой функции вызывается TrackerGOTURN(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717923"></a>

## cv::TrackerGOTURN::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 806 · prototype

```
CV_WRAP cv::TrackerGOTURN::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-717924"></a>

## cv::TrackerGOTURN::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 815 · prototype

```
CV_WRAP Ptr<TrackerGOTURN> cv::TrackerGOTURN::create(const TrackerGOTURN::Params & parameters=TrackerGOTURN::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-717925"></a>

## cv::TrackerDaSiamRPN::TrackerDaSiamRPN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 824 · prototype

```
cv::TrackerDaSiamRPN::TrackerDaSiamRPN()
```

Вхождение вызова · строки 824–824

```
824 В теле другой функции вызывается TrackerDaSiamRPN(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-717926"></a>

## cv::TrackerDaSiamRPN::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 830 · prototype

```
CV_WRAP cv::TrackerDaSiamRPN::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-717927"></a>

## cv::TrackerDaSiamRPN::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 842 · prototype

```
CV_WRAP Ptr<TrackerDaSiamRPN> cv::TrackerDaSiamRPN::create(const TrackerDaSiamRPN::Params & parameters=TrackerDaSiamRPN::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-717928"></a>

## cv::TrackerDaSiamRPN::getTrackingScore

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking.hpp, строка 846 · prototype

```
CV_WRAP float cv::TrackerDaSiamRPN::getTrackingScore()
```

Явное объявление · строки 846–846

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-717929"></a>

## cvCalcOpticalFlowPyrLK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 73 · prototype

```
void cvCalcOpticalFlowPyrLK(const CvArr * prev,const CvArr * curr,CvArr * prev_pyr,CvArr * curr_pyr,const CvPoint2D32f * prev_features,CvPoint2D32f * curr_features,int count,CvSize win_size,int level,char * status,float * track_error,CvTermCriteria criteria,int flags)
```

Комментарий исходника

```
It is Lucas & Kanade method, modified to use pyramids.
Also it does several iterations to get optical flow for
every point at every pyramid level.
Calculates optical flow between two images for certain set of points (i.e.
it is a "sparse" optical flow, which is opposite to the previous 3 methods)
```

<a id="sym-717930"></a>

## cvCalcAffineFlowPyrLK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 88 · prototype

```
void cvCalcAffineFlowPyrLK(const CvArr * prev,const CvArr * curr,CvArr * prev_pyr,CvArr * curr_pyr,const CvPoint2D32f * prev_features,CvPoint2D32f * curr_features,float * matrices,int count,CvSize win_size,int level,char * status,float * track_error,CvTermCriteria criteria,int flags)
```

Комментарий исходника

```
Modification of a previous sparse optical flow algorithm to calculate
affine flow
```

<a id="sym-717931"></a>

## cvEstimateRigidTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 98 · prototype

```
int cvEstimateRigidTransform(const CvArr * A,const CvArr * B,CvMat * M,int full_affine)
```

Комментарий исходника

```
Estimate rigid transformation between 2 images or 2 point sets
```

<a id="sym-717932"></a>

## cvCalcOpticalFlowFarneback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 102 · prototype

```
void cvCalcOpticalFlowFarneback(const CvArr * prev,const CvArr * next,CvArr * flow,double pyr_scale,int levels,int winsize,int iterations,int poly_n,double poly_sigma,int flags)
```

Комментарий исходника

```
Estimate optical flow for each pixel using the two-frame G. Farneback algorithm
```

<a id="sym-717933"></a>

## cvUpdateMotionHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 120 · prototype

```
void cvUpdateMotionHistory(const CvArr * silhouette,CvArr * mhi,double timestamp,double duration)
```

Комментарий исходника

```
Updates motion history image given motion silhouette
```

<a id="sym-717934"></a>

## cvCalcGlobalOrientation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 132 · prototype

```
double cvCalcGlobalOrientation(const CvArr * orientation,const CvArr * mask,const CvArr * mhi,double timestamp,double duration)
```

Комментарий исходника

```
Calculates average motion direction within a selected motion region
(region can be selected by setting ROIs and/or by composing a valid gradient mask
with the region mask)
```

<a id="sym-717935"></a>

## cvSegmentMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 138 · prototype

```
CvSeq * cvSegmentMotion(const CvArr * mhi,CvArr * seg_mask,CvMemStorage * storage,double timestamp,double seg_thresh)
```

Комментарий исходника

```
Splits a motion history image into a few parts corresponding to separate independent motions
(e.g. left hand, right hand)
```

<a id="sym-717936"></a>

## cvCamShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 148 · prototype

```
int cvCamShift(const CvArr * prob_image,CvRect window,CvTermCriteria criteria,CvConnectedComp * comp,CvBox2D * box CV_DEFAULT (NULL))
```

Комментарий исходника

```
Implements CAMSHIFT algorithm - determines object position, size and orientation
from the object histogram back project (extension of meanshift)
```

<a id="sym-717937"></a>

## cvMeanShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 154 · prototype

```
int cvMeanShift(const CvArr * prob_image,CvRect window,CvTermCriteria criteria,CvConnectedComp * comp)
```

Комментарий исходника

```
Implements MeanShift algorithm - determines object position
from the object histogram back project
```

<a id="sym-717938"></a>

## cvReleaseKalman

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 212 · prototype

```
void cvReleaseKalman(CvKalman ** kalman)
```

Комментарий исходника

```
Releases Kalman filter state
```

<a id="sym-717939"></a>

## cvKalmanPredict

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 215 · prototype

```
const CvMat * cvKalmanPredict(CvKalman * kalman,const CvMat * control CV_DEFAULT (NULL))
```

Комментарий исходника

```
Updates Kalman filter by time (predicts future state of the system)
```

<a id="sym-717940"></a>

## cvKalmanCorrect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/video/tracking_c.h, строка 220 · prototype

```
const CvMat * cvKalmanCorrect(CvKalman * kalman,const CvMat * measurement)
```

Комментарий исходника

```
Updates Kalman filter by measurement
(corrects state of the system and internal matrices)
```

<a id="sym-717941"></a>

## cv::VideoCapture::VideoCapture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 690 · prototype

```
CV_WRAP cv::VideoCapture::VideoCapture()
```

Комментарий исходника

```
@brief Default constructor
@note In @ref videoio_c "C API", when you finished working with video, release CvCapture structure with
cvReleaseCapture(), or use Ptr\<CvCapture\> that calls cvReleaseCapture() automatically in the
destructor.
```

<a id="sym-717942"></a>

## cv::VideoCapture::VideoCapture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 707 · prototype

```
CV_WRAP cv::VideoCapture::VideoCapture(const String & filename,int apiPreference=CAP_ANY)
```

Комментарий исходника

```
@overload
@brief  Opens a video file or a capturing device or an IP video stream for video capturing with API Preference

@param filename it can be:
- name of video file (eg. `video.avi`)
- or image sequence (eg. `img_%02d.jpg`, which will read samples like `img_00.jpg, img_01.jpg, img_02.jpg, ...`)
- or URL of video stream (eg. `protocol://host:port/script_name?script_params|auth`)
- or GStreamer pipeline string in gst-launch tool format in case if GStreamer is used as backend
Note that each video stream or IP camera feed has its own URL scheme. Please refer to the
documentation of source stream to know the right URL.
@param apiPreference preferred Capture API backends to use. Can be used to enforce a specific reader
implementation if multiple are available: e.g. cv::CAP_FFMPEG or cv::CAP_IMAGES or cv::CAP_DSHOW.

@sa cv::VideoCaptureAPIs
```

<a id="sym-717943"></a>

## cv::VideoCapture::VideoCapture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 715 · prototype

```
CV_WRAP cv::VideoCapture::VideoCapture(const String & filename,int apiPreference,const std::vector<int> & params)
```

Комментарий исходника

```
@overload
@brief Opens a video file or a capturing device or an IP video stream for video capturing with API Preference and parameters

The `params` parameter allows to specify extra parameters encoded as pairs `(paramId_1, paramValue_1, paramId_2, paramValue_2, ...)`.
See cv::VideoCaptureProperties
```

<a id="sym-717944"></a>

## cv::VideoCapture::VideoCapture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 727 · prototype

```
CV_WRAP cv::VideoCapture::VideoCapture(int index,int apiPreference=CAP_ANY)
```

Комментарий исходника

```
@overload
@brief  Opens a camera for video capturing

@param index id of the video capturing device to open. To open default camera using default backend just pass 0.
(to backward compatibility usage of camera_id + domain_offset (CAP_*) is valid when apiPreference is CAP_ANY)
@param apiPreference preferred Capture API backends to use. Can be used to enforce a specific reader
implementation if multiple are available: e.g. cv::CAP_DSHOW or cv::CAP_MSMF or cv::CAP_V4L.

@sa cv::VideoCaptureAPIs
```

<a id="sym-717945"></a>

## cv::VideoCapture::VideoCapture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 735 · prototype

```
CV_WRAP cv::VideoCapture::VideoCapture(int index,int apiPreference,const std::vector<int> & params)
```

Комментарий исходника

```
@overload
@brief Opens a camera for video capturing with API Preference and parameters

The `params` parameter allows to specify extra parameters encoded as pairs `(paramId_1, paramValue_1, paramId_2, paramValue_2, ...)`.
See cv::VideoCaptureProperties
```

<a id="sym-717946"></a>

## cv::VideoCapture::~VideoCapture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 741 · prototype

```
cv::VideoCapture::~VideoCapture()
```

Комментарий исходника

```
@brief Default destructor

The method first calls VideoCapture::release to close the already opened file or camera.
```

<a id="sym-717947"></a>

## cv::VideoCapture::open

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 752 · prototype

```
CV_WRAP bool cv::VideoCapture::open(const String & filename,int apiPreference=CAP_ANY)
```

Комментарий исходника

```
@brief  Opens a video file or a capturing device or an IP video stream for video capturing.

@overload

Parameters are same as the constructor VideoCapture(const String& filename, int apiPreference = CAP_ANY)
@return `true` if the file has been successfully opened

The method first calls VideoCapture::release to close the already opened file or camera.
```

<a id="sym-717948"></a>

## cv::VideoCapture::open

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 765 · prototype

```
CV_WRAP bool cv::VideoCapture::open(const String & filename,int apiPreference,const std::vector<int> & params)
```

Комментарий исходника

```
@brief  Opens a camera for video capturing

@overload

The `params` parameter allows to specify extra parameters encoded as pairs `(paramId_1, paramValue_1, paramId_2, paramValue_2, ...)`.
See cv::VideoCaptureProperties

@return `true` if the file has been successfully opened

The method first calls VideoCapture::release to close the already opened file or camera.
```

<a id="sym-717949"></a>

## cv::VideoCapture::open

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 776 · prototype

```
CV_WRAP bool cv::VideoCapture::open(int index,int apiPreference=CAP_ANY)
```

Комментарий исходника

```
@brief  Opens a camera for video capturing

@overload

Parameters are same as the constructor VideoCapture(int index, int apiPreference = CAP_ANY)
@return `true` if the camera has been successfully opened.

The method first calls VideoCapture::release to close the already opened file or camera.
```

<a id="sym-717950"></a>

## cv::VideoCapture::open

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 789 · prototype

```
CV_WRAP bool cv::VideoCapture::open(int index,int apiPreference,const std::vector<int> & params)
```

Комментарий исходника

```
@brief Returns true if video capturing has been initialized already.

@overload

The `params` parameter allows to specify extra parameters encoded as pairs `(paramId_1, paramValue_1, paramId_2, paramValue_2, ...)`.
See cv::VideoCaptureProperties

@return `true` if the camera has been successfully opened.

The method first calls VideoCapture::release to close the already opened file or camera.
```

<a id="sym-717951"></a>

## cv::VideoCapture::isOpened

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 796 · prototype

```
CV_WRAP bool cv::VideoCapture::isOpened() const
```

Комментарий исходника

```
@brief Returns true if video capturing has been initialized already.

If the previous call to VideoCapture constructor or VideoCapture::open() succeeded, the method returns
true.
```

<a id="sym-717952"></a>

## cv::VideoCapture::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 805 · prototype

```
CV_WRAP void cv::VideoCapture::release()
```

Комментарий исходника

```
@brief Closes video file or capturing device.

The method is automatically called by subsequent VideoCapture::open and by VideoCapture
destructor.

The C function also deallocates memory and clears \*capture pointer.
```

<a id="sym-717953"></a>

## cv::VideoCapture::grab

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 826 · prototype

```
CV_WRAP bool cv::VideoCapture::grab()
```

Комментарий исходника

```
@brief Grabs the next frame from video file or capturing device.

@return `true` (non-zero) in the case of success.

The method/function grabs the next frame from video file or camera and returns true (non-zero) in
the case of success.

The primary use of the function is in multi-camera environments, especially when the cameras do not
have hardware synchronization. That is, you call VideoCapture::grab() for each camera and after that
call the slower method VideoCapture::retrieve() to decode and get frame from each camera. This way
the overhead on demosaicing or motion jpeg decompression etc. is eliminated and the retrieved frames
from different cameras will be closer in time.

Also, when a connected camera is multi-head (for example, a stereo camera or a Kinect device), the
correct way of retrieving data from it is to call VideoCapture::grab() first and then call
VideoCapture::retrieve() one or more times with different values of the channel parameter.

@ref tutorial_kinect_openni
```

<a id="sym-717954"></a>

## cv::VideoCapture::retrieve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 844 · prototype

```
CV_WRAP bool cv::VideoCapture::retrieve(OutputArray image,int flag=0)
```

Комментарий исходника

```
@brief Decodes and returns the grabbed video frame.

@param [out] image the video frame is returned here. If no frames has been grabbed the image will be empty.
@param flag it could be a frame index or a driver specific flag
@return `false` if no frames has been grabbed

The method decodes and returns the just grabbed frame. If no frames has been grabbed
(camera has been disconnected, or there are no more frames in video file), the method returns false
and the function returns an empty image (with %cv::Mat, test it with Mat::empty()).

@sa read()

@note In @ref videoio_c "C API", functions cvRetrieveFrame() and cv.RetrieveFrame() return image stored inside the video
capturing structure. It is not allowed to modify or release the image! You can copy the frame using
cvCloneImage and then do whatever you want with the copy.
```

<a id="sym-717955"></a>

## cv::VideoCapture::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 849 · prototype

```
VideoCapture & cv::VideoCapture::operator >>(CV_OUT Mat & image)
```

Комментарий исходника

```
@brief Stream operator to read the next video frame.
@sa read()
```

<a id="sym-717956"></a>

## cv::VideoCapture::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 854 · prototype

```
VideoCapture & cv::VideoCapture::operator >>(CV_OUT UMat & image)
```

Комментарий исходника

```
@overload
@sa read()
```

<a id="sym-717957"></a>

## cv::VideoCapture::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 870 · prototype

```
CV_WRAP bool cv::VideoCapture::read(OutputArray image)
```

Комментарий исходника

```
@brief Grabs, decodes and returns the next video frame.

@param [out] image the video frame is returned here. If no frames has been grabbed the image will be empty.
@return `false` if no frames has been grabbed

The method/function combines VideoCapture::grab() and VideoCapture::retrieve() in one call. This is the
most convenient method for reading video files or capturing data from decode and returns the just
grabbed frame. If no frames has been grabbed (camera has been disconnected, or there are no more
frames in video file), the method returns false and the function returns empty image (with %cv::Mat, test it with Mat::empty()).

@note In @ref videoio_c "C API", functions cvRetrieveFrame() and cv.RetrieveFrame() return image stored inside the video
capturing structure. It is not allowed to modify or release the image! You can copy the frame using
cvCloneImage and then do whatever you want with the copy.
```

<a id="sym-717958"></a>

## cv::VideoCapture::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 881 · prototype

```
CV_WRAP bool cv::VideoCapture::set(int propId,double value)
```

Комментарий исходника

```
@brief Sets a property in the VideoCapture.

@param propId Property identifier from cv::VideoCaptureProperties (eg. cv::CAP_PROP_POS_MSEC, cv::CAP_PROP_POS_FRAMES, ...)
or one from @ref videoio_flags_others
@param value Value of the property.
@return `true` if the property is supported by backend used by the VideoCapture instance.
@note Even if it returns `true` this doesn't ensure that the property
value has been accepted by the capture device. See note in VideoCapture::get()
```

<a id="sym-717959"></a>

## cv::VideoCapture::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 900 · prototype

```
CV_WRAP double cv::VideoCapture::get(int propId) const
```

Комментарий исходника

```
@brief Returns the specified VideoCapture property

@param propId Property identifier from cv::VideoCaptureProperties (eg. cv::CAP_PROP_POS_MSEC, cv::CAP_PROP_POS_FRAMES, ...)
or one from @ref videoio_flags_others
@return Value for the specified property. Value 0 is returned when querying a property that is
not supported by the backend used by the VideoCapture instance.

@note Reading / writing properties involves many layers. Some unexpected result might happens
along this chain.
@code{.txt}
VideoCapture -> API Backend -> Operating System -> Device Driver -> Device Hardware
@endcode
The returned value might be different from what really used by the device or it could be encoded
using device dependent rules (eg. steps or percentage). Effective behaviour depends from device
driver and API Backend
```

<a id="sym-717960"></a>

## cv::VideoCapture::getBackendName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 906 · prototype

```
CV_WRAP String cv::VideoCapture::getBackendName() const
```

Комментарий исходника

```
@brief Returns used backend API name

@note Stream should be opened.
```

<a id="sym-717961"></a>

## cv::VideoCapture::setExceptionMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 912 · function

```
CV_WRAP void cv::VideoCapture::setExceptionMode(bool enable)
```

Выполняет присваивание throwOnFail из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 912–912

```
912 Записывает в throwOnFail значение enable
```

<a id="sym-717962"></a>

## cv::VideoCapture::getExceptionMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 915 · function

```
CV_WRAP bool cv::VideoCapture::getExceptionMode()
```

AST · строки 915–915

```
915 Возвращает throwOnFail
```

<a id="sym-717963"></a>

## cv::VideoCapture::waitAny

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 933 · prototype

```
bool cv::VideoCapture::waitAny(const std::vector<VideoCapture> & streams,CV_OUT std::vector<int> & readyIndex,int64 timeoutNs=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-717964"></a>

## cv::VideoWriter::VideoWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 970 · prototype

```
CV_WRAP cv::VideoWriter::VideoWriter()
```

Комментарий исходника

```
@brief Default constructors

The constructors/functions initialize video writers.
-   On Linux FFMPEG is used to write videos;
-   On Windows FFMPEG or MSWF or DSHOW is used;
-   On MacOSX AVFoundation is used.
```

<a id="sym-717965"></a>

## cv::VideoWriter::VideoWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 993 · prototype

```
CV_WRAP cv::VideoWriter::VideoWriter(const String & filename,int fourcc,double fps,Size frameSize,bool isColor=true)
```

Комментарий исходника

```
@overload
@param filename Name of the output video file.
@param fourcc 4-character code of codec used to compress the frames. For example,
VideoWriter::fourcc('P','I','M','1') is a MPEG-1 codec, VideoWriter::fourcc('M','J','P','G') is a
motion-jpeg codec etc. List of codes can be obtained at [Video Codecs by
FOURCC](http://www.fourcc.org/codecs.php) page. FFMPEG backend with MP4 container natively uses
other values as fourcc code: see [ObjectType](http://mp4ra.org/#/codecs),
so you may receive a warning message from OpenCV about fourcc code conversion.
@param fps Framerate of the created video stream.
@param frameSize Size of the video frames.
@param isColor If it is not zero, the encoder will expect and encode color frames, otherwise it
will work with grayscale frames.

@b Tips:
- With some backends `fourcc=-1` pops up the codec selection dialog from the system.
- To save image sequence use a proper filename (eg. `img_%02d.jpg`) and `fourcc=0`
OR `fps=0`. Use uncompressed image format (eg. `img_%02d.BMP`) to save raw frames.
- Most codecs are lossy. If you want lossless video file you need to use a lossless codecs
(eg. FFMPEG FFV1, Huffman HFYU, Lagarith LAGS, etc...)
- If FFMPEG is enabled, using `codec=0; fps=0;` you can create an uncompressed (raw) video file.
```

<a id="sym-717966"></a>

## cv::VideoWriter::VideoWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1000 · prototype

```
CV_WRAP cv::VideoWriter::VideoWriter(const String & filename,int apiPreference,int fourcc,double fps,Size frameSize,bool isColor=true)
```

Комментарий исходника

```
@overload
The `apiPreference` parameter allows to specify API backends to use. Can be used to enforce a specific reader implementation
if multiple are available: e.g. cv::CAP_FFMPEG or cv::CAP_GSTREAMER.
```

<a id="sym-717967"></a>

## cv::VideoWriter::VideoWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1007 · prototype

```
CV_WRAP cv::VideoWriter::VideoWriter(const String & filename,int fourcc,double fps,const Size & frameSize,const std::vector<int> & params)
```

Комментарий исходника

```
@overload
The `params` parameter allows to specify extra encoder parameters encoded as pairs (paramId_1, paramValue_1, paramId_2, paramValue_2, ... .)
see cv::VideoWriterProperties
```

<a id="sym-717968"></a>

## cv::VideoWriter::VideoWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1012 · prototype

```
CV_WRAP cv::VideoWriter::VideoWriter(const String & filename,int apiPreference,int fourcc,double fps,const Size & frameSize,const std::vector<int> & params)
```

Комментарий исходника

```
@overload
```

<a id="sym-717969"></a>

## cv::VideoWriter::~VideoWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1019 · prototype

```
cv::VideoWriter::~VideoWriter()
```

Комментарий исходника

```
@brief Default destructor

The method first calls VideoWriter::release to close the already opened file.
```

<a id="sym-717970"></a>

## cv::VideoWriter::open

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1029 · prototype

```
CV_WRAP bool cv::VideoWriter::open(const String & filename,int fourcc,double fps,Size frameSize,bool isColor=true)
```

Комментарий исходника

```
@brief Initializes or reinitializes video writer.

The method opens video writer. Parameters are the same as in the constructor
VideoWriter::VideoWriter.
@return `true` if video writer has been successfully initialized

The method first calls VideoWriter::release to close the already opened file.
```

<a id="sym-717971"></a>

## cv::VideoWriter::open

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1034 · prototype

```
CV_WRAP bool cv::VideoWriter::open(const String & filename,int apiPreference,int fourcc,double fps,Size frameSize,bool isColor=true)
```

Комментарий исходника

```
@overload
```

<a id="sym-717972"></a>

## cv::VideoWriter::open

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1039 · prototype

```
CV_WRAP bool cv::VideoWriter::open(const String & filename,int fourcc,double fps,const Size & frameSize,const std::vector<int> & params)
```

Комментарий исходника

```
@overload
```

<a id="sym-717973"></a>

## cv::VideoWriter::open

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1044 · prototype

```
CV_WRAP bool cv::VideoWriter::open(const String & filename,int apiPreference,int fourcc,double fps,const Size & frameSize,const std::vector<int> & params)
```

Комментарий исходника

```
@overload
```

<a id="sym-717974"></a>

## cv::VideoWriter::isOpened

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1049 · prototype

```
CV_WRAP bool cv::VideoWriter::isOpened() const
```

Комментарий исходника

```
@brief Returns true if video writer has been successfully initialized.
```

<a id="sym-717975"></a>

## cv::VideoWriter::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1056 · prototype

```
CV_WRAP void cv::VideoWriter::release()
```

Комментарий исходника

```
@brief Closes the video writer.

The method is automatically called by subsequent VideoWriter::open and by the VideoWriter
destructor.
```

<a id="sym-717976"></a>

## cv::VideoWriter::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1061 · prototype

```
VideoWriter & cv::VideoWriter::operator <<(const Mat & image)
```

Комментарий исходника

```
@brief Stream operator to write the next video frame.
@sa write
```

<a id="sym-717977"></a>

## cv::VideoWriter::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1066 · prototype

```
VideoWriter & cv::VideoWriter::operator <<(const UMat & image)
```

Комментарий исходника

```
@overload
@sa write
```

<a id="sym-717978"></a>

## cv::VideoWriter::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1075 · prototype

```
CV_WRAP void cv::VideoWriter::write(InputArray image)
```

Комментарий исходника

```
@brief Writes the next video frame

@param image The written frame. In general, color images are expected in BGR format.

The function/method writes the specified image to video file. It must have the same size as has
been specified when opening the video writer.
```

<a id="sym-717979"></a>

## cv::VideoWriter::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1085 · prototype

```
CV_WRAP bool cv::VideoWriter::set(int propId,double value)
```

Комментарий исходника

```
@brief Sets a property in the VideoWriter.

@param propId Property identifier from cv::VideoWriterProperties (eg. cv::VIDEOWRITER_PROP_QUALITY)
or one of @ref videoio_flags_others

@param value Value of the property.
@return  `true` if the property is supported by the backend used by the VideoWriter instance.
```

<a id="sym-717980"></a>

## cv::VideoWriter::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1095 · prototype

```
CV_WRAP double cv::VideoWriter::get(int propId) const
```

Комментарий исходника

```
@brief Returns the specified VideoWriter property

@param propId Property identifier from cv::VideoWriterProperties (eg. cv::VIDEOWRITER_PROP_QUALITY)
or one of @ref videoio_flags_others

@return Value for the specified property. Value 0 is returned when querying a property that is
not supported by the backend used by the VideoWriter instance.
```

<a id="sym-717981"></a>

## cv::VideoWriter::fourcc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1104 · prototype

```
CV_WRAP int cv::VideoWriter::fourcc(char c1,char c2,char c3,char c4)
```

Комментарий исходника

```
@brief Concatenates 4 chars to a fourcc code

@return a fourcc code

This static method constructs the fourcc code of the codec to be used in the constructor
VideoWriter::VideoWriter or VideoWriter::open.
```

<a id="sym-717982"></a>

## cv::VideoWriter::getBackendName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1110 · prototype

```
CV_WRAP String cv::VideoWriter::getBackendName() const
```

Комментарий исходника

```
@brief Returns used backend API name

@note Stream should be opened.
```

<a id="sym-717983"></a>

## cv::VideoWriter::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1116 · prototype

```
Ptr<IVideoWriter> cv::VideoWriter::create(const String & filename,int fourcc,double fps,Size frameSize,bool isColor=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-717984"></a>

## cv::DefaultDeleter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1121 · prototype

```
CV_EXPORTS void cv::DefaultDeleter::operator ()(CvCapture * obj) const
```

Комментарий исходника

```
! @cond IGNORED
```

<a id="sym-717985"></a>

## cv::DefaultDeleter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio.hpp, строка 1122 · prototype

```
CV_EXPORTS void cv::DefaultDeleter::operator ()(CvVideoWriter * obj) const
```

Комментарий исходника

```
! @cond IGNORED
```

<a id="sym-717986"></a>

## CV_FOURCC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/legacy/constants_c.h, строка 424 · function

```
CV_INLINE int CV_FOURCC(char c1,char c2,char c3,char c4)
```

Возвращает результат CV_FOURCC_MACRO с аргументами c1, c2, c3, c4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает CV_FOURCC_MACRO(c1, c2, c3, c4)
```

<a id="sym-717987"></a>

## cv::videoio_registry::getBackendName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 27 · prototype

```
CV_EXPORTS_W cv::String cv::videoio_registry::getBackendName(VideoCaptureAPIs api)
```

Комментарий исходника

```
@brief Returns backend API name or "UnknownVideoAPI(xxx)"
@param api backend ID (#VideoCaptureAPIs)
```

<a id="sym-717988"></a>

## cv::videoio_registry::getBackends

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 30 · prototype

```
CV_EXPORTS_W std::vector<VideoCaptureAPIs> cv::videoio_registry::getBackends()
```

Комментарий исходника

```
@brief Returns list of all available backends
```

<a id="sym-717989"></a>

## cv::videoio_registry::getCameraBackends

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 33 · prototype

```
CV_EXPORTS_W std::vector<VideoCaptureAPIs> cv::videoio_registry::getCameraBackends()
```

Комментарий исходника

```
@brief Returns list of available backends which works via `cv::VideoCapture(int index)`
```

<a id="sym-717990"></a>

## cv::videoio_registry::getStreamBackends

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 36 · prototype

```
CV_EXPORTS_W std::vector<VideoCaptureAPIs> cv::videoio_registry::getStreamBackends()
```

Комментарий исходника

```
@brief Returns list of available backends which works via `cv::VideoCapture(filename)`
```

<a id="sym-717991"></a>

## cv::videoio_registry::getWriterBackends

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 39 · prototype

```
CV_EXPORTS_W std::vector<VideoCaptureAPIs> cv::videoio_registry::getWriterBackends()
```

Комментарий исходника

```
@brief Returns list of available backends which works via `cv::VideoWriter()`
```

<a id="sym-717992"></a>

## cv::videoio_registry::hasBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 42 · prototype

```
CV_EXPORTS_W bool cv::videoio_registry::hasBackend(VideoCaptureAPIs api)
```

Комментарий исходника

```
@brief Returns true if backend is available
```

<a id="sym-717993"></a>

## cv::videoio_registry::isBackendBuiltIn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 45 · prototype

```
CV_EXPORTS_W bool cv::videoio_registry::isBackendBuiltIn(VideoCaptureAPIs api)
```

Комментарий исходника

```
@brief Returns true if backend is built in (false if backend is used as plugin)
```

<a id="sym-717994"></a>

## cv::videoio_registry::getCameraBackendPluginVersion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 48 · prototype

```
CV_EXPORTS_W std::string cv::videoio_registry::getCameraBackendPluginVersion(VideoCaptureAPIs api,CV_OUT int & version_ABI,CV_OUT int & version_API)
```

Комментарий исходника

```
@brief Returns description and ABI/API version of videoio plugin's camera interface
```

<a id="sym-717995"></a>

## cv::videoio_registry::getStreamBackendPluginVersion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 55 · prototype

```
CV_EXPORTS_W std::string cv::videoio_registry::getStreamBackendPluginVersion(VideoCaptureAPIs api,CV_OUT int & version_ABI,CV_OUT int & version_API)
```

Комментарий исходника

```
@brief Returns description and ABI/API version of videoio plugin's stream capture interface
```

<a id="sym-717996"></a>

## cv::videoio_registry::getWriterBackendPluginVersion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/registry.hpp, строка 62 · prototype

```
CV_EXPORTS_W std::string cv::videoio_registry::getWriterBackendPluginVersion(VideoCaptureAPIs api,CV_OUT int & version_ABI,CV_OUT int & version_API)
```

Комментарий исходника

```
@brief Returns description and ABI/API version of videoio plugin's writer interface
```

<a id="sym-717997"></a>

## cvCreateFileCapture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 70 · prototype

```
CvCapture * cvCreateFileCapture(const char * filename)
```

Комментарий исходника

```
@brief start capturing frames from video file
```

<a id="sym-717998"></a>

## cvCreateFileCaptureWithPreference

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 74 · prototype

```
CvCapture * cvCreateFileCaptureWithPreference(const char * filename,int apiPreference)
```

Комментарий исходника

```
@brief start capturing frames from video file. allows specifying a preferred API to use
```

<a id="sym-717999"></a>

## cvCreateCameraCapture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 78 · prototype

```
CvCapture * cvCreateCameraCapture(int index)
```

Комментарий исходника

```
@brief start capturing frames from camera: index = camera_index + domain_offset (CV_CAP_*)
```

<a id="sym-718000"></a>

## cvGrabFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 84 · prototype

```
int cvGrabFrame(CvCapture * capture)
```

Комментарий исходника

```
@brief grab a frame, return 1 on success, 0 on fail.

this function is thought to be fast
```

