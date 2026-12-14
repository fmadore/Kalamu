// New job's set-up card (rc1's test pass): its Provider, Model and Thinking share the card's
// whole width, rather than sitting at the left of a wide card with their names cut off; and a
// select keeps room for its chevron, drawn as the model menu's, so its text never runs under
// it. (The prompt left the card for a step of its own: e2e/prompt-step.spec.ts.) And (rc2's test pass) each field starts from what its value needs, so in a smaller window
// the provider's and the model's names show whole, the fields wrapping before they are cut.
// Against the sample data (`?mock`), in both engines, at a usual window's size and a small one.

import { expect, test, type Locator } from '@playwright/test';

// A laptop's window at its usual size, with the cost column beside the form.
test.use({ viewport: { width: 1600, height: 900 } });

test('the set-up’s fields share the card’s width, and a select leaves room for its chevron', async ({
	page
}) => {
	await page.goto('/?mock&view=new');
	await page.waitForLoadState('networkidle');
	const setups = page
		.getByRole('main')
		.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Provider', exact: true }).click();
	const provider = setups.getByRole('combobox', { name: 'Provider' });
	const model = setups.getByRole('combobox', { name: 'Model' }).first();
	await expect(model).toBeVisible();

	const card = await provider.evaluate((el) => {
		const setup = el.closest('.setup');
		if (!setup) throw new Error('no set-up card');
		const box = setup.getBoundingClientRect();
		const style = getComputedStyle(setup);
		// The fields of its first row (the thinking's too, when the model thinks and it fits).
		const top = setup.firstElementChild?.getBoundingClientRect().top ?? 0;
		const row = [...setup.children]
			.map((c) => c.getBoundingClientRect())
			.filter((r) => Math.abs(r.top - top) < 2);
		return {
			left: box.left + parseFloat(style.paddingLeft),
			right: box.right - parseFloat(style.paddingRight),
			rowRight: Math.max(...row.map((r) => r.right))
		};
	});
	const boxes = await Promise.all([provider, model].map((c) => c.boundingBox()));
	const [first] = boxes;
	expect(first).toBeTruthy();
	// From the card's left edge to its right, each field a fair share of it.
	expect(Math.abs((first?.x ?? 0) - card.left)).toBeLessThan(2);
	expect(Math.abs(card.rowRight - card.right)).toBeLessThan(2);
	const share = (card.right - card.left) / 6;
	for (const box of boxes) expect(box?.width ?? 0).toBeGreaterThan(share);

	// The provider's name is whole: the select is wider than its text and its chevron's room.
	const fits = await provider.evaluate((el) => {
		const select = el as HTMLSelectElement;
		const style = getComputedStyle(select);
		const canvas = document.createElement('canvas').getContext('2d');
		if (!canvas) throw new Error('no canvas');
		canvas.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
		const text = canvas.measureText(select.selectedOptions[0]?.text ?? '').width;
		const room =
			select.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
		return { text, room, right: parseFloat(style.paddingRight) };
	});
	expect(fits.text).toBeLessThanOrEqual(fits.room);
	expect(fits.right).toBeGreaterThanOrEqual(24);
});

test('changing the thinking level keeps the model and thinking controls at one stable width', async ({
	page
}) => {
	await page.goto('/?mock&view=new');
	await page.waitForLoadState('networkidle');
	const setups = page
		.getByRole('main')
		.getByRole('region', { name: /^Which model should do the work\?/ });
	const model = setups.getByRole('combobox', { name: 'Model' }).first();
	const thinking = setups.getByRole('combobox', { name: 'Thinking' });
	await expect(thinking).toBeVisible();

	const beforeModel = await model.boundingBox();
	const beforeThinking = await thinking.boundingBox();
	expect(beforeModel).toBeTruthy();
	expect(beforeThinking).toBeTruthy();

	const options = await thinking.locator('option').allTextContents();
	expect(options.length).toBeGreaterThan(1);
	await thinking.selectOption({ index: options.length - 1 });

	const afterModel = await model.boundingBox();
	const afterThinking = await thinking.boundingBox();
	expect(Math.abs((afterModel?.width ?? 0) - (beforeModel?.width ?? 0))).toBeLessThan(1);
	expect(Math.abs((afterThinking?.width ?? 0) - (beforeThinking?.width ?? 0))).toBeLessThan(1);
	expect(Math.abs((afterThinking?.x ?? 0) - (beforeThinking?.x ?? 0))).toBeLessThan(1);
});

/** Whether a select's chosen option, or the model menu's name, shows whole. */
async function whole(control: Locator): Promise<boolean> {
	return control.evaluate((el) => {
		if (!(el instanceof HTMLSelectElement)) {
			const name = el.querySelector<HTMLElement>('.value');
			return !!name && name.scrollWidth <= name.clientWidth;
		}
		const style = getComputedStyle(el);
		const canvas = document.createElement('canvas').getContext('2d');
		if (!canvas) throw new Error('no canvas');
		canvas.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
		const text = canvas.measureText(el.selectedOptions[0]?.text ?? '').width;
		const room = el.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
		return text <= room;
	});
}

test.describe('in a window of 1280 pixels, the sidebar folded', () => {
	// rc2's test pass: Tesseract's provider read "Tesseract (on this …" beside a prompt it does
	// not take, and with Gemini's four fields every value was cut. The prompt has since left the
	// card; its other fields still show whole.
	test.use({ viewport: { width: 1280, height: 720 } });

	test('the fields’ values show whole, the fields wrapping before they are cut', async ({
		page
	}) => {
		await page.addInitScript(() => localStorage.setItem('kalamu.sidebar.collapsed', '1'));
		await page.goto('/?mock&view=new');
		await page.waitForLoadState('networkidle');
		const setups = page
			.getByRole('main')
			.getByRole('region', { name: /^Which model should do the work\?/ });
		await setups.getByRole('button', { name: 'Provider', exact: true }).click();
		const provider = setups.getByRole('combobox', { name: 'Provider' });
		const model = setups.getByRole('combobox', { name: 'Model' }).first();

		await provider.selectOption({ label: 'Tesseract (on this computer)' });
		await expect(model).toHaveText(/Tesseract/);
		for (const control of [provider, model]) {
			await expect.poll(() => whole(control)).toBe(true);
		}

		await provider.selectOption({ label: 'Google Gemini' });
		const thinking = setups.getByRole('combobox', { name: 'Thinking' });
		await expect(thinking).toBeVisible();
		for (const control of [provider, model, thinking]) {
			await expect.poll(() => whole(control)).toBe(true);
		}
	});
});
