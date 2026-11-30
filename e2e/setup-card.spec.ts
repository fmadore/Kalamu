// New job's set-up card (rc1's test pass): its Provider, Model and Prompt share the card's
// whole width, rather than sitting at the left of a wide card with their names cut off; and a
// select keeps room for its chevron, drawn as the model menu's, so its text never runs under
// it. Against the sample data (`?mock`), in both engines, at a usual window's size.

import { expect, test } from '@playwright/test';

// A laptop's window at its usual size, with the cost column beside the form.
test.use({ viewport: { width: 1600, height: 900 } });

test('the set-up’s fields share the card’s width, and a select leaves room for its chevron', async ({
	page
}) => {
	await page.goto('/?mock&view=new');
	await page.waitForLoadState('networkidle');
	const setups = page.getByRole('main').getByRole('region', { name: /^Model and prompt/ });
	await setups.getByRole('button', { name: 'Provider', exact: true }).click();
	const provider = setups.getByRole('combobox', { name: 'Provider' });
	const model = setups.getByRole('combobox', { name: 'Model' }).first();
	const prompt = setups.getByRole('combobox', { name: 'Prompt' });
	await expect(prompt).toBeVisible();

	const card = await provider.evaluate((el) => {
		const setup = el.closest('.setup');
		if (!setup) throw new Error('no set-up card');
		const box = setup.getBoundingClientRect();
		const style = getComputedStyle(setup);
		// The fields of its first row (the thinking's, after the prompt, when the model thinks).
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
	const boxes = await Promise.all([provider, model, prompt].map((c) => c.boundingBox()));
	const [first] = boxes;
	expect(first).toBeTruthy();
	// From the card's left edge to its right, each field a fair share of it.
	expect(Math.abs((first?.x ?? 0) - card.left)).toBeLessThan(2);
	expect(Math.abs(card.rowRight - card.right)).toBeLessThan(2);
	const share = (card.right - card.left) / 6;
	for (const box of boxes) expect(box?.width ?? 0).toBeGreaterThan(share);

	// The prompt's name is whole: the select is wider than its text and its chevron's room.
	const fits = await prompt.evaluate((el) => {
		const select = el as HTMLSelectElement;
		const style = getComputedStyle(select);
		const canvas = document.createElement('canvas').getContext('2d');
		if (!canvas) throw new Error('no canvas');
		canvas.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
		const text = canvas.measureText(select.selectedOptions[0]?.text ?? '').width;
		const room =
			select.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
		return { text, room, right: parseFloat(style.paddingRight), title: select.title };
	});
	expect(fits.text).toBeLessThanOrEqual(fits.room);
	expect(fits.right).toBeGreaterThanOrEqual(24);
	expect(fits.title).not.toBe('');
});
