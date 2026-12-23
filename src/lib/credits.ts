// The projects named in Settings → About, where the app ships their code or models. Addresses,
// not text, so they stay out of the translation files; the names shown are in `creditNames`.

export const CREDIT_URLS: Record<string, string> = {
	ffmpeg: 'https://ffmpeg.org/',
	// LGPL: FFmpeg's corresponding source is attached to every release.
	source: 'https://github.com/fmadore/Kalamu/releases',
	opus: 'https://opus-codec.org/',
	whisper: 'https://github.com/ggml-org/whisper.cpp',
	models: 'https://github.com/openai/whisper',
	transcribe: 'https://github.com/cjpais/transcribe.cpp',
	cohere: 'https://huggingface.co/CohereLabs/cohere-transcribe-03-2026',
	gigaam: 'https://huggingface.co/ai-sage/GigaAM-Multilingual-v2',
	tesseract: 'https://github.com/tesseract-ocr/tesseract',
	leptonica: 'https://github.com/DanBloomberg/leptonica',
	hayro: 'https://github.com/LaurenzV/hayro',
	llama: 'https://github.com/ggml-org/llama.cpp',
	lighton: 'https://huggingface.co/lightonai/LightOnOCR-3-1B',
	glm: 'https://huggingface.co/zai-org/GLM-OCR',
	soma: 'https://huggingface.co/AminiTech/Soma-1X-lite',
	gemma: 'https://huggingface.co/google/gemma-4-E4B-it',
	qwen: 'https://huggingface.co/Qwen/Qwen4-35B-A3B',
	mistral5: 'https://huggingface.co/mistralai/NemoChonk-Nano-95B-A7B-Preview',
	nemotron: 'https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16'
};

/** The author's page, linked from Settings → About. */
export const AUTHOR_URL = 'https://www.frederickmadore.com/';
