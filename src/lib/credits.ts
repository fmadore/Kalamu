// The projects named in Settings → About, whose code the app ships. Addresses, not text, so they
// stay out of the translation files; the names shown are in `creditNames`. The models a
// researcher downloads name their licences themselves, in the catalogue.

import type { EngineName } from './bindings/EngineName.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { ModelLicence } from './bindings/ModelLicence.js';

export const CREDIT_URLS: Record<string, string> = {
	ffmpeg: 'https://ffmpeg.org/',
	// LGPL: FFmpeg's corresponding source is attached to every release.
	source: 'https://github.com/fmadore/Kalamu/releases',
	opus: 'https://opus-codec.org/',
	whisper: 'https://github.com/ggml-org/whisper.cpp',
	transcribe: 'https://github.com/cjpais/transcribe.cpp',
	rten: 'https://github.com/robertknight/rten',
	tesseract: 'https://github.com/tesseract-ocr/tesseract',
	leptonica: 'https://github.com/DanBloomberg/leptonica',
	hayro: 'https://github.com/LaurenzV/hayro',
	llama: 'https://github.com/ggml-org/llama.cpp'
};

/** The author's page, linked from Settings → About. */
export const AUTHOR_URL = 'https://www.frederickmadore.com/';

/** The licences of what is downloaded without being a model of the catalogue. */
const OTHER_LICENCES: Partial<Record<EngineName, ModelLicence[]>> = {
	diarisation: [
		{ name: 'MIT', page: 'https://huggingface.co/pyannote/segmentation-3.0' },
		{
			name: 'CC BY 4.0',
			page: 'https://huggingface.co/Wespeaker/wespeaker-voxceleb-resnet34-LM'
		}
	],
	embedding: [{ name: 'Apache 2.0', page: 'https://huggingface.co/google/embeddinggemma-2' }]
};

/** What an offline model is published under, each with its publisher's page. */
export function licencesOf(engine: EngineName, model: ModelInfo | undefined): ModelLicence[] {
	return model?.licence ? [model.licence] : (OTHER_LICENCES[engine] ?? []);
}
